# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.2.*", "numba==0.62.*", "opencv-python-headless==4.12.0.88", "pillow==11.*", "fonttools[woff]==4.*"]
# ///
"""Las láminas de las pantallas vacías de la app. Uso: `uv run objetos.py [nombre]`.

Cada una es una imagen fija con su último cuadro y las piezas que se mueven, en
`web/src/lib/assets/laminas`. Las rígidas las mueve el CSS; las que cambian de forma son una tira de
cuadros, uno bajo otro, sin el último. Las medidas quedan en `medidas.json`; las posiciones que
repite el CSS (`laminas.css`) dicen de dónde salen.
"""

import json
import sys
from multiprocessing import Pool

import cv2
import numpy as np
from PIL import Image

from buzon import buzon
from busto import LADO
from calendario import calendario
from dedos import borrosa
from escena import COBALTO_PLACA, TINTA
from lamina import PAPEL, XX, YY, Lamina, forma
from papelero import papelero
from recortes import matriz
from trazos import AQUI, Pliego, cambios, cordon, curva, halo, leer, llevar, silueta_de, tinta_de, trazo

DESTINO = AQUI.parents[1] / "web/src/lib/assets/laminas"
# Las cajas van en múltiplos de REJA: así cada borde cae en un píxel entero de la salida.
# Una tira se ve menos de un segundo, en movimiento: le basta con menos resolución.
REJA, FIJA, TIRA = 50, (0.4, 21), (0.24, 21)


def campana():
    tinta = tinta_de("risley-840-campana.jpg")
    a, s = llevar(tinta, silueta_de(tinta), matriz(1.55, 0, (1200, 1240), (670, 642)))
    timbre = Lamina(False)
    timbre.estampar(s, a)
    timbre.poner(np.clip((436 - YY) / 6, 0, 1) * s * (1 - a), COBALTO_PLACA)
    yield "timbre", [halo(timbre)]
    ondas = Lamina(False)
    for lado in (-1, 1):
        for radio in (1010, 1130):
            f = np.deg2rad(np.linspace(-16, 16, 30))
            q = np.c_[1200 + lado * radio * np.cos(f), 1230 + radio * np.sin(f)]
            trazo(ondas, q, 40, PAPEL)
            trazo(ondas, q, 24, COBALTO_PLACA)
    yield "ondas", [ondas]


# El mueble traía palabras en inglés: los rótulos quedan en blanco y la placa, en negro.
ROTULOS = [(442, 316, 582, 348), (444, 498, 582, 528), (444, 682, 582, 712), (446, 860, 582, 888), (448, 1022, 580, 1048), (450, 1194, 586, 1224)]
ROTULOS += [(830, 356, 956, 386), (832, 534, 954, 564), (834, 702, 956, 730), (836, 872, 958, 894), (836, 1024, 958, 1048), (836, 1190, 958, 1220)]
PLACA = [(612, 192), (801, 216), (801, 252), (612, 228)]
CAJON = np.array([(728, 811), (1059, 818), (1059, 946), (728, 940)], float)
ROTULO_COBALTO = [(837, 872), (958, 875), (958, 894), (837, 891)]


