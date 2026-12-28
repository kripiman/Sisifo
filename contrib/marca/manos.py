# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.2.*", "numba==0.62.*", "opencv-python-headless==4.12.0.88", "pillow==11.*", "fonttools[woff]==4.*"]
# ///
"""Las manos de mármol de las preguntas de la landing. Uso: `uv run manos.py [nombre]`, después de `escena.py`.

Cada lámina son dos archivos en `landing/arte`: la imagen fija y una tira de cuadros con lo que se
mueve. Las medidas que imprime van en `.lamina-* .tira`, en `landing/css/afiches.css`.
"""

import sys
from io import BytesIO
from pathlib import Path

import cv2
import numpy as np
from fontTools.ttLib import TTFont
from PIL import Image, ImageDraw, ImageFont

from busto import LADO
from dedos import SENALA, grabar, tallar
from equipos import PANTALLA, computador, encender, ofertas, telefono
from escena import COBALTO_PLACA, HUESO, TINTA, cinta
from lamina import GRIS, PAPEL, SALIDA, XX, YY, Lamina, forma, rectangulo, separar
from recortes import AGARRA, CUELGA, ESCRIBE, brazo, matriz, recortar

AQUI = Path(__file__).resolve().parent
DESTINO = AQUI.parents[1] / "landing/arte"


def mano(lamina, cual, escala, grados, en, ancla):
    """Graba la mano en una lámina aparte, para poder meter un objeto entre los dedos."""
    M, luz, angulo, silueta, oscuro, orilla, piezas = tallar(cual, escala, grados, en, ancla)
    capa = Lamina(lamina.oscura)
    fondo, linea = (TINTA, HUESO) if lamina.oscura else (PAPEL, TINTA)
    capa.poner(silueta, fondo)
    capa.poner(grabar(luz, angulo, silueta, lamina.oscura) * silueta, linea)
    capa.poner(oscuro, TINTA)
    capa.poner(orilla, linea)
    return M, capa, piezas


def corbata(lamina, brazo, centro, eje, puntas, lado, ancho=165):
    """Da la vuelta a la muñeca: cruza `brazo` de borde a borde por `centro` y se anuda en `lado` (-1 a 1).

    `puntas` son las dos caídas, desde el nudo: puntos (dx, dy, ancho) y largo del pico.
    """
    tela, raya = (HUESO, TINTA) if lamina.oscura else (COBALTO_PLACA, HUESO)
    a = np.array([np.cos(np.deg2rad(eje)), np.sin(np.deg2rad(eje))])
    p = np.array([-a[1], a[0]])
    c = np.array(centro, float)

    def borde(signo):
        d = 0
        while brazo[tuple(np.clip((c + p * signo * d)[::-1].astype(int), 0, LADO - 1))] > 0.5 and d < 600:
            d += 1
        return d

    arriba, abajo = borde(-1), borde(1)
    c, radio = c + p * (abajo - arriba) / 2, (abajo + arriba) / 2 + 9
    # Vista de frente, la vuelta es media elipse: en los bordes la tela gira hacia atrás.
    vuelta = lambda th, v: c + p * radio * np.sin(th) + a * (v * ancho / 2 * (1 - 0.22 * np.sin(th) ** 8) + 40 * np.cos(th))  # noqa: E731
    th = np.linspace(-np.pi / 2, np.pi / 2, 60)
    banda = forma(np.vstack([[vuelta(x, -1) for x in th], [vuelta(x, 1) for x in th[::-1]]]))
    nudo = vuelta(np.arcsin(lado), 0)
    for puntos, pico in puntas:
        q, _, n, poli = cinta([(nudo[0] + x, nudo[1] + y, g) for x, y, g in puntos], pico)
        pieza(lamina, forma(poli), tela, raya, [(q[j, :2] + n[j] * q[j, 2] * 0.5, q[min(j + 26, 399), :2] - n[min(j + 26, 399)] * q[min(j + 26, 399), 2] * 0.5) for j in range(30, 380, 52)])
    separar(lamina, banda)
    pieza(lamina, banda, tela, raya, [(vuelta(x, -1), vuelta(x + 0.3, 1)) for x in np.arange(-1.4, 1.2, 0.27)])
    # El nudo: más ancho del lado de la banda, con dos pliegues.
    abre = [c + p * radio * np.sin(np.arcsin(lado)) + a * 40 * np.cos(np.arcsin(lado)) + p * x + a * y for x, y in ((-64, -96), (62, -80), (50, 78), (-78, 92))]
    pieza(lamina, forma(abre), tela, raya, [])
    for x0, y0, x1, y1 in ((-30, -70, -46, 40), (14, -66, 22, 30)):
        pliegue = np.zeros((LADO, LADO), np.uint8)
        cv2.line(pliegue, *(tuple(int(v) for v in nudo + p * x + a * y) for x, y in ((x0, y0), (x1, y1))), 255, 7, cv2.LINE_AA)
        lamina.poner(pliegue / np.float32(255), TINTA)


