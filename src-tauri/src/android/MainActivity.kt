package io.github.lindeckercharles.nexusstats

import android.graphics.Color
import android.os.Bundle
import android.view.View
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        val style = SystemBarStyle.dark(Color.TRANSPARENT)
        enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
        super.onCreate(savedInstanceState)

        // Older WebViews report a zero CSS bottom inset even in gesture navigation.
        val content = findViewById<View>(android.R.id.content)
        content.setBackgroundColor(Color.rgb(15, 15, 16))
        val bars = WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
        ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
            val safe = insets.getInsets(bars)
            view.setPadding(safe.left, safe.top, safe.right, safe.bottom)
            // Forward keyboard insets, but don't apply the system bars twice in the WebView.
            WindowInsetsCompat.Builder(insets).setInsets(bars, Insets.NONE).build()
        }
        ViewCompat.requestApplyInsets(content)
    }
}
