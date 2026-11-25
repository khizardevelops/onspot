package app.onspot.desktop

import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.os.Bundle
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)

    // Android 15+ draws apps edge-to-edge, under the status and navigation bars.
    // WebViews before Chromium ~135 report no CSS safe-area insets for that, so
    // the content is padded natively instead; the bars then sit over the window
    // background, which follows the app's theme (see SystemBars).
    val content = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val bars = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or
          WindowInsetsCompat.Type.displayCutout() or
          WindowInsetsCompat.Type.ime()
      )
      view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }

  override fun onWebViewCreate(webView: WebView) {
    // The page's paper from the first frame, not a white WebView while the app boots.
    webView.setBackgroundColor(getColor(R.color.onspot_paper))
    webView.addJavascriptInterface(SystemBars(this), SystemBars.NAME)
  }
}

/**
 * The page tells the activity which theme the learner chose. The window
 * background behind the status and navigation bars, and the bars' icons,
 * followed Android's own night mode instead: a light app on a phone in dark
 * mode sat between two black bars. Called from `src/lib/platform/systemBars.ts`.
 */
private class SystemBars(private val activity: MainActivity) {
  companion object {
    /** The page's `window` property this bridge appears as. */
    const val NAME = "onspotSystemBars"
  }

  /**
   * Colours the window behind the bars with the page's paper and picks bar
   * icons that read on it.
   *
   * @param dark Whether the app is in its dark theme.
   * @param paper The page's background colour, `#rrggbb`; anything else is ignored.
   */
  @JavascriptInterface
  fun follow(dark: Boolean, paper: String) {
    val color = runCatching { Color.parseColor(paper) }.getOrNull() ?: return
    activity.runOnUiThread {
      val window = activity.window
      window.setBackgroundDrawable(ColorDrawable(color))
      WindowCompat.getInsetsController(window, window.decorView).apply {
        isAppearanceLightStatusBars = !dark
        isAppearanceLightNavigationBars = !dark
      }
    }
  }
}