def archivador():
    tinta = tinta_de("schlicht-field-archivador.jpg", 1, 61)
    silueta = silueta_de(tinta)
    M = matriz(1.45, 0, (1010, 1200), (560, 745))
    al_lienzo = lambda q: np.asarray(q, float) @ M[:, :2].T + M[:, 2]  # noqa: E731
    for x0, y0, x1, y1 in ROTULOS:
        d = 4 if x0 > 700 else 2
        cv2.fillPoly(tinta, [np.int32([(x0, y0 - d), (x1, y0 + d), (x1, y1 + d - 3), (x0, y1 - d - 3)])], 0)
    cv2.fillPoly(tinta, [np.int32(PLACA)], 1.0)
    tinta, silueta = llevar(tinta, silueta, M)
    mueble = Lamina(False)
    mueble.estampar(silueta, tinta)
    esquina = CAJON[0]

    def abierto(k):
        lamina, sale = Lamina(False), 300 * k
        lamina.pegar(mueble)
        # Los rieles siguen la fuga del mueble: suben menos mientras más arriba está el cajón.
        fuga = lambda y: -0.46 + 0.53 * ((y + 40) / 2.17 - 85) / 602  # noqa: E731
        mover = lambda q: [(esquina[0] + sale + (x - esquina[0]) * (1 + 0.1 * k), y + sale * fuga(y)) for x, y in q]  # noqa: E731
        if k:
            lamina.poner(forma(al_lienzo(CAJON)), TINTA)
            for i, f in enumerate(np.linspace(0.93, 0.12, 7)):
                x, y, alto = esquina[0] + sale * f, esquina[1] + sale * f * fuga(esquina[1]), (62 + 10 * (i % 3)) * min(1, 2 * k)
                carpeta = forma(al_lienzo([(x, y - alto), (x + 250, y - alto + 6), (x + 250, y + 70), (x, y + 60)]))
                if i == 3:
                    lamina.poner(carpeta, COBALTO_PLACA)
                    lamina.filo(carpeta, TINTA, 9)
                else:
                    lamina.grabar(np.full_like(XX, 0.97), carpeta, 14, 0, 9)
            frente = mover(CAJON)
            lamina.grabar(np.full_like(XX, 0.42), forma(al_lienzo([CAJON[0], frente[0], frente[3], CAJON[3]])), 11, 0, 10)
            H = cv2.getPerspectiveTransform(np.float32(al_lienzo(CAJON)), np.float32(al_lienzo(frente)))
            cara = cv2.warpPerspective(tinta * forma(al_lienzo(CAJON)), H, (LADO, LADO), flags=cv2.INTER_CUBIC)
            lamina.estampar(forma(al_lienzo(frente)), np.clip(cara, 0, 1), 10)
        lamina.poner(forma(al_lienzo(mover(ROTULO_COBALTO))), COBALTO_PLACA)
        return halo(lamina)

    cerrado = abierto(0)
    yield "mueble", [cerrado]
    yield "cajon", (cambios(cerrado, abierto(k)) for k in (1, 0.94, 0.78, 0.52, 0.26, 0.08))


AVISOS = (("GARZONES", "SOLDADOR", "COSTURERA", "CAJERA"), ("JARDINERO", "CHOFER", "ENFERMERA", "PANADERO"), ("TORNERO", "VENDEDORA", "CARPINTERO", "SECRETARIO"))
ALTOS = ((390, 340, 420, 340), (330, 430, 360, 370), (420, 350, 380, 340))
# Dónde va la lente respecto de su lugar final, en centésimas del ancho de la lámina. Igual que `recorrer` en laminas.css.
RECORRIDO, TRAMO, AUMENTO = ((-25, -10), (-28, 17), (-7, 25), (0, 0)), 4, 1.42


