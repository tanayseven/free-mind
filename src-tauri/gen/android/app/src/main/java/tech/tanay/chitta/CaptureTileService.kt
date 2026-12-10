package tech.tanay.chitta

import android.annotation.SuppressLint
import android.content.Intent
import android.os.Build
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService

/** A Quick Settings tile that opens Chitta straight into Quick Capture. */
class CaptureTileService : TileService() {
  override fun onStartListening() {
    qsTile?.apply {
      state = Tile.STATE_INACTIVE
      updateTile()
    }
  }

  @SuppressLint("StartActivityAndCollapseDeprecated")
  override fun onClick() {
    if (Build.VERSION.SDK_INT >= 34) {
      startActivityAndCollapse(Native.openApp(this, Native.ACTION_CAPTURE, 3))
    } else {
      @Suppress("DEPRECATION")
      startActivityAndCollapse(
        Intent(this, MainActivity::class.java).apply {
          action = Native.ACTION_CAPTURE
          flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP
        }
      )
    }
  }
}
