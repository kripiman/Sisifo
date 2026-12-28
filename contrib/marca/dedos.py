"""La mano que señala los portales en la landing, dedo por dedo. La usa `manos.py`.

La mano es una lista de piezas, de atrás hacia adelante, trazadas sobre el dibujo original. Una
pieza lleva su contorno, el ángulo de su eje, el punto donde nace (ahí se funde con lo que tiene
debajo) y los trazos de uñas y pliegues. Las medidas son píxeles del dibujo desde `esquina`.
"""

from pathlib import Path

import cv2
import numpy as np

from buril import achurar
from busto import LADO
from escena import curva

AQUI = Path(__file__).resolve().parent
SEP = 11  # separación de las líneas
YY, XX = np.mgrid[0:LADO, 0:LADO].astype(np.float32)

# fmt: off
SENALA = {
    "obra": "ribot", "esquina": (150, 380), "lapiz": [(520, 40), (1850, 40), (1850, 1100), (760, 1100), (520, 560)],
    "huecos": [[(920, 520), (1010, 450), (1140, 445), (1130, 478), (1040, 474), (960, 560)], [(1300, 440), (1470, 436), (1462, 478), (1316, 484)]],
    "piezas": [
        ("anular", -52, None, [(928, 610), (960, 555), (990, 490), (1040, 452), (1110, 450), (1152, 488), (1150, 540), (1112, 590), (1062, 640), (1012, 690), (966, 696), (940, 668)],
         [([(985, 520), (1040, 520), (1104, 506)], 8), ([(950, 566), (975, 590), (986, 612)], 8), ([(966, 640), (986, 652), (1008, 650)], 6)]),
        ("medio", 88, None, [(1298, 420), (1310, 540), (1304, 610), (1380, 660), (1455, 625), (1468, 540), (1472, 420)],
         [([(1330, 540), (1352, 532), (1382, 540)], 6)]),
        ("medio punta", -38, (1400, 575), [(1305, 592), (1240, 655), (1190, 710), (1163, 765), (1174, 796), (1206, 803), (1262, 768), (1332, 728), (1402, 690), (1450, 640), (1468, 570), (1400, 540)],
         [([(1306, 604), (1350, 614), (1398, 602)], 10), ([(1186, 740), (1212, 752), (1226, 778)], 7), ([(1262, 668), (1284, 690), (1290, 712)], 6)]),
        ("cuerpo", 7, None, [(440, 40), (520, 70), (600, 100), (700, 112), (850, 102), (950, 108), (1080, 122), (1180, 162), (1300, 165), (1390, 158), (1430, 185), (1460, 245), (1510, 270), (1530, 330), (1510, 420), (1440, 455), (1350, 450), (1260, 455), (1180, 458), (1090, 455), (1000, 468), (930, 510), (870, 640), (800, 760), (740, 730), (680, 660), (600, 590), (510, 545), (420, 490), (330, 455), (-900, 500), (-900, -60)],
         [([(1100, 262), (1200, 240), (1310, 238), (1400, 246), (1452, 262)], 11), ([(980, 208), (1080, 194), (1190, 206), (1290, 184), (1392, 174)], 9), ([(620, 170), (720, 176), (820, 164), (930, 152)], 8), ([(1118, 268), (1134, 292), (1160, 306)], 7), ([(1004, 206), (1024, 226), (1034, 252)], 7), ([(392, 380), (420, 440), (470, 500)], 8)]),
        ("indice", 50, (1430, 330), [(1400, 250), (1510, 262), (1570, 335), (1640, 405), (1700, 480), (1735, 560), (1762, 610), (1797, 650), (1772, 692), (1728, 676), (1670, 620), (1620, 560), (1540, 500), (1460, 456), (1380, 430), (1370, 320)],
         [([(1470, 290), (1494, 306), (1518, 306)], 8), ([(1622, 508), (1650, 520), (1666, 546)], 8), ([(1610, 432), (1640, 452), (1652, 474)], 7), ([(1716, 596), (1744, 612), (1768, 640)], 8)]),
        ("pulgar", 68, (790, 590), [(620, 560), (700, 640), (756, 738), (800, 770), (850, 840), (880, 920), (905, 1000), (940, 1062), (985, 1076), (1016, 1040), (1030, 960), (1028, 880), (1002, 820), (985, 740), (956, 660), (926, 600), (890, 500), (760, 470)],
         [([(926, 1040), (918, 1005), (930, 968), (960, 958), (988, 982), (998, 1028), (984, 1058), (954, 1064), (926, 1040)], 8), ([(880, 880), (912, 864), (950, 860)], 8), ([(862, 800), (900, 806), (932, 826)], 8), ([(888, 912), (920, 902), (948, 904)], 6), ([(800, 700), (828, 712), (852, 738)], 8), ([(766, 730), (780, 752), (806, 768)], 9)]),
    ],
}

