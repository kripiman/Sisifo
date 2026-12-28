"""Las láminas de los avances (postulada, entrevista, oferta, aceptada) y de los paneles de ayuda. Las guarda `objetos.py`.

Lo antiguo es un grabado de su época; lo de hoy va en color plano (`hoy.py`).
"""

import cv2
import numpy as np

from busto import LADO
from dedos import borrosa
from escena import COBALTO_PLACA, TINTA
from hoy import carpeta, curriculum, descarga, disco, en, insignia, persona, placa, plano, renglon, sobre, visto
from lamina import PAPEL, YY, Lamina, forma
from recortes import matriz
from trazos import Pieza, cambios, contorno, copia, curva, elipse, estampa, halo, lazo, leer, mascara, punto, suave, tinta_de, trazo


def grabado(fuente, M, corte, llenos, huecos=(), borde=9, n=6):
    tinta = tinta_de(f"{fuente}.jpg")
    redondo = lambda nombre: lazo(contorno(fuente, nombre), n) if n else contorno(fuente, nombre)  # noqa: E731
    silueta = mascara(tinta.shape, *map(redondo, llenos), huecos=[contorno(fuente, h) for h in huecos])
    return estampa(tinta, silueta, M, corte, borde)


def mensajero():
    """El pequeño correo de Durero lleva el CV en la mano."""
    M = matriz(1, 0, (1300, 1575), (721, 829), espejo=True)
    jinete = halo(grabado("durero-mensajero", M, (0.34, 0.66), ["jinete"], ["patas"]), 8)
    T = plano(en(M, [(1082, 41)])[0] + (-6, -262), -13)
    lamina = Lamina(False)
    lamina.pegar(curriculum(T, 564, 712, "CV"))
    lamina.pegar(jinete)
    yield Pieza("jinete", lamina, {"gesto": "galopar", "eje": (1250, 1900), "pasos": 2, "dura": 720})
    sello = {"gesto": "brotar", "escala": 0.4, "pasos": 3, "dura": 180, "tras": 720}
    yield Pieza("visto", visto(en(T, [(308, -322)])[0], 122), sello)


def telefono():
    """El teléfono de 1900. La foto del catálogo da la forma y la luz; las líneas son nuestras."""
    fuente, M = "stewart-25e-telefono", matriz(1.36, 0, (156, 625), (0, 0))
    P = lambda q: en(M, q)  # noqa: E731
    parte = lambda nombre, n=0: forma(P(lazo(contorno(fuente, nombre), n) if n else contorno(fuente, nombre)))  # noqa: E731
    foto = cv2.GaussianBlur(leer(f"{fuente}.jpg"), (0, 0), 1.6)
    menor, mayor = np.percentile(foto, (0.5, 99))
    luz = np.clip((foto - menor) / (mayor - menor), 0, 1)
    luz = np.clip(cv2.warpAffine(luz, M, (LADO, LADO), flags=cv2.INTER_CUBIC, borderValue=1), 0, 1)
    clara = np.clip((luz - 0.1) / 0.72, 0, 1) ** 1.15

    base, cordon = Lamina(False), P(suave(contorno(fuente, "cordon")))
    trazo(base, cordon, 32)
    trazo(base, cordon - 4, 7, PAPEL)
    base.grabar(clara * 0.93, parte("tallo", 6), 11, 50, 11)
    plato = parte("plato", 10)
    base.grabar(clara * 0.93, plato, 11, 60, 11)
    trazo(base, P(suave([(524, 50), (498, 84), (502, 140), (534, 200), (584, 250), (640, 269), (690, 258)])), 9, TINTA, plato)
    trazo(base, P(suave([(540, 58), (516, 90), (522, 138), (552, 192), (594, 234), (640, 250)])), 7, PAPEL, plato)
    base.grabar(np.clip(clara * 0.8 + 0.1, 0, 0.8), parte("cono"), 11, 60, 11)
    for centro, radios, color, filo in (((699, 94), (93, 53), PAPEL, 11), ((701, 94), (78, 41), TINTA, 0), ((724, 128), (34, 16), (96, 100, 104), 0), ((719, 122), (34, 16), TINTA, 0)):
        boca = forma(P(elipse(centro, radios, giro=47)))
        base.poner(boca, color)
        if filo:
            base.filo(boca, TINTA, filo)
    auricular = Lamina(False)
    auricular.grabar(np.clip(clara * 1.25, 0, 0.93), parte("auri", 8), 11, 50, 11)
    for centro in ((200, 502), (312, 506)):
        trazo(auricular, P(elipse(centro, (21, 30))), 27)
        trazo(auricular, P(elipse(centro, (21, 30))), 12, PAPEL)
    ondas = Lamina(False)
    for centro, rumbo, radios in (((620, 160), -28, (264, 344)), ((264, 688), 180, (336, 416))):
        for r in radios:
            q = elipse(P([centro])[0], (r, r), rumbo - 24, rumbo + 24, n=30)
            trazo(ondas, q, 35)
            trazo(ondas, q, 21, PAPEL)
    yield Pieza("telefono", halo(base))
    yield Pieza("auricular", halo(auricular), {"gesto": "sonar", "giro": 9, "eje": P([(320, 506)])[0], "pasos": 2, "dura": 900})
    yield Pieza("ondas", ondas, {"gesto": "resonar", "dura": 900})


