"""Las láminas de los otros estados (vista, nueva, rechazada, descartada), de «Buscar ahora» y de cada IA. Las guarda `objetos.py`.

Lo antiguo es un grabado de su época; lo de hoy va en color plano (`hoy.py`).
"""

import cv2
import numpy as np

from busto import LADO
from dedos import borrosa
from escena import COBALTO_PLACA, TINTA
from hoy import curriculum, en, globo, letras, placa, plano, renglon, tarjeta, visto
from lamina import PAPEL, YY, Lamina, forma
from recortes import matriz
from trazos import AQUI, Pieza, cambios, contorno, copia, elipse, estampa, halo, lazo, leer, mascara, punto, silueta_de, suave, tinta_de, trazo

METAL = (150, 158, 164)


def tinta_plana(fuente, papel):
    """Cuando el dibujo casi no deja ver el papel: su tono va dado y no se mide alrededor."""
    return np.clip(1 - leer(f"{fuente}.jpg") / papel, 0, 1)


def limpia(silueta, radio):
    """Sin dientes en el borde, que el contorno marcaría."""
    return (borrosa(silueta, radio) > 0.5).astype(np.float32)


def llevada(tinta, M, desde, ancho, foco):
    """La tinta en el lienzo, de blanco a negro entre `desde` y `desde + ancho`."""
    a = borrosa(cv2.warpAffine(tinta, M, (LADO, LADO), flags=cv2.INTER_CUBIC), foco)
    return np.clip((a - desde) / ancho, 0, 1)


def pin(lamina, centro, radio, largo, borde, ojo):
    """El marcador de un mapa. `largo` va del centro a la punta."""
    m = forma(np.vstack([elipse(centro, (radio, radio), 145, 395, n=50), [centro + np.array([0, largo])]]))
    lamina.poner(m, COBALTO_PLACA)
    lamina.filo(m, TINTA, borde)
    punto(lamina, centro, (ojo, PAPEL))


def anteojos():
    """Los anteojos de 1896 leen el aviso: en cada cristal se ve más grande."""
    fuente, T = "american-optical-anteojos", matriz(1, -5, (1200, 1200), (1200, 1200))
    x0, y0, x1, y1 = 560, 90, 1840, 2310
    celular = Lamina(False)
    placa(celular, T, x0, y0, x1, y1, 170, TINTA)
    placa(celular, T, x0 + 52, y0 + 52, x1 - 52, y1 - 52, 126, PAPEL)
    placa(celular, T, 1080, y0 + 96, 1320, y0 + 150, 27, TINTA)
    celular.filo(placa(celular, T, x0 + 170, y0 + 300, x0 + 470, y0 + 600, 50, COBALTO_PLACA), TINTA, 12)
    renglon(celular, T, x0 + 570, x1 - 180, y0 + 380, 64)
    renglon(celular, T, x0 + 570, x1 - 330, y0 + 510, 42)
    for i, largo in enumerate((930, 860, 930, 700, 900, 930, 620)):
        renglon(celular, T, x0 + 180, x0 + 180 + largo, y0 + 780 + 130 * i, 38)
    placa(celular, T, x0 + 170, y1 - 420, x1 - 170, y1 - 200, 110, COBALTO_PLACA, 12)
    renglon(celular, T, 1010, 1390, y1 - 310, 40, PAPEL)
    yield Pieza("celular", halo(celular, 13))

    centro = (1200, 700)
    M = matriz(1.24, -5, centro, (915, 250))
    metal = tinta_de(f"{fuente}.jpg", papel=21)
    # Entre las patillas está el texto del catálogo.
    metal[455:885, 455:1360] = 0
    aros = [contorno(fuente, "izquierda"), contorno(fuente, "derecha")]
    for aro in aros:
        metal *= 1 - mascara(metal.shape, aro.mean(0) + (aro - aro.mean(0)) * 0.955)
    lentes = Lamina(False)
    # El logotipo del aviso y su título.
    for aro, mira, aumento in zip(aros, en(T, [(x0 + 320, y0 + 450), (x0 + 860, y0 + 440)]), (1.5, 1.0)):
        q = en(M, aro)
        c, cristal = q.mean(0), forma(q)
        lentes.poner(cristal, PAPEL)
        lupa = matriz(aumento, 0, c, mira)
        hay = cv2.warpAffine(celular.alfa, lupa, (LADO, LADO)) * cristal
        lentes.rgb += (cv2.warpAffine(celular.rgb, lupa, (LADO, LADO)) - lentes.rgb) * hay[..., None]
        for corre, ancho in ((-139, 46), (-79, 22)):
            trazo(lentes, c + [(corre - 210, 361), (corre + 210, -361)], ancho, PAPEL, cristal)
        vuelta = np.vstack([q, q[:1]])
        trazo(lentes, vuelta, 21)
        trazo(lentes, vuelta - 2, 5, PAPEL)
    lentes.poner(cv2.dilate(llevada(metal, M, 0.16, 0.22, 1.6), np.ones((5, 5))), TINTA)
    yield Pieza("anteojos", halo(lentes, 9), {"gesto": "llegar", "desde": (0, -420), "giro": -7, "eje": centro, "pasos": 5, "dura": 620})
    yield Pieza("visto", visto((1830, 1960), 215), {"gesto": "brotar", "escala": 0.4, "pasos": 3, "dura": 180, "tras": 700})


