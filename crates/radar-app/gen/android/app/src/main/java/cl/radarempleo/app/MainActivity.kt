package cl.radarempleo.app

import android.content.res.Configuration
import android.graphics.Color
import android.os.Bundle
import android.view.View
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    reservarBarrasDelSistema()
  }

  // Desde targetSdk 35 la app se dibuja bajo la barra de estado y la de navegación, y no
  // todas las WebView informan env(safe-area-inset-*). El relleno nativo funciona en
  // cualquier equipo; el teclado entra en el mismo cálculo para no tapar los campos.
  private fun reservarBarrasDelSistema() {
    val raiz = findViewById<View>(android.R.id.content)
    raiz.setBackgroundColor(colorDeBarra())
    ViewCompat.setOnApplyWindowInsetsListener(raiz) { vista, insets ->
      val barras = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
      )
      val teclado = insets.getInsets(WindowInsetsCompat.Type.ime())
      vista.setPadding(barras.left, barras.top, barras.right, maxOf(barras.bottom, teclado.bottom))
      WindowInsetsCompat.CONSUMED
    }
  }

  // Mismo color que la barra superior de la página (--barra en web/src/tokens.css).
  private fun colorDeBarra(): Int {
    val modo = resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK
    return if (modo == Configuration.UI_MODE_NIGHT_YES) Color.rgb(0x0d, 0x0e, 0x11) else Color.WHITE
  }
}