def llamada():
    """Suena el teléfono de 1900 y al otro lado aparece Julia Mamea, en videollamada."""
    T, x0, y0, x1, y1 = matriz(1, -4, (1500, 950), (1500, 950)), 640, 210, 2330, 1700
    vacia = Lamina(False)
    placa(vacia, T, x0, y0, x1, y1, 120, TINTA)
    pantalla = placa(vacia, T, x0 + 50, y0 + 50, x1 - 50, y1 - 50, 76, COBALTO_PLACA)
    busto = halo(grabado("quellinus-mamea", matriz(1.13, -4, (1580, 1195), (595, 800)), (0.16, 0.56), ["busto"], borde=10), 7)

    def con(baja):
        lamina = copia(vacia)
        if baja is not None:
            entra = copia(busto)
            entra.rgb, entra.alfa = np.roll(busto.rgb, baja, 0), np.roll(busto.alfa, baja, 0)
            entra.alfa[:baja] = 0
            lamina.pegar(entra, pantalla)
        yo = placa(lamina, T, x1 - 470, y0 + 100, x1 - 110, y0 + 470, 50, PAPEL)
        persona(lamina, yo, en(T, [(x1 - 290, y0 + 300)])[0], 185, TINTA)
        lamina.filo(yo, TINTA, 12)
        placa(lamina, T, 1130, y1 - 280, 1890, y1 - 100, 90, TINTA)
        micro, camara, cortar = en(T, [(1250, y1 - 190), (1510, y1 - 190), (1770, y1 - 190)])
        for boton, color in ((micro, PAPEL), (camara, PAPEL), (cortar, COBALTO_PLACA)):
            punto(lamina, boton, (118, color))
        trazo(lamina, [micro - (0, 22), micro + (0, 8)], 34)
        trazo(lamina, [micro + (-16, 38), micro + (16, 38)], 9)
        lamina.poner(forma(camara + [(-32, -22), (10, -22), (10, 22), (-32, 22)]), TINTA)
        lamina.poner(forma(camara + [(16, 0), (36, -20), (36, 20)]), TINTA)
        for lado in (-1, 1):
            trazo(lamina, [cortar - (24, 24 * lado), cortar + (24, 24 * lado)], 14, PAPEL)
        return halo(lamina, 12)

    ultimo = con(0)
    yield Pieza("pantalla", ultimo)
    yield Pieza("entra", [cambios(ultimo, con(baja)) for baja in (None, None, None, 420, 160)], {"dura": 1000})
    yield from telefono()