def voceador():
    """El voceador de 1799 trae el aviso en el sombrero."""
    fuente, M = "rowlandson-voceador", matriz(1.5, 0, (40, 330), (0, 0))
    img = cv2.imread(str(AQUI / f"fuentes/{fuente}.jpg")).astype(np.float32)
    # El canal más claro deja la línea y borra la acuarela; el color dice dónde termina la figura.
    tinta = np.clip(1 - img.max(-1) / 225, 0, 1)
    color = np.abs(img - np.median(img[60:300, 1150:1400].reshape(-1, 3), 0)).max(-1) / 255
    color[1165:], color[:, :95] = 0, 0
    parte = lambda nombre: mascara(tinta.shape, contorno(fuente, nombre))  # noqa: E731
    pie, cartel = parte("pie"), contorno(fuente, "cartel")
    tinta[1190:] *= pie[1190:]
    figura = np.maximum(silueta_de(np.maximum(color * 1.6, tinta), 0.24, 13), parte("copa"))
    figura = np.maximum(figura * (1 - parte("axila")), pie)
    tinta *= 1 - mascara(tinta.shape, cartel.mean(0) + (cartel - cartel.mean(0)) * 0.94)
    lamina = estampa(tinta, limpia(figura, 4), M, (0.42, 0.62), 10)
    T = plano(en(M, [cartel.mean(0)])[0], -8)
    placa(lamina, T, -190, -120, 10, 80, 36, COBALTO_PLACA, 10)
    for desde, hasta, y, grosor in ((55, 200, -80, 34), (55, 170, 0, 26), (55, 200, 66, 26), (-180, 160, 142, 26)):
        renglon(lamina, T, desde, hasta, y, grosor)
    yield Pieza("voceador", halo(lamina, 10), {"gesto": "galopar", "eje": (1100, 2200), "pasos": 2, "dura": 620})
    boca, ondas = en(M, [(1395, 415)])[0], Lamina(False)
    for r in (130, 220):
        q = elipse(boca - (40, -14), (r, r), -58, 14, n=30)
        trazo(ondas, q, 40)
        trazo(ondas, q, 23, PAPEL)
    yield Pieza("ondas", ondas, {"gesto": "resonar", "dura": 900})
    yield Pieza("globo", globo(1, en(M, [(1010, 20)])[0], 185), {"gesto": "brotar", "escala": 0.3, "pasos": 3, "dura": 200, "tras": 420})


