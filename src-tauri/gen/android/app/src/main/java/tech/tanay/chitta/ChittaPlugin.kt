package tech.tanay.chitta

import android.Manifest
import android.app.Activity
import android.app.AlarmManager
import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import android.os.Build
import android.webkit.WebView
import androidx.core.app.ActivityCompat
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import org.json.JSONArray

/**
 * Commands Rust calls through `mobile.rs` (`run_mobile_plugin`). Arguments
 * arrive as JSON objects shaped by the structs there.
 */
@TauriPlugin
class ChittaPlugin(private val activity: Activity) : Plugin(activity) {
  override fun load(webView: WebView) {
    Native.channels(activity)
    Native.storeLaunch(activity, activity.intent)
  }

  override fun onNewIntent(intent: Intent) {
    Native.storeLaunch(activity, intent)
  }

  /** Asks for notification permission once (Android 13+). */
  private fun askToNotify() {
    if (Build.VERSION.SDK_INT < 33 || Native.canNotify(activity)) return
    val prefs = Native.prefs(activity)
    if (prefs.getBoolean("asked_notifications", false)) return
    prefs.edit().putBoolean("asked_notifications", true).apply()
    ActivityCompat.requestPermissions(activity, arrayOf(Manifest.permission.POST_NOTIFICATIONS), 0)
  }

  @Command
  fun takeLaunchAction(invoke: Invoke) {
    val (action, text) = Native.takeLaunch(activity)
    invoke.resolve(JSObject().apply {
      put("action", action)
      put("text", text)
    })
  }

  @Command
  fun startFocus(invoke: Invoke) {
    askToNotify()
    Native.startFocus(activity, invoke.getArgs())
    invoke.resolve()
  }

  @Command
  fun stopFocus(invoke: Invoke) {
    Native.stopFocus(activity)
    invoke.resolve()
  }

  @Command
  fun takeDelivered(invoke: Invoke) {
    invoke.resolve(JSObject().apply { put("ids", JSArray(Native.takeDelivered(activity))) })
  }

  @Command
  fun scheduleReminders(invoke: Invoke) {
    val args = invoke.getArgs()
    val reminders = args.optJSONArray("reminders") ?: JSONArray()
    if (reminders.length() > 0) askToNotify()
    Native.scheduleReminders(activity, reminders, args.optBoolean("notify", true))
    invoke.resolve()
  }

  @Command
  fun updateWidget(invoke: Invoke) {
    val args = invoke.getArgs()
    Native.prefs(activity).edit()
      .putString(Native.WIDGET_DATE, args.optString("date"))
      .putString(Native.WIDGET_TITLES, (args.optJSONArray("titles") ?: JSONArray()).toString())
      .apply()
    val manager = AppWidgetManager.getInstance(activity)
    val ids = manager.getAppWidgetIds(ComponentName(activity, PrioritiesWidget::class.java))
    if (ids.isNotEmpty()) PrioritiesWidget.update(activity, manager, ids)
    invoke.resolve()
  }

  /** Whether notifications are allowed, and whether alarms can be exact. */
  @Command
  fun alarmAccess(invoke: Invoke) {
    val exact = Build.VERSION.SDK_INT < 31 ||
      activity.getSystemService(AlarmManager::class.java).canScheduleExactAlarms()
    invoke.resolve(JSObject().apply {
      put("notifications", Native.canNotify(activity))
      put("exactAlarms", exact)
    })
  }

  /** Opens the system screen for `notifications` or `alarms`. */
  @Command
  fun openSettings(invoke: Invoke) {
    val uri = Uri.parse("package:${activity.packageName}")
    val intent = when {
      invoke.getArgs().optString("which") == "alarms" && Build.VERSION.SDK_INT >= 31 ->
        Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM, uri)
      Build.VERSION.SDK_INT >= 26 ->
        Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
          .putExtra(Settings.EXTRA_APP_PACKAGE, activity.packageName)
      else -> Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, uri)
    }
    activity.startActivity(intent)
    invoke.resolve()
  }
}