def paloma():
    """La paloma mensajera sale del celular con la carta sellada."""
    T, x0, y0, x1, y1 = matriz(1, 11, (1700, 1290), (1640, 1300)), 1150, 330, 2130, 2270
    celular = Lamina(False)
    placa(celular, T, x0, y0, x1, y1, 150, TINTA)
    placa(celular, T, x0 + 46, y0 + 46, x1 - 46, y1 - 46, 112, COBALTO_PLACA)
    placa(celular, T, 1540, y0 + 82, 1740, y0 + 134, 26, TINTA)
    placa(celular, T, x0 + 120, y1 - 400, x1 - 120, y1 - 170, 56, PAPEL)
    placa(celular, T, x0 + 168, y1 - 345, x0 + 278, y1 - 235, 28, TINTA)
    renglon(celular, T, x0 + 330, x0 + 720, y1 - 320, 30)
    renglon(celular, T, x0 + 330, x0 + 590, y1 - 252, 22)
    yield Pieza("celular", halo(celular, 13))

    eje = (1350, 1110)
    M = matriz(2.1, -6, eje, (450, 280))
    ave, carta = halo(grabado("tegetmeier-paloma", M, (0.2, 0.5), ["paloma"], borde=10), 8), Lamina(False)
    C = matriz(1, -7, en(M, [(14, 331)])[0] - (318, 16), (0, 0))
    papel = forma(en(C, [(0, 0), (460, 0), (460, 310), (0, 310)]))
    carta.poner(papel, PAPEL)
    for q, grosor in (((0, 310), (190, 145)), 11), (((460, 310), (270, 145)), 11), (((0, 0), (230, 190), (460, 0)), 13):
        trazo(carta, en(C, q), grosor)
    carta.filo(papel, TINTA, 13)
    centro, f = en(C, [(230, 186)])[0], np.linspace(0, 2 * np.pi, 80)
    lacre = forma(np.c_[np.cos(f), np.sin(f)] * (72 + 6 * np.sin(5 * f + 0.6) + 3 * np.sin(8 * f))[:, None] + centro)
    carta.poner(lacre, COBALTO_PLACA)
    carta.filo(lacre, TINTA, 10)
    trazo(carta, elipse(centro, (42, 42)), 8)
    vuelo = halo(carta, 7)
    vuelo.pegar(ave)
    # Parte chica, dentro de la pantalla.
    yield Pieza("paloma", halo(vuelo, 5), {"gesto": "llegar", "desde": (385, 0), "giro": 6, "escala": 0.42, "eje": eje, "pasos": 5, "dura": 800})