def puerta():
    """La puerta de 1893 se cierra y el CV queda afuera."""
    fuente, M = "paine-puerta", matriz(1, 0, (330, 60), (0, 0))
    gris = leer(f"{fuente}.jpg")
    # La página está en sombra: cada línea se mide contra el blanco que tiene al lado.
    blanco = cv2.GaussianBlur(cv2.dilate(gris, np.ones((11, 11))), (0, 0), 6)
    tinta = np.clip(1 - gris / np.maximum(blanco, 1), 0, 1)
    cerrada = estampa(tinta, mascara(tinta.shape, contorno(fuente, "marco")), M, (0.17, 0.46), 12)
    q = en(M, contorno(fuente, "hoja"))
    T = plano(q[1:3].mean(0) + (-78, 60))
    placa(cerrada, T, -46, -150, 46, 150, 40, TINTA)
    placa(cerrada, T, -32, -136, 32, 136, 28, PAPEL)
    placa(cerrada, T, -170, 34, 14, 82, 24, TINTA)
    punto(cerrada, en(T, [(0, -74)])[0], (52, COBALTO_PLACA))
    vano, sin_hoja = forma(q), copia(cerrada)
    sin_hoja.poner(vano, COBALTO_PLACA)
    sin_hoja.filo(vano, TINTA, 12)
    hoja = cerrada.rgb.copy()
    halo(cerrada, 12)

    def abierta(grados):
        lamina, f = copia(sin_hoja), np.deg2rad(grados)
        lejos, ojos = 1 / (1 + 0.42 * np.sin(f)), q[0, 1] + 900
        x = q[0, 0] + (q[1, 0] - q[0, 0]) * np.cos(f) * lejos
        destino = np.float32([q[0], (x, ojos + (q[1, 1] - ojos) * lejos), (x, ojos + (q[2, 1] - ojos) * lejos), q[3]])
        m = forma(destino)
        girada = cv2.warpPerspective(hoja, cv2.getPerspectiveTransform(np.float32(q), destino), (LADO, LADO))
        lamina.rgb += (girada - lamina.rgb) * m[..., None]
        lamina.filo(m, TINTA, 12)
        cuadro = cambios(cerrada, halo(lamina, 12))
        # El vano va entero: si no, asoma la cerradura de la puerta cerrada.
        cuadro.alfa[vano > 0.5] = 1
        return cuadro

    yield Pieza("puerta", cerrada)
    yield Pieza("cierra", [abierta(g) for g in (64, 64, 46, 24, 9)], {"dura": 700})
    afuera = {"gesto": "llegar", "desde": (-260, -190), "giro": -20, "escala": 0.8, "eje": (1650, 2200), "pasos": 4, "dura": 460, "tras": 520}
    yield Pieza("cv", curriculum(plano((1650, 1840), 11), 640, 830, "CV"), afuera)


def papelero():
    """El aviso cae al papelero de alambre de 1894."""
    fuente, M = "barbee-papelero", matriz(2.25, 0, (270, 600), (0, 0))
    gris = leer(f"{fuente}.jpg")
    # Manchas de la página y el comienzo de su rótulo.
    gris[:8], gris[775:, 500:], gris[690:745, 700:] = 255, 255, 255
    tinta = np.clip(1 - gris / 250, 0, 1)
    boca = lazo(contorno(fuente, "boca"), 4)
    lleno = silueta_de(np.maximum(tinta, mascara(tinta.shape, boca)), 0.3, 25)
    lleno = np.clip(borrosa(cv2.warpAffine(lleno, M, (LADO, LADO)), 2) * 3 - 1, 0, 1)
    alambre = llevada(tinta, M, 0.17, 0.22, 2)
    fondo, frente = Lamina(False), Lamina(False)
    fondo.poner(lleno, PAPEL)
    fondo.poner(alambre * forma(en(M, boca)), TINTA)
    yield Pieza("fondo", halo(fondo, 12))
    lugar = (1230, 930)
    cae = {"gesto": "llegar", "desde": (120, -640), "giro": -50, "eje": lugar, "pasos": 5, "dura": 620}
    yield Pieza("aviso", tarjeta(plano(lugar, 62, 1.85), COBALTO_PLACA), cae)
    # El aro de adelante tapa el aviso; el de atrás, no.
    labio = en(M, suave(contorno(fuente, "boca")[12:26])) - (0, 16)
    delante = forma(np.vstack([labio, [(270, 2400), (2130, 2400)]])) * lleno
    frente.poner(cv2.dilate(alambre, np.ones((3, 3))) * delante, TINTA)
    yield Pieza("frente", frente)


def sabueso():
    """El sabueso de Landseer da con los avisos."""
    fuente, M = "landseer-sabueso", matriz(1.52, 0, (20, 560), (0, 0))
    tinta = tinta_plana(fuente, 232)
    yield Pieza("sabueso", halo(estampa(tinta, mascara(tinta.shape, lazo(contorno(fuente, "busto"), 4)), M, (0.3, 0.62), 11), 10))
    chapa, argolla = Lamina(False), en(M, [(575, 935)])[0] - (0, 105)
    punto(chapa, argolla, (84, TINTA), (56, PAPEL))
    pin(chapa, argolla + (0, 165), 132, 236, 14, 100)
    yield Pieza("chapa", halo(chapa, 8), {"gesto": "mecer", "giro": 16, "eje": argolla, "pasos": 2, "dura": 900})
    for i, (x, y, grados, marcada) in enumerate(((1960, 1640, -4, False), (1930, 730, 5, False), (1980, 330, -5, True))):
        aviso = tarjeta(plano((x, y), grados, 1.12), COBALTO_PLACA if marcada else TINTA, marcada)
        yield Pieza(f"aviso{i}", aviso, {"gesto": "brotar", "escala": 0.4, "pasos": 3, "dura": 220, "tras": 260 * i + 160})