def diario():
    """La página y, aparte, el aviso que la lente muestra en cobalto. Avisos inventados."""
    ancho, alto = 1500, 1900
    hoja, elegido, azar = Pliego(ancho, alto), Pliego(ancho, alto), np.random.default_rng(4)
    hoja.texto((ancho // 2, 135), "AVISOS DE TRABAJO", 215)
    hoja.caja(60, 252, ancho - 60, 266)
    hoja.caja(60, 276, ancho - 60, 280)
    for c, (titulos, altos) in enumerate(zip(AVISOS, ALTOS)):
        x0, x1, y = 70 + c * 460, 490 + c * 460, 310
        for titulo, h in zip(titulos, altos):
            negro = titulo in ("COSTURERA", "TORNERO")
            tinta = 0 if negro else 255
            hoja.caja(x0, y, x1, y + h - 24, 255 if negro else None, outline=255, width=7)
            if titulo == "VENDEDORA":
                elegido.caja(x0 + 7, y + 7, x1 - 7, y + h - 31)
            hoja.texto(((x0 + x1) // 2, y + 72), titulo, 118, tinta)
            for renglon in range(y + 145, y + h - 62, 40):
                hoja.caja(x0 + 34, renglon, x1 - 34 - int(azar.integers(0, 130)), renglon + 15, tinta)
            y += h
    return hoja.plano(), elegido.plano()


def lupa():
    hoja, elegido = diario()
    alto, ancho = hoja.shape
    H = cv2.getPerspectiveTransform(np.float32([[0, 0], [ancho, 0], [ancho, alto], [0, alto]]), np.float32([[190, 330], [1620, 130], [1870, 1980], [420, 2230]]))
    llevada = lambda m, P: np.clip(cv2.warpPerspective(m, P, (LADO, LADO), flags=cv2.INTER_AREA), 0, 1)  # noqa: E731
    en = lambda x, y: cv2.perspectiveTransform(np.float32([[[x, y]]]), H)[0, 0].astype(float)  # noqa: E731
    pagina, silueta = Lamina(False), llevada(np.ones_like(hoja), H)
    pagina.poner(silueta, PAPEL)
    pagina.poner(llevada(hoja, H), TINTA)
    pagina.filo(silueta, TINTA, 11)
    for i in range(6):  # el doblez
        trazo(pagina, [en(0, alto / 2) + (0, i * 13), en(ancho, alto / 2) + (0, i * 13)], max(2, 7 - i))
    yield "diario", [halo(pagina)]

    # De la página del catálogo quedan el aro y el mango.
    tinta, eje, fin = tinta_de("sears-111-lupa.jpg"), np.array([208.0, 231.0]), en(1200, 890)
    contorno, vidrio = (np.zeros(tinta.shape, np.uint8) for _ in range(2))
    cv2.ellipse(contorno, (208, 230), (203, 223), 0, 0, 360, 1, -1)
    cv2.fillPoly(contorno, [np.int32([(185, 440), (237, 440), (237, 500), (254, 530), (258, 600), (262, 880), (174, 880), (178, 600), (179, 530), (185, 500)])], 1)
    cv2.ellipse(vidrio, (208, 232), (186, 188), 0, 0, 360, 1, -1)
    M = cv2.getRotationMatrix2D(eje.tolist(), 38, 1.95)
    M[:, 2] += fin - eje
    linea, contorno = llevar(tinta, contorno.astype(np.float32), M, (0.25, 0.5))
    vidrio = borrosa(cv2.warpAffine(vidrio.astype(np.float32), M, (LADO, LADO)), 1.5)

    def mirar(donde):
        """Lo que se ve por la lente puesta en `donde`, dibujado en su lugar final."""
        lamina, x, y = Lamina(False), *(fin - AUMENTO * donde)
        Z = np.array([[AUMENTO, 0, x], [0, AUMENTO, y], [0, 0, 1]]) @ H
        lamina.poner(vidrio, PAPEL)
        lamina.poner(llevada(elegido, Z) * vidrio, COBALTO_PLACA)
        lamina.poner(llevada(hoja, Z) * vidrio, TINTA)
        for radio, desde, hasta, g in ((330, 200, 250, 26), (290, 206, 236, 14)):  # el brillo
            f = np.deg2rad(np.linspace(desde, hasta, 24))
            q = np.c_[fin[0] + radio * np.cos(f), fin[1] + radio * np.sin(f)]
            trazo(lamina, q, g + 14)
            trazo(lamina, q, g, PAPEL)
        return lamina

    lente = Lamina(False)
    lente.poner(contorno, PAPEL)
    lente.poner(linea * contorno * (1 - vidrio), TINTA)
    lente.pegar(mirar(fin))
    yield "lente", [halo(lente)]
    unidad = (lupa.caja[2] - lupa.caja[0]) / 100
    puntos = [np.array(a) + (np.array(b) - a) * i / TRAMO for a, b in zip(RECORRIDO, RECORRIDO[1:]) for i in range(TRAMO)]
    yield "vidrio", (mirar(fin + p * unidad) for p in puntos)


# Contorno de las dos piezas en el recorte del catálogo.
TAPA = [(124, 88), (133, 68), (152, 55), (200, 52), (242, 55), (262, 66), (276, 88), (304, 99), (316, 118), (317, 185), (300, 204), (270, 215), (230, 221), (180, 221), (130, 215), (100, 205), (87, 185), (86, 115), (92, 100), (110, 92)]
BASE = [(89, 320), (100, 305), (140, 293), (200, 289), (260, 293), (295, 305), (309, 320), (309, 408), (330, 416), (345, 430), (352, 445), (352, 550), (340, 568), (310, 582), (260, 591), (200, 593), (130, 590), (70, 578), (43, 558), (41, 540), (41, 445), (55, 425), (80, 412), (88, 405)]
RUMBO, GRANDE = 62, 3.1
D = np.array([np.sin(np.deg2rad(RUMBO)), np.cos(np.deg2rad(RUMBO))])
N = np.array([-D[1], D[0]])


def enchufe():
    foto = leer("hubbell-5426-enchufe.jpg").astype(np.uint8)
    marca = np.zeros_like(foto)
    marca[548:578, 136:250] = 255
    luz = cv2.GaussianBlur(cv2.inpaint(foto, marca, 7, cv2.INPAINT_TELEA), (0, 0), 1.6).astype(np.float32) / 255
    medio = np.array([1200, 1200.0])
    # Los cables siguen más allá del borde: al juntarse las piezas, su punta no queda a la vista.
    pasa = np.array([500.0, 0])

    def pieza(lamina, contorno, ancla, donde):
        """La foto da la forma y la luz; las líneas son nuestras."""
        M = cv2.getRotationMatrix2D(ancla, RUMBO, GRANDE)
        M[:, 2] += donde - np.array(ancla, float)
        clara = np.clip(cv2.warpAffine(luz, M, (LADO, LADO), flags=cv2.INTER_CUBIC, borderValue=1), 0, 1)
        clara = np.clip((clara - 0.42) / 0.5, 0, 1) ** 1.7
        lamina.grabar(clara * 0.93, forma(np.array(contorno, float) @ M[:, :2].T + M[:, 2]), 14, 60, 14)
        return M

    cara, tope = medio + D * 205 - pasa, medio - D * 470 + pasa
    patas, base, tapa, chispas = (Lamina(False) for _ in range(4))
    for lado in (-1, 1):
        a = tope - D * 40 + N * lado * 52 * GRANDE
        z = a + D * 300
        cana_de = lambda h: [a + N * h, z + N * h]  # noqa: E731, B023
        trazo(patas, cana_de(0), 78)
        trazo(patas, cana_de(0), 50, PAPEL)
        for h, g in ((-16, 5), (6, 7), (17, 11)):
            trazo(patas, cana_de(h), g)
        trazo(patas, [z - D * 40 - N * 36, z - D * 40 + N * 36], 9)
    yield "patas", [halo(patas)], pasa[0]

    fin = cara + D * 296 * GRANDE
    borde = np.array([2480, 1930.0]) - pasa
    cordon(base, np.vstack([curva(fin - D * 60, fin + D * 170, borde + (-90, 40), borde), curva(borde, borde + (90, -40), borde + (220, -190), borde + (440, -150))[1:]]))
    M = pieza(base, BASE, (200, 289), cara)
    for x in (148, 252):
        hoyo = np.zeros((LADO, LADO), np.uint8)
        cv2.ellipse(hoyo, np.int32(M @ (x, 327, 1)).tolist(), (44, 24), 90 - RUMBO, 0, 360, 255, -1, cv2.LINE_AA)
        base.poner(hoyo / np.float32(255), TINTA)
    yield "base", [halo(base)], -pasa[0]

    ini = tope - D * 165 * GRANDE
    borde = np.array([-60, 470.0]) + pasa
    cordon(tapa, np.vstack([curva(ini + D * 60, ini - D * 200, borde + (170, -40), borde), curva(borde, borde + (-170, 40), borde + (-320, 170), borde + (-430, 130))[1:]]))
    pieza(tapa, TAPA, (200, 215), tope)
    yield "tapa", [halo(tapa)], pasa[0]

    for lado in (-1, 1):
        for giro in (-24, 24):
            t, o = np.deg2rad(giro), medio - D * 70
            v = N * lado * np.cos(t) + D * np.sin(t)
            p = np.array([-v[1], v[0]])
            rayo = forma([o + v * 330, o + v * 504 - p * 66, o + v * 485 - p * 8, o + v * 640, o + v * 466 + p * 66, o + v * 485 + p * 8])
            chispas.poner(rayo, PAPEL)
            chispas.filo(rayo, TINTA, 13)
    yield "chispas", [halo(chispas)]


# Lo que abarca cada lámina, en el lienzo de 2400 × 2400.
buzon.caja = (200, 450, 2400, 2300)
calendario.caja = (400, 100, 2000, 2300)
lupa.caja = (150, 100, 2350, 2250)
archivador.caja = (200, 100, 2250, 2300)
papelero.caja = (350, 0, 2000, 2300)
campana.caja = (0, 250, 2400, 2300)
enchufe.caja = (0, 400, 2400, 2150)
LAMINAS = {f.__name__: f for f in (buzon, calendario, lupa, archivador, papelero, campana, enchufe)}


def guardar(nombre, pieza, cuadros, caja, corrido=0):
    """Recorta la pieza a lo que ocupa en todos sus cuadros y devuelve su lugar, en % de la lámina."""
    escala, calidad = FIJA if isinstance(cuadros, list) else TIRA
    chicos = [c.chica(escala=escala) for c in cuadros]
    ys, xs = np.nonzero(np.max([c[..., 3] for c in chicos], axis=0) > 8)
    paso = round(REJA * escala)
    x0, y0 = int(xs.min()) // paso, int(ys.min()) // paso
    x1, y1 = -(-(int(xs.max()) + 1) // paso), -(-(int(ys.max()) + 1) // paso)
    tira = np.vstack([c[y0 * paso : y1 * paso, x0 * paso : x1 * paso] for c in chicos])
    archivo = DESTINO / f"{nombre}-{pieza}.webp"
    Image.fromarray(tira).save(archivo, quality=calidad, alpha_quality=30, method=6)
    ancho, alto = caja[2] - caja[0], caja[3] - caja[1]
    por = lambda v, de: round(100 * v / de, 3)  # noqa: E731
    medida = {"nombre": pieza, "cuadros": len(chicos), "x": por(x0 * REJA - corrido - caja[0], ancho), "y": por(y0 * REJA - caja[1], alto)}
    return medida | {"ancho": por((x1 - x0) * REJA, ancho), "alto": por((y1 - y0) * REJA, alto)}, archivo.stat().st_size


def armar(nombre):
    lamina = LAMINAS[nombre]
    x0, y0, x1, y1 = lamina.caja
    piezas = [guardar(nombre, pieza, cuadros, lamina.caja, *corrido) for pieza, cuadros, *corrido in lamina()]
    print(f"{nombre}: {sum(p for _, p in piezas) / 1024:.0f} KB {[(m['nombre'], p // 1024) for m, p in piezas]}", flush=True)
    return nombre, {"proporcion": round((x1 - x0) / (y1 - y0), 4), "piezas": [m for m, _ in piezas]}


def main():
    DESTINO.mkdir(parents=True, exist_ok=True)
    indice = DESTINO / "medidas.json"
    medidas = json.loads(indice.read_text()) if indice.exists() else {}
    with Pool(4) as procesos:
        medidas |= procesos.map(armar, sys.argv[1:] or LAMINAS, chunksize=1)
    indice.write_text(json.dumps({n: medidas[n] for n in LAMINAS if n in medidas}, indent="\t") + "\n")


if __name__ == "__main__":
    main()