def credencial():
    """Cicerón, con la credencial de su trabajo nuevo."""
    fuente, M = "withouc-ciceron", matriz(1, 0, (446.6, 39.9), (0, 0))
    lamina, de = grabado(fuente, M, (0.18, 0.62), ["busto"], borde=10), lambda *q: np.array(q) * 0.665 + (420, 0)
    silueta, pin = lamina.alfa.copy(), de(1330, 2470)
    for a, b, c in (((846, 1500), (985, 1960), (1170, 2300)), ((1680, 1840), (1590, 2150), (1460, 2350))):
        q = curva(de(*a), de(*b), de(*c), pin, 40)
        rumbo = np.gradient(q, axis=0)
        rumbo /= np.linalg.norm(rumbo, axis=1)[:, None]
        ancho = np.c_[-rumbo[:, 1], rumbo[:, 0]] * 29
        cinta = forma(np.vstack([q + ancho, (q - ancho)[::-1]])) * silueta
        lamina.poner(cinta, COBALTO_PLACA)
        lamina.filo(cinta, TINTA, 10)
    yield Pieza("busto", halo(lamina))

    tarjeta, T = Lamina(False), plano(pin)
    punto(tarjeta, pin + (0, 6), (92, TINTA), (66, PAPEL), (26, TINTA))
    trazo(tarjeta, [pin + (0, 40), pin + (0, 96)], 46)
    trazo(tarjeta, [pin + (0, 44), pin + (0, 92)], 24, PAPEL)
    hoja = placa(tarjeta, T, -262, 84, 262, 724, 44, PAPEL)
    tarjeta.poner(hoja * (YY < pin[1] + 234), COBALTO_PLACA)
    tarjeta.filo(hoja, TINTA, 13)
    placa(tarjeta, T, -74, 126, 74, 162, 18, TINTA)
    foto = placa(tarjeta, T, -140, 280, 140, 554, 22, COBALTO_PLACA)
    mini = matriz(0.2331, 0, pin + (4, 408), (838, 559))
    gris = leer(f"{fuente}.jpg")
    luz = cv2.warpAffine(cv2.GaussianBlur(gris, (0, 0), 6), mini, (LADO, LADO))
    cabeza = np.clip(cv2.warpAffine(mascara(gris.shape, lazo(contorno(fuente, "busto"))), mini, (LADO, LADO)), 0, 1) * foto
    tarjeta.poner(cabeza, PAPEL)
    tarjeta.poner(cabeza * np.clip((0.55 - np.clip((luz - 85) / 90, 0, 1)) * 5, 0, 1), TINTA)
    tarjeta.filo(foto, TINTA, 9)
    renglon(tarjeta, T, -130, 130, 616, 30)
    renglon(tarjeta, T, -85, 85, 672, 18)
    yield Pieza("tarjeta", halo(tarjeta, 7), {"gesto": "mecer", "giro": -17, "eje": pin, "pasos": 2, "dura": 1100})


def candado():
    """El candado de 1891 se cierra con la huella."""
    fuente, M = "hibbard-candado", matriz(1.9, 0, (190, 600), (0, 0))
    tinta = np.clip(1 - leer(f"{fuente}.jpg") / 255 / 0.97, 0, 1)
    # Las líneas del metal son verticales: suavizar a lo largo quita las manchas y la raya del escaneo.
    peinada = cv2.GaussianBlur(tinta, (0, 0), sigmaX=0.5, sigmaY=16)
    peinada[620:662, 470:512] = peinada[560:602, 470:512]
    zona = mascara(tinta.shape, contorno(fuente, "metal"), huecos=[[(325, 540), (415, 540), (415, 720), (325, 720)]])
    zona = cv2.GaussianBlur(zona, (0, 0), 6)
    tinta = tinta * (1 - zona) + peinada * zona
    tinta[698:712, 345:382] = 1
    linea = borrosa(cv2.warpAffine(tinta, M, (LADO, LADO), flags=cv2.INTER_CUBIC), 1.5)
    linea = np.clip((linea - 0.34) / 0.3, 0, 1)
    arco, cuerpo, sube = Lamina(False), Lamina(False), 230
    arco.estampar(forma(en(M, suave(contorno(fuente, "arco"), 6))), linea, 12)
    # Las patas siguen dentro del cuerpo: al subir, no se ve su punta.
    fila = int(en(M, [(0, 228)])[0][1])
    arco.rgb[fila : fila + sube + 60], arco.alfa[fila : fila + sube + 60] = arco.rgb[fila - 4], arco.alfa[fila - 4]
    yield Pieza("arco", halo(arco), {"gesto": "llegar", "desde": (0, -sube), "pasos": 3, "dura": 360})
    cuerpo.estampar(forma(en(M, lazo(contorno(fuente, "cuerpo"), 5))), linea, 13)
    halo(cuerpo)

    centro, R = np.array([893, 1655.0]), 345
    surcos = ((38, 150, 60, (0, 0)), (88, 60, 190, (0.62, 0.74)), (138, 210, 110, (0.2, 0.3)), (188, 90, 220, (0.7, 0.8)), (238, 190, 60, (0.36, 0.44)))

    def huella(cuantos):
        lamina, m = insignia(centro, R, borde=18), disco(centro, R - 40)
        for r, izquierda, derecha, (a, b) in surcos[:cuantos]:
            lados = [[(-r, y) for y in np.linspace(izquierda, 0, 20)], elipse((0, 0), (r, r * 1.08), 180, 360, n=60), [(r, y) for y in np.linspace(0, derecha, 20)]]
            q = np.vstack(lados)
            q[:, 0] *= 1 - 0.1 * np.clip(q[:, 1] / 200, 0, 1)
            q += centro - (0, 10)
            for tramo in (q[: int(a * len(q))], q[int(b * len(q)) :]):
                if len(tramo):
                    trazo(lamina, tramo, 27, PAPEL, m)
        entero = copia(cuerpo)
        entero.pegar(lamina)
        return entero

    ultimo = huella(5)
    yield Pieza("cuerpo", ultimo)
    yield Pieza("huella", [cambios(ultimo, huella(n)) for n in (0, 1, 2, 3, 4)], {"dura": 600, "tras": 360})


