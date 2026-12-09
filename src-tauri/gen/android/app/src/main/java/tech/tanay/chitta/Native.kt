package tech.tanay.chitta

import android.Manifest
import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import androidx.core.app.AlarmManagerCompat
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import org.json.JSONArray
import org.json.JSONObject

/**
 * Shared native helpers: notification channels, alarms, and the small state
 * kept in SharedPreferences so alarms survive Chitta being stopped and the
 * phone restarting. The database stays in Rust; this only mirrors what
 * `mobile::sync_device` and `mobile::follow_focus` hand over.
 */
object Native {
  const val CHANNEL_FOCUS = "focus"
  const val CHANNEL_REMINDERS = "reminders"

  const val ACTION_CAPTURE = "tech.tanay.chitta.CAPTURE"
  const val ACTION_FOCUS = "tech.tanay.chitta.FOCUS"
  const val ACTION_ALARM = "tech.tanay.chitta.ALARM"

  const val NOTIFICATION_FOCUS = 1

  private const val REMINDERS = "reminders"
  private const val NOTIFY_REMINDERS = "notify_reminders"
  private const val DELIVERED = "delivered"
  private const val FOCUS = "focus"
  private const val LAUNCH_ACTION = "launch_action"
  private const val LAUNCH_TEXT = "launch_text"
  const val WIDGET_DATE = "widget_date"
  const val WIDGET_TITLES = "widget_titles"

  fun prefs(context: Context): SharedPreferences =
    context.getSharedPreferences("chitta", Context.MODE_PRIVATE)

