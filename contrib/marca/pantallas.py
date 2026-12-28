"""Las láminas de las pantallas vacías, la campana de Pendientes y el error de carga. Las guarda `objetos.py`.

Lo antiguo es un grabado o una estampa de su época; lo de hoy va en color plano (`hoy.py`).
"""

import cv2
import numpy as np

from busto import LADO
from dedos import borrosa
from escena import COBALTO_PLACA, TINTA
from hoy import carpeta, disco, en, globo, placa, plano, renglon, sin_red, tarjeta
from lamina import PAPEL, XX, YY, Lamina, forma
from recortes import matriz
from trazos import (
    Pieza,
    cambios,
    contorno,
    copia,
    curva,
    elipse,
    estampa,
    halo,
    lazo,
    leer,
    llevar,
    mascara,
    punto,
    silueta_de,
    tinta_de,
    trazo,
)


def cuenta(base, centro, radio, **mueve):
    """El globo con los avisos sin ver: baja de tres a cero."""

    def con(n):
        lamina = copia(base)
        lamina.pegar(globo(n, centro, radio))
        return lamina

    ultimo = con(0)
    return ultimo, Pieza("cuenta", [cambios(ultimo, con(n)) for n in (3, 2, 1)], {"dura": 840, **mueve})


def tinta_de_estampa(archivo):
    """De una estampa en color: las masas negras y las líneas, sin el tono de la tela."""
    gris = cv2.GaussianBlur(leer(archivo), (0, 0), 1).astype(np.uint8)
    redondo = lambda n: cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (n, n))  # noqa: E731
    fina = cv2.morphologyEx(gris, cv2.MORPH_BLACKHAT, redondo(17)).astype(np.float32)
    gruesa = cv2.morphologyEx(cv2.medianBlur(gris, 11), cv2.MORPH_BLACKHAT, redondo(31)).astype(np.float32)
    return np.clip(np.maximum.reduce([(fina - 34) / 34, (gruesa - 20) / 16, (92 - gris.astype(np.float32)) / 24]), 0, 1)


def lectora():
    """Una mujer de Utamaro leía una carta; ahora mira su celular."""
    fuente, centro, radio = "utamaro-lectora", (1200, 1465), 915
    M = matriz(1.25, 0, centro, (810, 920))
    tinta = tinta_de_estampa(f"{fuente}.jpg")
    tinta *= 1 - mascara(tinta.shape, contorno(fuente, "mancha0"), contorno(fuente, "mancha1"))
    calco = lambda nombre, borde: estampa(tinta, mascara(tinta.shape, lazo(contorno(fuente, nombre), 4)), M, (0.25, 0.6), borde)  # noqa: E731
    lamina, sol, mujer = Lamina(False), disco(centro, radio), halo(calco("mujer", 11))
    lamina.poner(sol, COBALTO_PLACA)
    lamina.filo(sol, TINTA, 15)
    lamina.pegar(mujer, np.maximum(sol, (YY < centro[1] + 60).astype(np.float32)))
    trazo(lamina, elipse(centro, (radio, radio), 4, 176, n=160), 15)

    # El celular, de espaldas a nosotros: la pantalla la ve ella. Del lado de ella se ve el canto.
    ancho, alto = 190, 366
    donde = en(M, [(1140, 512)])[0] - (0, alto)
    T, fono, espalda = plano(donde, 5), Lamina(False), Lamina(False)
    placa(fono, T, -204, -alto - 2, 60, alto + 2, 62, PAPEL, 14)
    for a, b in ((-190, -130), (-90, 0)):
        trazo(fono, en(T, [(-186, a), (-186, b)]), 15)
    placa(espalda, plano((1200, 1200)), -ancho, -alto, ancho, alto, 66, TINTA)
    placa(espalda, plano((1200, 1200)), 34 - ancho, 34 - alto, 208 - ancho, 208 - alto, 48, PAPEL)
    lente = lambda x, y, *capas: punto(espalda, (1200 - ancho + x, 1200 - alto + y), *capas)  # noqa: E731
    lente(84, 84, (62, TINTA), (30, COBALTO_PLACA))
    lente(158, 158, (62, TINTA), (30, COBALTO_PLACA))
    lente(158, 84, (30, TINTA))
    recta = np.float32([(1200 + x, 1200 + y) for x, y in ((-ancho, -alto), (ancho, -alto), (ancho, alto), (-ancho, alto))])
    fuga = np.float32(en(T, [(-160, -alto), (ancho - 6, 34 - alto), (ancho - 6, alto - 26), (-160, alto)]))
    H = cv2.getPerspectiveTransform(recta, fuga)
    espalda.rgb = cv2.warpPerspective(espalda.rgb, H, (LADO, LADO), flags=cv2.INTER_CUBIC)
    espalda.alfa = np.clip(cv2.warpPerspective(espalda.alfa, H, (LADO, LADO)), 0, 1)
    fono.pegar(espalda)
    lamina.pegar(halo(fono, 10))
    lamina.pegar(calco("dedo", 9))
    lamina.pegar(calco("puno", 9))
    # Bajo el pulgar, la mano sigue sin corte.
    lamina.pegar(mujer, forma(en(M, [(920, 532), (986, 532), (1050, 538), (1095, 538), (1095, 660), (920, 660)])))
    ultimo, tira = cuenta(lamina, en(T, [(ancho + 22, 30 - alto)])[0], 172)
    yield Pieza("mujer", ultimo)
    yield tira


