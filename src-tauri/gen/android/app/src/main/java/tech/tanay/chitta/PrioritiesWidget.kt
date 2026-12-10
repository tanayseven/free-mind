package tech.tanay.chitta

import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.Context
import android.widget.RemoteViews
import org.json.JSONArray
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * A home-screen widget with today's priorities, as the app last handed them
 * over. A list from an earlier day isn't shown: that day is over.
 */
class PrioritiesWidget : AppWidgetProvider() {
  override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
    update(context, manager, ids)
  }

  companion object {
    fun update(context: Context, manager: AppWidgetManager, ids: IntArray) {
      val prefs = Native.prefs(context)
      val today = SimpleDateFormat("yyyy-MM-dd", Locale.US).format(Date())
      val titles = if (prefs.getString(Native.WIDGET_DATE, null) == today) {
        val array = JSONArray(prefs.getString(Native.WIDGET_TITLES, "[]"))
        List(array.length()) { array.getString(it) }
      } else {
        emptyList()
      }
      val body = if (titles.isEmpty()) {
        "Nothing picked yet. Tap to plan your day."
      } else {
        titles.mapIndexed { i, title -> "${i + 1}. $title" }.joinToString("\n")
      }
      for (id in ids) {
        val views = RemoteViews(context.packageName, R.layout.widget_priorities).apply {
          setTextViewText(R.id.widget_body, body)
          setOnClickPendingIntent(R.id.widget_root, Native.openApp(context, null, 4))
          setOnClickPendingIntent(R.id.widget_capture, Native.openApp(context, Native.ACTION_CAPTURE, 5))
        }
        manager.updateAppWidget(id, views)
      }
    }
  }
}
