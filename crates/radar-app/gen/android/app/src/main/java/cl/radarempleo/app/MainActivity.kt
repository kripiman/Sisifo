package cl.radarempleo.app

import android.content.res.Configuration
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.graphics.drawable.LayerDrawable
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  // Tauri atiende Atrás solo en la primera actividad. Si Android la recrea (al cambiar el tamaño
  // de letra, por ejemplo), sin esto un Atrás cierra la app aunque haya un panel abierto.
  override val handleBackNavigation: Boolean = true

  /** El tema que informó la página; `null` hasta que lo haga. */
  private var temaDePagina: Boolean? = null

  /** Alto de la barra de estado, en píxeles. */
  private var altoEstado = 0

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    reservarBarrasDelSistema()
    pintarBarras()
  }

  override fun onWebViewCreate(webView: WebView) {
    webView.addJavascriptInterface(Barra(), "RadarBarra")
  }

  override fun onConfigurationChanged(newConfig: Configuration) {
    super.onConfigurationChanged(newConfig)
    pintarBarras()
  }

  /** Lo único propio que la página puede llamar: elige entre dos colores. */
  inner class Barra {
    @JavascriptInterface
    fun fijarTema(oscuro: Boolean) {
      runOnUiThread {
        temaDePagina = oscuro
        pintarBarras()
      }
    }
  }

  // Desde targetSdk 35 la app se dibuja bajo la barra de estado y la de navegación, y no
  // todas las WebView informan env(safe-area-inset-*). El relleno nativo funciona en
  // cualquier equipo; el teclado entra en el mismo cálculo para no tapar los campos.
  private fun reservarBarrasDelSistema() {
    val raiz = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(raiz) { vista, insets ->
      val barras = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
      )
      val teclado = insets.getInsets(WindowInsetsCompat.Type.ime())
      vista.setPadding(barras.left, barras.top, barras.right, maxOf(barras.bottom, teclado.bottom))
      if (barras.top != altoEstado) {
        altoEstado = barras.top
        pintarFondo()
      }
      WindowInsetsCompat.CONSUMED
    }
  }

  // La barra de estado sigue a la barra superior de la página, cobalto en los dos temas, y la de
  // navegación sigue al fondo: --campo-cobalto, --bg-light y --bg-dark en web/src/tokens.css.
  private fun pintarBarras() {
    pintarFondo()
    // En Android 7 los botones son siempre claros: llevan un velo oscuro detrás.
    val navegacion = if (oscuro()) {
      SystemBarStyle.dark(Color.TRANSPARENT)
    } else {
      SystemBarStyle.light(Color.TRANSPARENT, Color.argb(0x80, 0x1b, 0x1b, 0x1b))
    }
    enableEdgeToEdge(SystemBarStyle.dark(Color.TRANSPARENT), navegacion)
  }

  private fun pintarFondo() {
    val fondo = if (oscuro()) Color.rgb(0x0e, 0x0d, 0x0b) else Color.rgb(0xf0, 0xe8, 0xd6)
    val capas = LayerDrawable(
      arrayOf(ColorDrawable(fondo), ColorDrawable(Color.rgb(0x2b, 0x59, 0xde)))
    )
    capas.setLayerGravity(1, Gravity.TOP)
    capas.setLayerHeight(1, altoEstado)
    findViewById<View>(android.R.id.content).background = capas
  }

  private fun oscuro(): Boolean = temaDePagina ?: sistemaOscuro()

  private fun sistemaOscuro(): Boolean =
    resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK ==
      Configuration.UI_MODE_NIGHT_YES
}