# fmt: on


def cerrada(puntos, pasos=14):
    """Curva cerrada que pasa por todos los puntos. Un tramo largo no deforma al corto de al lado."""
    b = np.array(puntos, float)
    a, c = np.roll(b, 1, 0), np.roll(b, -1, 0)
    antes, largo = np.linalg.norm(b - a, axis=1, keepdims=True), np.linalg.norm(c - b, axis=1, keepdims=True)
    va = ((b - a) / antes * largo + (c - b) / largo * antes) / (antes + largo)
    sale, llega = va * largo, np.roll(va, -1, 0) * largo
    u = np.linspace(0, 1, pasos, endpoint=False)[None, :, None]
    b, c, sale, llega = (v[:, None] for v in (b, c, sale, llega))
    q = (2 * u**3 - 3 * u**2 + 1) * b + (u**3 - 2 * u**2 + u) * sale + (3 * u**2 - 2 * u**3) * c + (u**3 - u**2) * llega
    return q.reshape(-1, 2)


def llenar(puntos):
    m = np.zeros((LADO, LADO), np.uint8)
    cv2.fillPoly(m, [np.round(np.asarray(puntos, float) * 16).astype(np.int32)], 255, cv2.LINE_AA, 4)
    return m.astype(np.float32) / 255


def borrosa(m, sigma):
    return cv2.GaussianBlur(m, (0, 0), sigma)


def rayar(lienzo, q, anchos):
    for a, b, g in zip(q[:-1], q[1:], anchos[:-1]):
        if g > 0.8:
            cv2.line(lienzo, tuple(int(v * 16) for v in a), tuple(int(v * 16) for v in b), 255, max(1, round(g)), cv2.LINE_AA, 4)


def leer_lapiz(obra, M, esquina):
    gris = cv2.imread(str(AQUI / f"fuentes/{obra}-manos-cleveland.jpg"), cv2.IMREAD_GRAYSCALE).astype(np.float32)
    # El papel tiene manchas y sombra: se divide por su propio tono y queda solo el lápiz.
    chico = cv2.resize(gris, None, fx=0.1, fy=0.1, interpolation=cv2.INTER_AREA)
    papel = cv2.resize(cv2.morphologyEx(chico, cv2.MORPH_CLOSE, np.ones((41, 41))), gris.shape[::-1])
    M = M.copy()
    M[:, 2] -= M[:, :2] @ np.array(esquina, float)
    return cv2.warpAffine(np.clip(gris / papel, 0, 1), M, (LADO, LADO), flags=cv2.INTER_AREA, borderValue=1)