def pintor():
    """Claude Gellée, el pintor Claudio de Lorena, contesta por chat."""
    fuente, M = "hesse-gellee", matriz(1.5, 0, (30, 130), (0, 0))
    tinta = tinta_plana(fuente, 214)
    yield Pieza("retrato", halo(estampa(tinta, mascara(tinta.shape, lazo(contorno(fuente, "busto"), 4)), M, (0.2, 0.72), 11), 11))
    vacio, T = Lamina(False), plano((0, 0))
    m = np.maximum(placa(vacio, T, 1380, 110, 2350, 790, 130, COBALTO_PLACA), forma([(1530, 760), (1330, 1010), (1810, 760)]))
    vacio.poner(m, COBALTO_PLACA)
    vacio.filo(m, TINTA, 15)

    def escribe(salta):
        lamina = copia(vacio)
        for i, x in enumerate((1640, 1860, 2080)):
            punto(lamina, (x, 460 - (36 if i == salta else 0)), (112, PAPEL))
        return cambios(respuesta, halo(lamina, 11))

    respuesta = copia(vacio)
    for y, hasta in ((300, 2210), (440, 2210), (580, 1880)):
        renglon(respuesta, T, 1520, hasta, y, 58, PAPEL)
    yield Pieza("globo", halo(respuesta, 11))
    yield Pieza("escribe", [escribe(i) for i in (0, 1, 2, 0, 1)], {"dura": 1100})


def aerostato():
    """El globo de Montgolfier sube con un celular por canasto."""
    fuente, M = "faujas-globo", matriz(1.02, 0, (590, 30), (0, 0))
    tinta = tinta_de(f"{fuente}.jpg", papel=61)
    lamina, T = Lamina(False), plano((1200, 2030))
    for a, x in (((1035, 1690), -230), ((1365, 1690), 230), ((1130, 1700), -90), ((1270, 1700), 90)):
        trazo(lamina, [a, en(T, [(x, -250)])[0]], 15)
    placa(lamina, T, -480, -270, 480, 270, 90, TINTA)
    placa(lamina, T, -440, -230, 440, 230, 56, COBALTO_PLACA)
    lamina.pegar(tarjeta(plano((1200, 2030), 0, 1.12), COBALTO_PLACA))
    halo(lamina, 11)
    lamina.pegar(halo(estampa(tinta, limpia(silueta_de(tinta, 0.2, 21), 7), M, (0.16, 0.5), 10), 10))
    yield Pieza("globo", lamina, {"gesto": "llegar", "desde": (0, 420), "giro": 4, "eje": (1200, 900), "pasos": 7, "dura": 1200})


def llave():
    """La llave gótica se conecta por USB-C."""
    fuente, giro, punta = "laing-llave", -48, (1700, 1420)
    M = matriz(0.98, giro, punta, (398, 1950))
    tinta = tinta_de(f"{fuente}.jpg")
    silueta = limpia(silueta_de(tinta, 0.38, 15), 5) * (1 - mascara(tinta.shape, contorno(fuente, "hueco")))
    # Un enchufe entra por el extremo hueco de la llave; el otro queda suelto.
    U, W, cable = plano(punta, giro), plano((790, 1968), 71), Lamina(False)
    curso = suave([*en(U, [(0, 380), (0, 520)]), (2230, 2060), (1860, 2250), (1330, 2120), (980, 1900), (760, 1980)], 24)
    trazo(cable, curso, 92)
    trazo(cable, curso, 62, COBALTO_PLACA)
    placa(cable, U, -84, -30, 84, 190, 40, METAL, 14)
    placa(cable, W, -84, 190, 84, 480, 40, METAL, 14)
    placa(cable, W, -44, 400, 44, 440, 20, TINTA)
    for P, arriba, abajo, estrias in ((U, 120, 430, 300), (W, -60, 250, 0)):
        placa(cable, P, -128, arriba, 128, abajo, 50, TINTA)
        placa(cable, P, -112, arriba + 16, 112, abajo - 16, 38, COBALTO_PLACA)
        for y in (0, 40, 80):
            trazo(cable, en(P, [(-60, estrias + y), (60, estrias + y)]), 16, PAPEL)
    yield Pieza("cable", halo(cable, 10), {"gesto": "llegar", "desde": (190, 170), "pasos": 4, "dura": 520})
    yield Pieza("llave", halo(estampa(tinta, silueta, M, (0.3, 0.56), 9), 10))
    ojal, ficha = en(M, [(100, 330)])[0], Lamina(False)
    aro, F = elipse(ojal + (0, 60), (46, 96)), plano(ojal)
    trazo(ficha, aro, 26)
    trazo(ficha, aro, 10, PAPEL)
    placa(ficha, F, -250, 130, 250, 480, 60, COBALTO_PLACA, 15)
    letras(ficha, F, "API", (0, 312), 300, PAPEL)
    yield Pieza("ficha", halo(ficha, 9), {"gesto": "mecer", "giro": 14, "eje": ojal, "pasos": 2, "dura": 1000, "tras": 420})