  fun channels(context: Context) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
    val manager = context.getSystemService(NotificationManager::class.java)
    manager.createNotificationChannel(
      NotificationChannel(CHANNEL_FOCUS, "Focus sessions", NotificationManager.IMPORTANCE_LOW).apply {
        description = "The running session, and when its time is up"
      }
    )
    manager.createNotificationChannel(
      NotificationChannel(CHANNEL_REMINDERS, "Reminders", NotificationManager.IMPORTANCE_HIGH).apply {
        description = "Reminders you set on tasks"
      }
    )
  }

  fun canNotify(context: Context): Boolean =
    Build.VERSION.SDK_INT < 33 ||
      ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) ==
        PackageManager.PERMISSION_GRANTED

  /** Opens Chitta, optionally for an action (capture or focus). */
  fun openApp(context: Context, action: String? = null, code: Int = 0): PendingIntent {
    val intent = Intent(context, MainActivity::class.java).apply {
      this.action = action ?: Intent.ACTION_MAIN
      flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP
    }
    return PendingIntent.getActivity(
      context, code, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    )
  }

  // What Chitta was opened for, read once by the frontend.

  fun storeLaunch(context: Context, intent: Intent?) {
    val (action, text) = when (intent?.action) {
      ACTION_CAPTURE -> "capture" to null
      ACTION_FOCUS -> "focus" to null
      Intent.ACTION_SEND -> {
        val subject = intent.getStringExtra(Intent.EXTRA_SUBJECT)
        val body = intent.getStringExtra(Intent.EXTRA_TEXT) ?: return
        "share" to listOfNotNull(subject, body).joinToString("\n")
      }
      else -> return
    }
    prefs(context).edit().putString(LAUNCH_ACTION, action).putString(LAUNCH_TEXT, text).apply()
    // A recreated activity mustn't act on the same intent twice.
    intent.action = Intent.ACTION_MAIN
  }

  fun takeLaunch(context: Context): Pair<String?, String?> {
    val prefs = prefs(context)
    val launch = prefs.getString(LAUNCH_ACTION, null) to prefs.getString(LAUNCH_TEXT, null)
    prefs.edit().remove(LAUNCH_ACTION).remove(LAUNCH_TEXT).apply()
    return launch
  }

  // Alarms.

  private fun alarmIntent(context: Context, kind: String, id: String): PendingIntent {
    val intent = Intent(context, AlarmReceiver::class.java).apply {
      action = ACTION_ALARM
      // The data makes each alarm's PendingIntent distinct.
      data = Uri.parse("chitta://$kind/$id")
    }
    return PendingIntent.getBroadcast(
      context, 0, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    )
  }

  private fun setAlarm(context: Context, at: Long, operation: PendingIntent) {
    val manager = context.getSystemService(AlarmManager::class.java)
    // Exact needs the "Alarms & reminders" permission on Android 12+;
    // without it the alarm may come a few minutes late.
    if (Build.VERSION.SDK_INT < 31 || manager.canScheduleExactAlarms()) {
      AlarmManagerCompat.setExactAndAllowWhileIdle(manager, AlarmManager.RTC_WAKEUP, at, operation)
    } else {
      AlarmManagerCompat.setAndAllowWhileIdle(manager, AlarmManager.RTC_WAKEUP, at, operation)
    }
  }

  private fun cancelAlarm(context: Context, kind: String, id: String) {
    context.getSystemService(AlarmManager::class.java).cancel(alarmIntent(context, kind, id))
  }

  /** Replaces the reminder alarms with `reminders` (id, title, fireAtMs). */
  fun scheduleReminders(context: Context, reminders: JSONArray, notify: Boolean) {
    val prefs = prefs(context)
    val delivered = prefs.getStringSet(DELIVERED, emptySet())!!
    val old = JSONArray(prefs.getString(REMINDERS, "[]"))
    for (i in 0 until old.length()) cancelAlarm(context, "reminder", old.getJSONObject(i).getString("id"))
    val kept = JSONArray()
    for (i in 0 until reminders.length()) {
      val r = reminders.getJSONObject(i)
      if (r.getString("id") in delivered) continue
      kept.put(r)
    }
    prefs.edit().putString(REMINDERS, kept.toString()).putBoolean(NOTIFY_REMINDERS, notify).apply()
    armReminders(context)
  }

  /** Sets an alarm for every stored reminder; past ones fire straight away. */
  fun armReminders(context: Context) {
    val stored = JSONArray(prefs(context).getString(REMINDERS, "[]"))
    for (i in 0 until stored.length()) {
      val r = stored.getJSONObject(i)
      setAlarm(context, r.getLong("fireAtMs"), alarmIntent(context, "reminder", r.getString("id")))
    }
  }

  fun deliverReminder(context: Context, id: String) {
    val prefs = prefs(context)
    val stored = JSONArray(prefs.getString(REMINDERS, "[]"))
    val left = JSONArray()
    var title: String? = null
    for (i in 0 until stored.length()) {
      val r = stored.getJSONObject(i)
      if (r.getString("id") == id) title = r.getString("title") else left.put(r)
    }
    if (title == null) return
    val delivered = prefs.getStringSet(DELIVERED, emptySet())!! + id
    prefs.edit().putString(REMINDERS, left.toString()).putStringSet(DELIVERED, delivered).apply()
    if (!prefs.getBoolean(NOTIFY_REMINDERS, true) || !canNotify(context)) return
    channels(context)
    val notification = NotificationCompat.Builder(context, CHANNEL_REMINDERS)
      .setSmallIcon(R.drawable.ic_stat_chitta)
      .setContentTitle("Reminder")
      .setContentText(title)
      .setContentIntent(openApp(context, code = id.hashCode()))
      .setAutoCancel(true)
      .setCategory(NotificationCompat.CATEGORY_REMINDER)
      .build()
    NotificationManagerCompat.from(context).notify(id.hashCode(), notification)
  }

  /** Reminder ids delivered since the last call. */
  fun takeDelivered(context: Context): Set<String> {
    val prefs = prefs(context)
    val delivered = prefs.getStringSet(DELIVERED, emptySet())!!
    prefs.edit().remove(DELIVERED).apply()
    return delivered
  }

  // The focus session.

  /** Shows the ongoing notification for a running session (title, baseMs, deadlineMs?, notify). */
  fun startFocus(context: Context, state: JSONObject) {
    prefs(context).edit().putString(FOCUS, state.toString()).apply()
    cancelAlarm(context, "focus", "deadline")
    showFocus(context, state, timeUp = false)
    val deadline = state.optLong("deadlineMs", 0)
    if (deadline > System.currentTimeMillis() && state.optBoolean("notify", true)) {
      setAlarm(context, deadline, alarmIntent(context, "focus", "deadline"))
    }
  }

  fun stopFocus(context: Context) {
    prefs(context).edit().remove(FOCUS).apply()
    cancelAlarm(context, "focus", "deadline")
    NotificationManagerCompat.from(context).cancel(NOTIFICATION_FOCUS)
  }

  fun focusTimeUp(context: Context) {
    val state = prefs(context).getString(FOCUS, null) ?: return
    showFocus(context, JSONObject(state), timeUp = true)
  }

  /** After a restart: the deadline alarm, if the session's time isn't up yet. */
  fun armFocus(context: Context) {
    val state = prefs(context).getString(FOCUS, null) ?: return
    startFocus(context, JSONObject(state))
  }

  private fun showFocus(context: Context, state: JSONObject, timeUp: Boolean) {
    if (!canNotify(context)) return
    channels(context)
    val title = state.optString("title", "Focus")
    val builder = NotificationCompat.Builder(context, CHANNEL_FOCUS)
      .setSmallIcon(R.drawable.ic_stat_chitta)
      .setContentIntent(openApp(context, ACTION_FOCUS, 1))
      .addAction(0, "Capture a thought", openApp(context, ACTION_CAPTURE, 2))
      .setCategory(NotificationCompat.CATEGORY_PROGRESS)
      .setOnlyAlertOnce(!timeUp)
    if (timeUp) {
      builder
        .setChannelId(CHANNEL_REMINDERS)
        .setContentTitle("Focus time is up")
        .setContentText("$title: note where you left off before you switch.")
        .setAutoCancel(true)
    } else {
      builder
        .setContentTitle(title)
        .setContentText("Focusing")
        .setOngoing(true)
        .setUsesChronometer(true)
        .setShowWhen(true)
        .setWhen(state.optLong("baseMs", System.currentTimeMillis()))
    }
    NotificationManagerCompat.from(context).notify(NOTIFICATION_FOCUS, builder.build())
  }
}