def tallar(cual, escala, grados, en, ancla, sombra=(0.45, 0.45)):
    """Lleva el punto `ancla` del dibujo al punto `en` del lienzo.

    Devuelve la matriz, la luz, el ángulo de las líneas, la silueta, los trazos oscuros, el contorno
    y la máscara de cada pieza. `sombra` es cuánto oscurecen el lápiz y su mínimo.
    """
    c, s = np.cos(np.deg2rad(grados)) * escala, np.sin(np.deg2rad(grados)) * escala
    L = np.array([[c, -s], [s, c]])
    M = np.hstack([L, (np.array(en, float) - L @ np.array(ancla, float))[:, None]])
    lleva = lambda p: np.asarray(p, float) @ L.T + M[:, 2]  # noqa: E731
    luz, c2, s2, silueta, oscuro, orilla = (np.zeros((LADO, LADO), np.float32) for _ in range(6))
    hueco = np.zeros_like(luz)
    for h in cual["huecos"]:
        hueco = np.maximum(hueco, llenar(cerrada(lleva(h))))
    hueco = borrosa(hueco, 9 * escala)

    mascaras = {}
    for nombre, eje, nace, contorno, trazos in cual["piezas"]:
        q = cerrada(lleva(contorno))
        entera = llenar(q)
        m = entera
        a = np.deg2rad(eje + grados)
        a = np.array([np.cos(a), np.sin(a)])
        lejos = cv2.distanceTransform((entera > 0.5).astype(np.uint8), cv2.DIST_L2, 5)
        radio = min(lejos.max(), 320 * escala)
        t = np.minimum(lejos / radio, 1)
        alto = borrosa(np.sqrt(1 - (1 - t) ** 2), 7 * escala) * radio
        dy, dx = np.gradient(alto)
        claro = np.clip((0.55 * dx + 0.6 * dy + 0.75) / np.sqrt(dx**2 + dy**2 + 1), 0, 1)
        # Cada línea rodea la pieza: cruza su eje y se comba con el volumen.
        largo = dx * a[0] + dy * a[1]
        gx, gy = a[0] + 0.6 * (dx - largo * a[0]), a[1] + 0.6 * (dy - largo * a[1])
        ang = 2 * np.arctan2(gx, -gy)
        # Donde nace, la pieza se funde con lo que tiene debajo.
        funde = np.ones_like(m)
        if nace:
            o, trecho = lleva([nace[:2]])[0], nace[2] if len(nace) > 2 else 110
            lado = np.sign(a @ (q.mean(0) - o))
            funde = np.clip(((XX - o[0]) * a[0] + (YY - o[1]) * a[1]) * lado / (trecho * escala) + 0.1, 0, 1)
            funde = funde * funde * (3 - 2 * funde)
        w = m * funde
        # La pieza de adelante deja una sombra corta en la de atrás.
        corrida = cv2.warpAffine(w, np.array([[1, 0, 9 * escala], [0, 1, 12 * escala]]), (LADO, LADO))
        luz *= 1 - 0.8 * np.clip(borrosa(corrida, 13 * escala) * 1.5, 0, 1)
        luz = luz * (1 - w) + (0.1 + 0.95 * claro) * w
        c2, s2 = c2 * (1 - w) + np.cos(ang) * w, s2 * (1 - w) + np.sin(ang) * w
        tapa = np.clip(m * funde * 1.6, 0, 1)
        oscuro, orilla = oscuro * (1 - tapa), orilla * (1 - tapa)
        silueta = np.maximum(silueta, m)
        borde = np.zeros((LADO, LADO), np.uint8)
        cierra = np.vstack([q, q[:1]])
        ix = np.clip(np.round(cierra).astype(int), 0, LADO - 1)
        rayar(borde, cierra, 7.5 * np.clip(funde[ix[:, 1], ix[:, 0]] * 2.4 - 0.5, 0, 1))
        orilla = np.maximum(orilla, borde.astype(np.float32) / 255)
        rayas = np.zeros((LADO, LADO), np.uint8)
        for puntos, ancho in trazos:
            linea = curva([(*p, 1) for p in lleva(puntos)], 90)[:, :2]
            punta = 0.35 + 0.65 * np.sin(np.pi * np.linspace(0, 1, 90)) if puntos[0] != puntos[-1] else np.full(90, 0.8)
            rayar(rayas, linea, ancho * escala * punta)
            if puntos[0] == puntos[-1]:
                una = llenar(linea)
                luz = luz * (1 - una) + (0.35 + 0.65 * luz) * una
        oscuro = np.maximum(oscuro, rayas.astype(np.float32) / 255)
        mascaras[nombre] = w
        # Los huecos entre los dedos van sobre el cuerpo y bajo lo que sigue.
        if nombre in ("cuerpo", "dorso"):
            luz *= 1 - 0.92 * hueco
    vale = borrosa(llenar(lleva(cual["lapiz"])), 25 * escala)
    lapiz = np.clip((borrosa(leer_lapiz(cual["obra"], M, cual["esquina"]), 3 * escala) - sombra[1]) / (0.95 - sombra[1]), 0, 1)
    luz = luz * (1 - sombra[0] * (1 - lapiz) * vale)
    angulo = np.arctan2(borrosa(s2, 9 * escala), borrosa(c2, 9 * escala)) / 2
    return M, np.clip(luz, 0, 1), angulo, silueta, oscuro, orilla, mascaras


def grabar(luz, angulo, silueta, oscura):
    """Sobre negro la línea es la luz; sobre papel, la sombra, con un segundo rayado en lo más hondo."""
    rng = np.random.default_rng(1655)
    dentro = silueta > 0.5
    if oscura:
        return achurar(0.05 + 0.87 * luz**1.2, dentro, angulo, SEP, rng, 0.95)
    s = 1 - luz
    trazo = achurar(np.clip(s * 1.2 - 0.1, 0, 1), dentro, angulo, SEP, rng, 0.86)
    return np.maximum(trazo, achurar(np.clip((s - 0.58) * 1.7, 0, 1), dentro, angulo + np.deg2rad(50), SEP, rng, 0.6))