def reloj():
    """Un reloj de bolsillo dentro de uno inteligente."""
    fuente, centro, eje = "busiest-house-reloj.jpg", (336, 585), np.array([1200, 1290.0])
    tinta = tinta_de(fuente)
    # Se le borran las agujas: van aparte, en cobalto.
    cv2.polylines(tinta, [np.int32([(162, 642), (337, 586), (470, 630)])], False, 0, 30)
    cv2.circle(tinta, (337, 586), 26, 0, -1)
    pie, cuello, boton = [(210, 840), (462, 840), (466, 855), (440, 862), (230, 862), (206, 852)], [(295, 240), (390, 240), (378, 320), (308, 320)], [(446, 326), (470, 310), (495, 342), (480, 360)]
    silueta = mascara(tinta.shape, elipse(centro, (284, 284)), elipse((343, 152), (119, 119)), pie, cuello, boton)
    yy, xx = np.mgrid[: tinta.shape[0], : tinta.shape[1]]
    silueta[(np.hypot(xx - 343, yy - 152) < 90) & (tinta < 0.12) & (yy < 232)] = 0
    silueta = cv2.morphologyEx(silueta, cv2.MORPH_OPEN, np.ones((3, 3)))

    lamina, L = Lamina(False), plano((0, 0))
    placa(lamina, L, 800, 40, 1600, 700, 90, TINTA)
    placa(lamina, L, 800, 1880, 1600, 2360, 90, TINTA)
    for y in (2090, 2190, 2290):
        punto(lamina, (1200, y), (74, COBALTO_PLACA))
    placa(lamina, L, 1880, 1080, 1990, 1330, 46, TINTA)
    placa(lamina, L, 1880, 1420, 1960, 1620, 30, TINTA)
    placa(lamina, L, 470, 560, 1930, 2020, 330, TINTA)
    placa(lamina, L, 530, 620, 1870, 1960, 280, PAPEL)
    halo(lamina, 14)
    lamina.pegar(halo(estampa(tinta, silueta, matriz(2.12, 0, eje, centro), (0.2, 0.5), 10), 10))
    yield Pieza("caja", lamina)
    # Una hora completa: el minutero da la vuelta y el horario avanza lo suyo.
    for nombre, grados, largo, grosor, vuelta in (("horario", 300, 300, 62, -30), ("minutero", 60, 430, 44, -360)):
        aguja, f = Lamina(False), np.deg2rad(grados)
        rumbo = np.array([np.sin(f), -np.cos(f)])
        trazo(aguja, [eje - rumbo * 70, eje + rumbo * largo], grosor + 22)
        trazo(aguja, [eje - rumbo * 70, eje + rumbo * largo], grosor, COBALTO_PLACA)
        if nombre == "minutero":
            punto(aguja, eje, (120, TINTA), (56, PAPEL))
        yield Pieza(nombre, aguja, {"gesto": "llegar", "giro": vuelta, "eje": eje, "pasos": 12, "dura": 1200})