def maquina():
    """De la máquina de escribir de 1891 sale una pantalla, renglón por renglón."""
    T, x0, y0, x1, y1 = matriz(1, -3, (1250, 900), (1250, 900)), 810, 80, 1730, 1400
    hoja = Lamina(False)
    placa(hoja, T, x0, y0, x1, y1, 100, TINTA)
    placa(hoja, T, x0 + 50, y0 + 50, x1 - 50, y1 - 50, 58, PAPEL)
    linea = lambda a, b, y, grosor, color=TINTA: renglon(hoja, T, x0 + a, x0 + b, y0 + y, grosor, color)  # noqa: E731
    linea(690, 760, 160, 62, COBALTO_PLACA)
    linea(150, 470, 160, 50)
    for hasta, y in ((770, 300), (720, 385), (770, 470), (690, 555), (740, 640)):
        linea(150, hasta, y, 26)
    linea(150, 480, 725, 26, COBALTO_PLACA)
    trazo(hoja, en(T, [(x0 + 540, y0 + 682), (x0 + 540, y0 + 768)]), 20, COBALTO_PLACA)
    halo(hoja, 12)
    # Lo que queda bajo el rodillo no se ve ni al final ni al partir.
    hoja.alfa *= YY < 1120
    yield Pieza("hoja", hoja, {"gesto": "llegar", "desde": (0, 600), "pasos": 7, "dura": 1050})
    huecos = [f"hueco{i}" for i in range(5)]
    yield Pieza("maquina", halo(grabado("howe-maquina", matriz(2, 0, (90, 935), (0, 0)), (0.42, 0.72), ["maquina"], huecos, n=0)))


def elefante():
    """El elefante de Schongauer guarda los papeles en su torre: nunca olvida."""
    for i, (nombre, dibujo, cae) in enumerate(
        (
            ("carpeta", carpeta(plano((1610, 392), 1), 380, -190, 300, (0.7, 0.48), r=32), 200),
            ("cv", curriculum(plano((1420, 470), -13), 330, 460), 230),
            ("sobre", sobre(plano((1815, 512), 14), 430, 290), 210),
        )
    ):
        yield Pieza(nombre, dibujo, {"gesto": "llegar", "desde": (0, -cae), "pasos": 4, "dura": 420, "tras": 160 * i})
    lamina = halo(grabado("schongauer-elefante", matriz(1, 0, (26, 532), (0, 0)), (0.36, 0.64), ["elefante"], borde=10, n=4))
    yield Pieza("elefante", lamina)
    yield Pieza("guardar", descarga((2010, 1290), 205), {"gesto": "brotar", "escala": 0.4, "pasos": 3, "dura": 180, "tras": 800})


# Lo que abarca cada lámina, en el lienzo de 2400 × 2400.
mensajero.caja = (250, 0, 2150, 2400)
llamada.caja = (50, 100, 2400, 2400)
paloma.caja = (50, 250, 2400, 2400)
credencial.caja = (450, 50, 1850, 2400)
candado.caja = (250, 550, 1550, 2300)
maquina.caja = (100, 50, 2350, 2400)
elefante.caja = (50, 100, 2350, 2300)