def codice():
    """Del códice sale una terminal."""
    fuente, M = "weissenbruch-libro", matriz(1.6, 0, (32, 1290), (0, 0))
    T, vacia = plano((1090, 830), -2), Lamina(False)
    placa(vacia, T, -720, -640, 640, 720, 90, TINTA)
    placa(vacia, T, -686, -470, 606, 686, 40, COBALTO_PLACA)
    for x in (-590, -480, -370):
        punto(vacia, en(T, [(x, -552)])[0], (62, PAPEL))

    def con(cursor):
        lamina = copia(vacia)
        trazo(lamina, en(T, [(-480, -250), (-250, -60), (-480, 130)]), 92, PAPEL)
        if cursor:
            trazo(lamina, en(T, [(-120, 150), (190, 150)]), 92, PAPEL)
        halo(lamina, 12)
        # Lo que tapa el libro no se guarda.
        lamina.alfa *= YY < 1560
        return lamina

    ultimo = con(True)
    yield Pieza("terminal", ultimo)
    yield Pieza("cursor", [cambios(ultimo, con(cursor)) for cursor in (False, True)] * 3, {"dura": 1300})
    tinta = tinta_de(f"{fuente}.jpg", papel=81)
    yield Pieza("libro", halo(estampa(tinta, mascara(tinta.shape, contorno(fuente, "libro")), M, (0.24, 0.56), 11), 10))


def proyectil():
    """El proyectil de Julio Verne va a la luna, marcada como destino en el mapa."""
    luna, casco = tinta_plana("bayard-luna", 205), tinta_plana("bayard-proyectil", 215)
    L, giro = matriz(2.45, 0, (1560, 830), (320, 313)), 38
    P = matriz(0.8, giro, (790, 1590), (470, 730))
    yield Pieza("luna", halo(estampa(luna, mascara(luna.shape, contorno("bayard-luna", "disco")), L, (0.3, 0.62), 14), 12))
    nave, F = Lamina(False), plano(en(P, [(470, 1330)])[0], giro)
    for ancho, largo, color in ((250, 520, TINTA), (222, 470, COBALTO_PLACA), (116, 290, PAPEL)):
        llama = [(-ancho, 0), (-ancho * 0.82, largo * 0.4), (0, largo), (ancho * 0.82, largo * 0.4), (ancho, 0)]
        nave.poner(forma(en(F, suave(llama))), color)
    halo(nave, 9)
    nave.pegar(halo(estampa(casco, mascara(casco.shape, contorno("bayard-proyectil", "casco")), P, (0.36, 0.74), 11), 11))
    yield Pieza("nave", nave, {"gesto": "llegar", "desde": (-560, 700), "pasos": 6, "dura": 900})
    destino = Lamina(False)
    pin(destino, np.array([1700, 560]), 190, 390, 16, 146)
    yield Pieza("destino", halo(destino, 9), {"gesto": "brotar", "escala": 0.3, "pasos": 3, "dura": 220, "tras": 700})


# Lo que abarca cada lámina, en el lienzo de 2400 × 2400.
anteojos.caja = voceador.caja = llave.caja = (0, 0, 2400, 2400)
puerta.caja = (250, 0, 2150, 2400)
papelero.caja = (150, 0, 2250, 2400)
sabueso.caja = pintor.caja = proyectil.caja = (0, 50, 2400, 2400)
aerostato.caja = (500, 0, 1900, 2400)
codice.caja = (0, 100, 2400, 2400)