def celular(M):
    """La lista de avisos, con uno elegido."""
    lamina = Lamina(False)
    placa(lamina, M, -560, -1060, 560, 1060, 150, TINTA)
    placa(lamina, M, -510, -1010, 510, 1010, 110, PAPEL)
    placa(lamina, M, -140, -975, 140, -905, 35, TINTA)
    renglon(lamina, M, -430, 120, -800, 74)
    for i, y in enumerate((-560, -230, 100, 430, 760)):
        elegida = i == 1
        placa(lamina, M, -440, y - 140, 440, y + 140, 50, COBALTO_PLACA if elegida else PAPEL, 0 if elegida else 12)
        placa(lamina, M, -400, y - 100, -200, y + 100, 34, PAPEL if elegida else TINTA)
        largos = (380, 300, 180) if elegida else (330 - 60 * (i % 3), 380 - 70 * (i % 2), 120 + 60 * (i % 3))
        for baja, hasta, grosor in zip((-56, 16, 72), largos, (46, 28, 28) if elegida else (46, 24, 24)):
            renglon(lamina, M, -140, hasta, y + baja, grosor, PAPEL if elegida else TINTA)
    return halo(lamina)


def lupa():
    """La lupa de 1902 recorre los avisos de un celular y para en el elegido."""
    T, aumento, tramo = plano((900, 1210), -7), 1.42, 4
    yield Pieza("celular", celular(T))
    # De la página del catálogo quedan el aro y el mango.
    tinta, eje, fin = tinta_de("sears-111-lupa.jpg"), np.array([208.0, 231.0]), en(T, [(150, -230)])[0]
    mango = [(185, 440), (237, 440), (237, 500), (254, 530), (258, 600), (262, 880), (174, 880), (178, 600), (179, 530), (185, 500)]
    M = matriz(2.05, -38, fin, eje)
    linea, silueta = llevar(tinta, mascara(tinta.shape, elipse((208, 230), (203, 223)), mango), M, (0.25, 0.5))
    vidrio = mascara(tinta.shape, elipse((208, 232), (186, 188)))
    vidrio = borrosa(cv2.warpAffine(vidrio, M, (LADO, LADO)), 1.5)

    def mirar(donde):
        """Lo que se ve por la lente puesta en `donde`, dibujado en su lugar final."""
        lamina, Z = Lamina(False), T * aumento
        Z[:, 2] = fin + aumento * (T[:, 2] - donde)
        lamina.poner(vidrio, PAPEL)
        lamina.pegar(celular(Z), vidrio)
        for radio, desde, hasta, g in ((330, 200, 250, 26), (290, 206, 236, 14)):  # el brillo
            for grosor, color in ((g + 14, TINTA), (g, PAPEL)):
                trazo(lamina, elipse(fin, (radio, radio), desde, hasta, n=24), grosor, color)
        return lamina

    lente = Lamina(False)
    lente.poner(silueta, PAPEL)
    lente.poner(linea * silueta * (1 - vidrio), TINTA)
    lente.pegar(mirar(fin))
    puntos = [en(T, [q])[0] - fin for q in ((-120, 330), (190, 90))] + [np.zeros(2)]
    mueve = {"gesto": "recorrer", "desde": puntos[0], "medio": puntos[1], "pasos": tramo, "dura": 1300}
    yield Pieza("lente", halo(lente), mueve)
    recorrido = [a + (b - a) * i / tramo for a, b in zip(puntos, puntos[1:]) for i in range(tramo)]
    yield Pieza("vidrio", (mirar(fin + p) for p in recorrido), mueve)