def pieza(lamina, sil, tela, raya, franjas):
    lamina.poner(sil, tela)
    rayas = np.zeros((LADO, LADO), np.uint8)
    for a, b in franjas:
        cv2.line(rayas, tuple(int(v) for v in a), tuple(int(v) for v in b), 255, 15, cv2.LINE_AA)
    lamina.poner(rayas / np.float32(255) * sil, raya)
    lamina.filo(sil, TINTA, 9)


def letras(texto, alto, centro):
    img = Image.new("L", (LADO, LADO))
    fuente, datos = TTFont(AQUI.parents[1] / "landing/letras/league-gothic-latin-wdth-normal.woff2"), BytesIO()
    fuente.flavor = None
    fuente.save(datos)
    datos.seek(0)
    letra = ImageFont.truetype(datos, alto)
    ImageDraw.Draw(img).text(centro, texto, 255, letra, anchor="mm")
    return np.asarray(img, np.float32) / 255


def girar(m, grados, en):
    return cv2.warpAffine(m, cv2.getRotationMatrix2D(en, grados, 1), (LADO, LADO), flags=cv2.INTER_AREA)


def costo():
    fija = Lamina(True)
    pinza = (1200, 1190)
    M = matriz(1.25, -10, pinza, (350, 787))
    tinta, silueta, piezas = recortar(CUELGA, M)
    alarga, rayado = brazo(M @ (500, 112, 1), M @ (735, 270, 1), -56, 1)
    fija.estampar(alarga, rayado)
    fija.estampar(silueta, tinta)
    yema = Lamina(True)
    yema.filo(piezas["pulgar"], TINTA, 7)
    fija.poner(yema.alfa * (np.hypot(XX - pinza[0], YY - pinza[1]) < 75), TINTA)
    corbata(fija, np.maximum(silueta, alarga), M @ (628, 180, 1), -54, [([(0, 0, 90), (70, 130, 110), (50, 270, 125)], 40), ([(0, 0, 110), (150, 60, 135), (250, 200, 150), (410, 270, 165)], 60)], 0.72)
    x, y = pinza
    y -= 25
    largo = 60
    y += largo
    etiqueta = forma([(x - 150, y + 330), (x + 150, y + 330), (x + 330, y + 520), (x + 330, y + 1085), (x - 330, y + 1085), (x - 330, y + 520)])
    ojo = np.zeros((LADO, LADO), np.uint8)
    cv2.circle(ojo, (x, y + 440), 44, 255, -1, cv2.LINE_AA)
    aro = np.zeros((LADO, LADO), np.uint8)
    cv2.circle(aro, (x, y + 440), 66, 255, 14, cv2.LINE_AA)
    precio, ojo, aro = letras("$0", 520, (x, y + 800)), ojo / np.float32(255), aro / np.float32(255)
    marco = forma([(x - 285, y + 560), (x + 285, y + 560), (x + 285, y + 1040), (x - 285, y + 1040)])
    y -= largo
    cuadros = []
    for k in range(9):
        grados = 15 * np.cos(np.pi * k / 8)
        t = Lamina(True)
        cordel = np.zeros((LADO, LADO), np.uint8)
        for lado in (-1, 1):
            q = np.array([[x + lado * 16 * np.sin(np.pi * v), y + v * (440 + largo)] for v in np.linspace(0, 1, 40)])
            cv2.polylines(cordel, [np.round(q).astype(np.int32)], False, 255, 11, cv2.LINE_AA)
        e = np.clip(girar(etiqueta, grados, (x, y)) - girar(ojo, grados, (x, y)), 0, 1)
        t.poner(e, HUESO)
        t.poner(girar(np.clip(cv2.morphologyEx(marco, cv2.MORPH_GRADIENT, np.ones((9, 9))), 0, 1), grados, (x, y)), TINTA)
        t.poner(girar(aro, grados, (x, y)), TINTA)
        t.poner(girar(precio, grados, (x, y)), TINTA)
        t.filo(e, TINTA, 9)
        # El cordel sale de entre los dedos: el pulgar lo tapa.
        cordel = girar(cordel / np.float32(255), grados, (x, y)) * (1 - piezas["pulgar"])
        t.poner(cv2.dilate(cordel, np.ones((13, 13))) * (1 - piezas["pulgar"]), TINTA)
        t.poner(cordel, HUESO)
        cuadros.append(t)
    return fija, cuadros, (580, 1130, 1820, 2400)


