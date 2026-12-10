package tech.tanay.chitta

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/** Fires reminders and the focus deadline, with or without Chitta running. */
class AlarmReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    val data = intent.data ?: return
    when (data.host) {
      "reminder" -> Native.deliverReminder(context, data.lastPathSegment ?: return)
      "focus" -> Native.focusTimeUp(context)
    }
  }
}

/** Alarms don't survive a restart or an app update: set them again. */
class BootReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    when (intent.action) {
      Intent.ACTION_BOOT_COMPLETED, Intent.ACTION_MY_PACKAGE_REPLACED -> {
        Native.armReminders(context)
        Native.armFocus(context)
      }
    }
  }
}