# El mueble traía palabras en inglés: los rótulos quedan en blanco y la placa, en negro.
ROTULOS = [(442, 316, 582, 348), (444, 498, 582, 528), (444, 682, 582, 712), (446, 860, 582, 888), (448, 1022, 580, 1048), (450, 1194, 586, 1224)]
ROTULOS += [(830, 356, 956, 386), (832, 534, 954, 564), (834, 702, 956, 730), (836, 872, 958, 894), (836, 1024, 958, 1048), (836, 1190, 958, 1220)]
PLACA = [(612, 192), (801, 216), (801, 252), (612, 228)]
CAJON = np.array([(728, 811), (1059, 818), (1059, 946), (728, 940)], float)
ROTULO_COBALTO = [(837, 872), (958, 875), (958, 894), (837, 891)]


def archivador():
    """El archivador de 1887 guarda carpetas de computador."""
    tinta = tinta_de("schlicht-field-archivador.jpg", 1, 61)
    silueta, M = silueta_de(tinta), matriz(1.45, 0, (1010, 1200), (560, 745))
    for x0, y0, x1, y1 in ROTULOS:
        d = 4 if x0 > 700 else 2
        cv2.fillPoly(tinta, [np.int32([(x0, y0 - d), (x1, y0 + d), (x1, y1 + d - 3), (x0, y1 - d - 3)])], 0)
    cv2.fillPoly(tinta, [np.int32(PLACA)], 1.0)
    tinta, silueta = llevar(tinta, silueta, M)
    mueble, esquina, sale = Lamina(False), CAJON[0], 300
    mueble.estampar(silueta, tinta)

    # Los rieles siguen la fuga del mueble: suben menos mientras más arriba está el cajón.
    fuga = lambda y: -0.46 + 0.53 * ((y + 40) / 2.17 - 85) / 602  # noqa: E731
    riel = lambda f: en(M, [(esquina[0] + sale * f, esquina[1] + sale * f * fuga(esquina[1]))])[0]  # noqa: E731
    abierto = lambda q: en(M, [(esquina[0] + sale + (x - esquina[0]) * 1.1, y + sale * fuga(y)) for x, y in q])  # noqa: E731
    cerrado, frente = en(M, CAJON), abierto(CAJON)
    mueble.poner(forma(cerrado), TINTA)
    for i, f in enumerate(np.linspace(0.93, 0.12, 7)):
        (x, y), alto = riel(f), 1.45 * (62 + 10 * (i % 3))
        mueble.grabar(np.full_like(XX, 0.97), forma([(x, y - alto), (x + 362, y - alto + 9), (x + 362, y + 101), (x, y + 87)]), 14, 0, 9)
    costado, cara = forma([cerrado[0], frente[0], frente[3], cerrado[3]]), forma(frente)
    mueble.grabar(np.full_like(XX, 0.42), costado, 11, 0, 10)
    H = cv2.getPerspectiveTransform(np.float32(cerrado), np.float32(frente))
    mueble.estampar(cara, np.clip(cv2.warpPerspective(tinta * forma(cerrado), H, (LADO, LADO), flags=cv2.INTER_CUBIC), 0, 1), 10)
    mueble.poner(forma(abierto(ROTULO_COBALTO)), COBALTO_PLACA)
    delante = Lamina(False)
    delante.pegar(mueble, np.maximum(cara, costado))
    yield Pieza("mueble", halo(mueble, 14))
    for i, (f, cae, giro) in enumerate(((0.86, 520, 3), (0.52, 330, -2), (0.2, 170, 2))):
        donde = riel(f) + (215, -60)
        mueve = {"gesto": "llegar", "desde": (0, -cae), "giro": 3 * giro, "eje": donde, "pasos": 4, "dura": 520, "tras": 170 * (2 - i)}
        yield Pieza(f"carpeta-{i + 1}", carpeta(plano(donde, giro), 470, -300, 200, (0.7,)), mueve)
    yield Pieza("cajon", delante)