def puerta(lamina, x, y, abre, activa):
    """`abre` va de 0 a 1. Por dentro, las activas dejan ver cobalto."""
    an, al = 330, 700
    lamina.grabar(np.full((LADO, LADO), 0.78, np.float32), rectangulo(x, y, x + an, y + al), 11, 0, 8)
    ix0, iy0, ix1, iy1 = x + 34, y + 34, x + an - 34, y + al
    hueco = rectangulo(ix0, iy0, ix1, iy1)
    lamina.poner(hueco, COBALTO_PLACA if activa else TINTA)
    if activa:
        for g in range(-70, 71, 14):
            r = np.deg2rad(g - 90)
            rayo = np.zeros((LADO, LADO), np.uint8)
            o = (x + an // 2, y + al - 40)
            cv2.line(rayo, (int(o[0] + 170 * np.cos(r)), int(o[1] + 170 * np.sin(r))), (int(o[0] + 900 * np.cos(r)), int(o[1] + 900 * np.sin(r))), 255, 9, cv2.LINE_AA)
            lamina.poner(rayo / np.float32(255) * hueco, HUESO)
    # La hoja gira sobre su bisagra izquierda: se angosta y su canto libre crece.
    f = 1 - 0.72 * abre
    crece = 46 * abre
    q = lambda u, v: (ix0 + (ix1 - ix0) * u * f, iy0 - crece * u + (iy1 - iy0 + 2 * crece * u) * v)  # noqa: E731
    hoja_ = forma([q(0, 0), q(1, 0), q(1, 1), q(0, 1)]) * (YY < y + al + 60)
    lamina.grabar(np.full((LADO, LADO), 0.62 if activa else 0.3, np.float32), hoja_, 11, 0, 9, None if activa else GRIS)
    for v0, v1 in ((0.08, 0.44), (0.54, 0.92)):
        panel = forma([q(0.17, v0), q(0.83, v0), q(0.83, v1), q(0.17, v1)])
        lamina.filo(panel, TINTA, 9)
    pomo = np.zeros((LADO, LADO), np.uint8)
    px, py = q(0.88, 0.5)
    cv2.ellipse(pomo, (int(px), int(py)), (max(6, int(15 * f)), 15), 0, 0, 360, 255, -1, cv2.LINE_AA)
    lamina.poner(pomo / np.float32(255), TINTA)


def portales():
    fija = Lamina(False)
    x0, sep, filas = 80, 385, (845, 1640)
    for f, y in enumerate(filas):
        for i in range(6):
            if f == 0 and i < 4:
                continue
            puerta(fija, x0 + i * sep, y, 0, False)
    M, capa, piezas = mano(fija, SENALA, 0.8, 10, (1120, 790), (1785, 672))
    separar(fija, capa.alfa)
    fija.pegar(capa)
    corbata(fija, piezas["cuerpo"], M @ (560, 310, 1), 13, [([(0, 0, 90), (70, 110, 105), (60, 230, 115)], 34), ([(0, 0, 110), (-60, 150, 130), (10, 290, 145), (-60, 430, 160)], 50)], 0.8, 140)
    cuadros = []
    for k in range(6):
        t = Lamina(False)
        for i in range(1, 4):
            puerta(t, x0 + i * sep, filas[0], np.clip(k / 5 * 1.8 - (i - 1) * 0.4, 0, 1), True)
        t.alfa *= 1 - capa.alfa
        cuadros.append(t)
    return fija, cuadros, (420, 780, 1620, 1620)


def instalar():
    fija = Lamina(True)
    marco = computador(fija, 150, 560)
    pantalla = rectangulo(*marco, 14)
    fija.poner(pantalla, TINTA)

    M = matriz(1.38, 12, (1500, 1080), (388, 254))
    tinta, silueta, piezas = recortar(AGARRA, M, (0.3, 0.56))
    muneca, eje = M @ (220, 868, 1), -48
    # Sin brazo: la mano termina bajo la corbata.
    hacia = (XX - muneca[0]) * np.cos(np.deg2rad(eje)) + (YY - muneca[1]) * np.sin(np.deg2rad(eje))
    sola = silueta * (hacia > 8)
    fija.estampar(sola, tinta)
    # El teléfono va en medio: la palma por detrás, el pulgar y los dedos por delante.
    cuerpo, inclinar = telefono(fija, M)
    lista = inclinar(rectangulo(*PANTALLA, 51))
    fija.poner(lista, TINTA)
    fija.estampar(piezas["dedos"], tinta)
    fija.estampar(piezas["pulgar"], tinta, 1)
    corbata(fija, silueta, muneca, eje, [([(0, 0, 90), (80, 110, 105), (76, 215, 115)], 34), ([(0, 0, 110), (-60, 125, 130), (0, 220, 145), (-46, 310, 160)], 50)], 0.5)

    placa = cv2.imread(str(AQUI / "salida/placa-negro.png"))[250:1886, 290:2690]
    x0, y0, x1, y1 = marco
    escena = np.zeros((LADO, LADO, 3), np.float32)
    escena[y0:y1, x0:x1] = cv2.resize(placa, (x1 - x0, y1 - y0), interpolation=cv2.INTER_AREA)
    filas = inclinar(ofertas())
    orilla = np.ones((9, 9))
    pantalla *= 1 - cv2.dilate(np.maximum(sola, cv2.dilate(cuerpo, orilla)), orilla)
    lista *= 1 - cv2.dilate(np.maximum(piezas["dedos"], piezas["pulgar"]), orilla)
    cuadros = []
    for k in range(6):
        t = Lamina(True)
        for m, img, ver in ((pantalla, escena, encender(k, *marco)), (lista, filas, inclinar(encender(k, *PANTALLA)))):
            t.poner(m, TINTA)
            ver = (m * ver)[..., None]
            t.rgb = t.rgb * (1 - ver) + img * ver
        t.poner(tinta * piezas["sombra"] * lista, TINTA)
        cuadros.append(t)
    return fija, cuadros, (196, 550, 1724, 1560)


def postular():
    fija = Lamina(False)
    rng = np.random.default_rng(11)
    carta = np.ones((1500, 1500), np.float32)
    for j in range(9):
        y = 150 + j * 92
        fin = int(rng.integers(500, 900)) if j in (3, 8) else 1360 if j < 3 else 930
        cv2.line(carta, (140, y), (fin, y), 0, 17)
    cv2.line(carta, (140, 1290), (1010, 1290), 0, 7)
    giro = cv2.getRotationMatrix2D((750, 750), 7, 1.0)
    giro[:, 2] += (150, 1000)
    hoja_ = cv2.warpAffine(np.ones_like(carta), giro, (LADO, LADO), flags=cv2.INTER_AREA)
    tinta = cv2.warpAffine(1 - carta, giro, (LADO, LADO), flags=cv2.INTER_AREA)
    fija.grabar(np.clip(0.98 - np.clip((XX + YY - 2700) / 7000, 0, 0.3), 0, 1), hoja_, 15, 0, 10)
    fija.poner(tinta, TINTA)

    punta = giro @ np.array([900, 1262, 1.0])
    # En espejo: el brazo entra por la derecha y la pluma termina la firma.
    M = matriz(0.62, -9, punta, (2217, 1607), True)
    trazo, silueta, piezas = recortar(ESCRIBE, M)
    fija.poner(piezas["sombra"] * trazo * (fija.alfa > 0.5), TINTA)
    alarga, rayado = brazo(M @ (480, 738, 1), M @ (480, 1340, 1), -14, 1, 9)
    fija.estampar(alarga, rayado)
    barbas = piezas["barbas"]
    fija.poner(barbas, COBALTO_PLACA)
    fija.poner(barbas * trazo, HUESO)
    fija.filo(barbas, TINTA, 8)
    fija.estampar(silueta, trazo)
    fija.estampar(piezas["canon"], trazo)
    corbata(fija, np.maximum(silueta, alarga), M @ (455, 1040, 1), -12, [([(0, 0, 90), (70, 110, 105), (40, 220, 115)], 34), ([(0, 0, 110), (-70, 120, 130), (-10, 250, 145), (-90, 370, 160)], 50)], 0.8, 160)

    # La firma: un garabato que termina en la punta de la pluma.
    s = np.linspace(0, 1, 500)
    fx = 170 + 730 * s + 62 * np.sin(s * 34)
    fy = 1195 + 67 * s - (95 * (1 - s) ** 0.6 * np.cos(s * 34 + 0.6)) * (1 - 0.35 * np.sin(s * 9))
    firma = (giro @ np.stack([fx, fy, np.ones_like(fx)])).T
    cuadros = []
    for k in range(9):
        t = Lamina(False)
        m = np.zeros((LADO, LADO), np.uint8)
        hasta = int(len(firma) * k / 8)
        if hasta > 1:
            cv2.polylines(m, [np.round(firma[:hasta] * 16).astype(np.int32)], False, 255, 15, cv2.LINE_AA, 4)
        # La mano y la pluma quedan encima.
        t.poner(m / np.float32(255), COBALTO_PLACA)
        cuadros.append(t)
    return fija, cuadros, (270, 1950, 1270, 2400)


LAMINAS = {"costo": costo, "portales": portales, "instalar": instalar, "postular": postular}
# Calidad del dibujo y de la transparencia de cada tira. En `instalar`, la transparencia sin pérdida pesa menos.
TIRAS = {"instalar": (22, 100)}


def main():
    for nombre in sys.argv[1:] or LAMINAS:
        fija, cuadros, caja = LAMINAS[nombre]()
        Image.fromarray(fija.chica()).save(DESTINO / f"{nombre}.webp", quality=24, alpha_quality=50, method=6)
        tira = np.vstack([c.chica(caja) for c in cuadros])
        calidad, transparencia = TIRAS.get(nombre, (24, 50))
        Image.fromarray(tira).save(DESTINO / f"{nombre}-tira.webp", quality=calidad, alpha_quality=transparencia, method=6)
        f = SALIDA / LADO
        pesos = [(DESTINO / f"{n}.webp").stat().st_size // 1024 for n in (nombre, f"{nombre}-tira")]
        print(f"{nombre}: x: {caja[0] * f:g}, y: {caja[1] * f:g}, cuadros: {len(cuadros)}; {pesos} KB", flush=True)


if __name__ == "__main__":
    main()