def embudo():
    """Un embudo de hojalata deja pasar un aviso de cada tres."""
    gris, escala, boca = leer("hibbard-embudo.jpg"), 2.25, np.array([1200, 830.0])
    M = matriz(escala, 0, boca, (235, 80))
    luz = cv2.warpAffine(cv2.GaussianBlur(gris, (0, 0), 1.6) / 255, M, (LADO, LADO), flags=cv2.INTER_CUBIC, borderValue=1)
    silueta = silueta_de((gris < 215).astype(np.float32), 0.3, 21)
    yy, xx = np.mgrid[: gris.shape[0], : gris.shape[1]]
    silueta[(yy > 88) & (xx > 415 - (yy - 85) * 0.375)] = 0  # el asa
    silueta = np.clip((borrosa(cv2.warpAffine(silueta, M, (LADO, LADO)), 2) - 0.5) * 3 + 0.5, 0, 1)
    lamina = Lamina(False)
    lamina.grabar(np.clip((luz - 0.12) / 0.8, 0, 1), silueta, 13, 50, 14)
    borde = lambda r: elipse(boca + (0, 4), (r[0] * escala, r[1] * escala), 0, 180, n=60)  # noqa: E731
    trazo(lamina, borde((176, 33)), 20)
    trazo(lamina, borde((174, 32)), 7, PAPEL)
    halo(lamina)
    frente, u = Lamina(False), np.clip((XX - boca[0]) / (176 * escala), -1, 1)
    frente.pegar(lamina, np.clip((YY - boca[1] + 8 - 33 * escala * np.sqrt(1 - u * u)) / 3, 0, 1))
    yield Pieza("embudo", lamina)
    for i, (x, y, giro) in enumerate(((1430, 300, 9), (930, 480, -13), (1310, 690, 24))):
        mueve = {"gesto": "llegar", "desde": (0, -230), "giro": -giro, "eje": (x, y), "pasos": 4, "dura": 480, "tras": 150 * (2 - i)}
        yield Pieza(f"aviso-{i + 1}", tarjeta(plano((x, y), giro, 0.95)), mueve)
    yield Pieza("frente", frente)
    sale = {"gesto": "brotar", "escala": 0.25, "eje": (1200, 1910), "pasos": 4, "dura": 320, "tras": 820}
    yield Pieza("elegido", tarjeta(plano((1200, 2215), 3), COBALTO_PLACA, marcada=True), sale)


def campana():
    tinta = tinta_de("risley-840-campana.jpg")
    a, s = llevar(tinta, silueta_de(tinta), matriz(1.55, 0, (1200, 1240), (670, 642)))
    timbre = Lamina(False)
    timbre.estampar(s, a)
    timbre.poner(np.clip((436 - YY) / 6, 0, 1) * s * (1 - a), COBALTO_PLACA)
    yield Pieza("timbre", halo(timbre), {"gesto": "sonar", "giro": 9, "eje": (1200, 2200), "pasos": 2, "dura": 900})
    ondas = Lamina(False)
    for lado in (0, 180):
        for radio in (1010, 1130):
            q = elipse((1200, 1230), (radio, radio), lado - 16, lado + 16, n=30)
            trazo(ondas, q, 40, PAPEL)
            trazo(ondas, q, 24, COBALTO_PLACA)
    yield Pieza("ondas", ondas, {"gesto": "resonar", "dura": 900})
    ultimo, tira = cuenta(Lamina(False), (1790, 760), 330, tras=300)
    yield Pieza("globo", ultimo)
    yield tira


def tijeras():
    """Unas tijeras de 1891 cortan el cable de internet."""
    fuente, eje, pernio = "hibbard-101-tijeras", np.array([1130, 1010.0]), np.array([474.65, 263.25])
    tinta = tinta_de(f"{fuente}.jpg")
    tinta *= 1 - mascara(tinta.shape, contorno(fuente, "rotulo"))
    silueta = np.maximum((tinta > 0.3).astype(np.float32), mascara(tinta.shape, contorno(fuente, "hoja")))
    silueta = silueta_de(silueta)
    # Se ve a través de las argollas.
    claro = tinta < 0.3
    hueco = cv2.morphologyEx((claro & (silueta > 0)).astype(np.uint8), cv2.MORPH_OPEN, np.ones((25, 25)))
    hueco[:, :695] = 0
    silueta[claro & (cv2.dilate(hueco, np.ones((21, 21))) > 0)] = 0
    alto, ancho = tinta.shape
    abajo = (np.arange(alto)[:, None] >= 265) & np.ones((1, ancho), bool)
    argollas = np.arange(ancho)[None] > 607

    def cable(lado, corte):
        """Media línea; sin corte, la izquierda llega hasta el conector."""
        lamina, x, y = Lamina(False), eje[0] + 30 + lado * corte, 700 + 0.34 * corte
        if lado < 0:
            q = curva(np.array([x, y]), np.array([x - 260, 690]), np.array([x - 420, 900]), np.array([-120, 760.0]))
        else:
            q = curva(np.array([x, y]), np.array([x + 240, 690]), np.array([1560, 900]), np.array([1850, 850.0]))
        if corte:
            for h, color in ((-32, PAPEL), (0, COBALTO_PLACA), (32, PAPEL)):
                trazo(lamina, [q[0] + (0, h), q[0] + (-lado * 78, h * 1.9)], 24, color)
        trazo(lamina, q, 132)
        trazo(lamina, q - (0, 26), 14, PAPEL)
        if corte:
            lamina.poner(forma([q[0] + (lado * a, b) for a, b in ((8, -66), (-26, -66), (-26, 66), (8, 66))]), TINTA)
        return lamina

    def cables(corte):
        lamina = Lamina(False)
        if corte:
            for lado in (-1, 1):
                lamina.pegar(halo(cable(lado, corte), 11))
        else:
            lamina.pegar(cable(-1, 0))
            lamina.pegar(cable(1, 0))
            halo(lamina, 11)
        return lamina

    yield Pieza("cable", cables(205), {"gesto": "aparecer", "tras": 600})
    entero = cables(0)
    yield Pieza("corte", [entero, entero, entero, cables(100)], {"dura": 600})
    conector, L = Lamina(False), plano((2030, 842), 4)
    placa(conector, L, -210, -108, -80, 108, 30, TINTA)
    placa(conector, L, -110, -150, 230, 150, 26, PAPEL, 16)
    for y in range(-105, 106, 42):
        renglon(conector, L, 110, 214, y, 15)
    placa(conector, L, -70, -62, 60, 62, 16, COBALTO_PLACA, 12)
    yield Pieza("conector", halo(conector, 11))
    for nombre, giro, parte in (("hoja-1", 9, abajo), ("hoja-2", -9, ~abajo)):
        hoja = silueta * np.where(argollas, parte, True)
        lamina = halo(estampa(tinta, hoja.astype(np.float32), matriz(1.32, 84 + giro, eje, pernio), (0.25, 0.55), 11))
        yield Pieza(nombre, lamina, {"gesto": "llegar", "giro": 2 * giro, "eje": eje, "pasos": 3, "dura": 450})
    yield Pieza("sin-red", sin_red((1965, 1600), 320), {"gesto": "brotar", "escala": 0.5, "pasos": 3, "dura": 240, "tras": 700})


# Lo que abarca cada lámina, en el lienzo de 2400 × 2400.
lectora.caja = (50, 0, 2300, 2400)
reloj.caja = (400, 0, 2050, 2400)
lupa.caja = (150, 50, 2350, 2350)
archivador.caja = (200, 50, 2300, 2350)
embudo.caja = (400, 0, 2000, 2400)
campana.caja = (0, 250, 2400, 2300)
tijeras.caja = (0, 300, 2400, 2050)
