"""Tres manos de grabados antiguos, recortadas de su lámina. Las usa `manos.py`.

Las líneas son las del grabador: aquí solo se saca el papel y el fondo. Los contornos van en píxeles
del recorte guardado en `fuentes/`, siguiendo el borde de la mano.
"""

from pathlib import Path

import cv2
import numpy as np

from buril import achurar
from busto import LADO
from dedos import borrosa, cerrada, llenar

AQUI = Path(__file__).resolve().parent
YY, XX = np.mgrid[0:LADO, 0:LADO].astype(np.float32)

# fmt: off
CUELGA = {
    "obra": "rijksmuseum-677-cuelga",
    # Bajo el pulgar hay una moneda: se cubre con las líneas del mismo dedo, tomadas de más arriba.
    "parche": ([(176, 800), (185, 770), (203, 742), (250, 726), (304, 722), (312, 765), (331, 788), (300, 812), (250, 842), (200, 842)], (4, -100)),
    "mano": [(500, 112), (450, 160), (400, 192), (350, 220), (300, 256), (250, 302), (210, 350), (190, 395), (165, 450), (140, 486), (110, 513), (92, 545), (90, 580), (78, 620), (75, 660), (62, 700), (60, 730), (68, 765), (85, 810), (103, 848), (130, 885), (160, 920), (185, 948), (205, 960), (225, 950), (236, 920), (232, 885), (218, 860), (195, 832), (176, 800), (182, 770), (212, 762), (222, 800), (250, 835), (275, 862), (300, 882), (325, 888), (355, 880), (400, 857), (440, 857), (490, 857), (530, 850), (546, 830), (540, 805), (524, 795), (526, 775), (515, 755), (490, 742), (455, 742), (424, 748), (433, 715), (438, 680), (445, 650), (470, 628), (520, 600), (560, 570), (600, 520), (625, 480), (640, 430), (647, 380), (652, 345), (680, 316), (710, 298), (735, 270)],
    "huecos": [[(163, 705), (190, 674), (199, 700), (206, 742), (210, 764), (180, 772), (170, 750)]],
    "piezas": {"pulgar": [(355, 520), (350, 560), (330, 610), (322, 650), (308, 690), (304, 725), (312, 765), (330, 785), (352, 789), (385, 778), (415, 750), (432, 715), (438, 680), (446, 645), (470, 560)]},
}

AGARRA = {
    "obra": "modern-magic-fig-1",
    "mano": [(192, 55), (210, 60), (223, 75), (230, 92), (236, 104), (280, 102), (420, 98), (488, 97), (484, 82), (485, 65), (492, 52), (507, 45), (525, 47), (540, 57), (560, 72), (590, 90), (615, 110), (637, 132), (655, 152), (670, 175), (677, 195), (681, 220), (681, 241), (690, 250), (705, 265), (717, 290), (724, 320), (725, 345), (717, 370), (702, 392), (712, 410), (721, 435), (721, 460), (710, 490), (690, 525), (670, 560), (668, 610), (667, 650), (667, 680), (660, 700), (640, 712), (615, 730), (585, 760), (550, 790), (520, 820), (480, 852), (455, 870), (420, 895), (390, 905), (370, 910), (335, 925), (312, 945), (295, 980), (270, 1003), (220, 1004), (190, 1002), (152, 992), (122, 972), (93, 942), (68, 903), (58, 873), (50, 840), (58, 825), (72, 810), (85, 795), (91, 777), (96, 760), (92, 735), (89, 705), (86, 665), (82, 625), (84, 585), (86, 540), (83, 510), (81, 475), (84, 445), (86, 410), (91, 360), (95, 320), (100, 290), (105, 240), (112, 215), (127, 190), (140, 160), (152, 117), (165, 75), (172, 62)],
    "huecos": [],
    "piezas": {
        "dedos": [(525, 47), (507, 45), (492, 52), (485, 65), (484, 82), (487, 100), (497, 120), (512, 140), (530, 157), (544, 168), (520, 170), (490, 170), (460, 170), (445, 176), (435, 187), (431, 202), (434, 220), (442, 237), (460, 250), (477, 258), (477, 267), (465, 272), (455, 285), (450, 302), (452, 320), (462, 337), (480, 352), (500, 362), (520, 369), (545, 371), (570, 374), (586, 372), (592, 400), (597, 425), (604, 447), (630, 455), (650, 470), (660, 490), (665, 525), (668, 560), (690, 525), (710, 490), (721, 460), (721, 435), (712, 410), (702, 392), (717, 370), (725, 345), (724, 320), (717, 290), (705, 265), (690, 250), (681, 241), (681, 220), (677, 195), (670, 175), (655, 152), (637, 132), (615, 110), (590, 90), (560, 72), (540, 57)],
        "pulgar": [(192, 55), (210, 60), (223, 75), (230, 92), (236, 112), (239, 135), (237, 160), (234, 180), (229, 197), (220, 217), (208, 237), (196, 256), (160, 270), (120, 260), (127, 190), (140, 160), (152, 117), (165, 75), (172, 62)],
        "sombra": [(416, 226), (435, 222), (465, 256), (478, 266), (450, 300), (456, 340), (505, 368), (505, 378), (425, 368), (400, 340), (404, 322), (445, 325), (445, 290), (470, 265), (425, 260)],
    },
}

ESCRIBE = {
    "obra": "rijksmuseum-678-escribe",
    "manchas": [(846, 919, 24)],
    "mano": [(480, 738), (560, 735), (640, 722), (700, 700), (780, 655), (850, 620), (900, 590), (950, 555), (1000, 530), (1080, 495), (1150, 475), (1220, 460), (1300, 415), (1330, 395), (1400, 392), (1460, 385), (1510, 380), (1550, 395), (1600, 440), (1650, 480), (1680, 530), (1720, 560), (1800, 620), (1870, 680), (1920, 715), (1980, 750), (2040, 800), (2080, 860), (2102, 920), (2125, 980), (2141, 1050), (2144, 1110), (2136, 1170), (2120, 1250), (2130, 1290), (2137, 1320), (2120, 1342), (2090, 1345), (2050, 1332), (1995, 1395), (1982, 1424), (1940, 1427), (1880, 1412), (1835, 1385), (1800, 1345), (1750, 1325), (1650, 1300), (1550, 1270), (1450, 1235), (1385, 1204), (1300, 1260), (1200, 1310), (1100, 1350), (1030, 1392), (940, 1430), (800, 1435), (700, 1418), (600, 1375), (530, 1348), (480, 1340)],
    "huecos": [],
    "piezas": {
        "canon": [(735, 102), (770, 104), (900, 165), (1100, 290), (1300, 420), (1400, 520), (1500, 625), (1650, 800), (1800, 985), (1950, 1180), (2050, 1330), (2150, 1480), (2217, 1607), (2150, 1552), (2080, 1507), (2050, 1482), (1995, 1395), (1900, 1265), (1800, 1130), (1700, 1010), (1600, 880), (1500, 745), (1400, 640), (1300, 530), (1225, 457), (1100, 350), (900, 210), (760, 130)],
        "barbas": [(1297, 418), (1275, 370), (1240, 310), (1190, 240), (1145, 186), (1090, 175), (1040, 138), (980, 98), (900, 65), (820, 30), (760, 32), (690, 45), (640, 70), (590, 95), (585, 130), (640, 152), (700, 197), (735, 225), (790, 255), (835, 295), (870, 325), (930, 368), (1000, 388), (1060, 408), (1130, 435), (1190, 455), (1228, 459)],
        "sombra": [(480, 1345), (440, 1440), (470, 1478), (1100, 1470), (1500, 1530), (1850, 1600), (2130, 1625), (2215, 1608), (2090, 1512), (1995, 1400), (1700, 1290), (1385, 1204), (1000, 1380)],
    },
}
# fmt: on


def matriz(escala, grados, en, ancla, espejo=False):
    """Lleva el punto `ancla` del recorte al punto `en` del lienzo."""
    c, s = np.cos(np.deg2rad(grados)) * escala, np.sin(np.deg2rad(grados)) * escala
    L = np.array([[c, -s], [s, c]]) @ np.diag([-1 if espejo else 1, 1])
    return np.hstack([L, (np.array(en, float) - L @ np.array(ancla, float))[:, None]])


def leer_tinta(cual, M, corte):
    gris = cv2.imread(str(AQUI / f"fuentes/{cual['obra']}.jpg"), cv2.IMREAD_GRAYSCALE).astype(np.float32)
    # El papel está amarillo y manchado: se divide por su propio tono y queda solo la tinta.
    chico = cv2.resize(gris, None, fx=0.1, fy=0.1, interpolation=cv2.INTER_AREA)
    papel = cv2.resize(cv2.GaussianBlur(cv2.dilate(chico, np.ones((13, 13))), (0, 0), 4), gris.shape[::-1])
    oscuro = np.clip(1 - gris / papel, 0, 1)
    if "parche" in cual:
        donde, (dx, dy) = cual["parche"]
        m = borrosa(llenar(donde), 4)[: gris.shape[0], : gris.shape[1]]
        oscuro = oscuro * (1 - m) + np.roll(oscuro, (-dy, -dx), (0, 1)) * m
    for x, y, radio in cual.get("manchas", []):
        cv2.circle(oscuro, (x, y), radio, 0, -1)
    escala = np.sqrt(abs(np.linalg.det(M[:, :2])))
    tinta = cv2.warpAffine(borrosa(oscuro, 0.9), M, (LADO, LADO), flags=cv2.INTER_CUBIC)
    t = np.clip((borrosa(tinta, 0.8 * escala) - corte[0]) / (corte[1] - corte[0]), 0, 1)
    return t * t * (3 - 2 * t)


def recortar(cual, M, corte=(0.2, 0.44)):
    """Devuelve la tinta del grabado, la silueta de la mano y la máscara de cada pieza."""
    lleva = lambda q: np.asarray(q, float) @ M[:, :2].T + M[:, 2]  # noqa: E731
    silueta = llenar(cerrada(lleva(cual["mano"])))
    for h in cual["huecos"]:
        silueta = silueta * (1 - llenar(cerrada(lleva(h))))
    return leer_tinta(cual, M, corte), silueta, {n: llenar(cerrada(lleva(q))) for n, q in cual["piezas"].items()}


def brazo(a, b, rumbo, sombra, sep=11):
    """Alarga la muñeca que va de `a` a `b` hacia `rumbo`, hasta salir del lienzo.

    Devuelve la silueta y la tinta: líneas que rodean el brazo y se cierran hacia el lado `sombra`
    (-1 es el de `a`, 1 el de `b`), con el centro en papel limpio como en los grabados.
    """
    a, b = np.array(a, float), np.array(b, float)
    d = np.array([np.cos(np.deg2rad(rumbo)), np.sin(np.deg2rad(rumbo))])
    p = np.array([-d[1], d[0]])
    p = p * np.sign(p @ (b - a))
    c, radio = (a + b) / 2, abs((b - a) @ p) / 2
    ancho = lambda s: radio * (1 + 0.16 * np.sin(np.clip(s / 1100, 0, 1) * np.pi / 2))  # noqa: E731
    pasos = np.linspace(-60, 3000, 60)
    silueta = llenar(np.vstack([[c + d * s - p * ancho(s) for s in pasos], [c + d * s + p * ancho(s) for s in pasos[::-1]]]))
    largo = (XX - c[0]) * d[0] + (YY - c[1]) * d[1]
    u = np.clip(((XX - c[0]) * p[0] + (YY - c[1]) * p[1]) / ancho(largo), -1, 1).astype(np.float32)
    lado = u * sombra
    tono = np.clip((lado - 0.12) / 0.75, 0, 1) ** 1.2 * 0.8 + np.clip((-lado - 0.82) / 0.18, 0, 1) * 0.35
    # La línea cruza el brazo y se comba con él.
    angulo = np.arctan2(p[1] + d[1] * 0.75 * u, p[0] + d[0] * 0.75 * u).astype(np.float32)
    dentro, rng = silueta > 0.5, np.random.default_rng(1610)
    tinta = achurar(tono.astype(np.float32), dentro, angulo, sep, rng, 0.85)
    hondo = np.clip((lado - 0.45) / 0.55, 0, 1).astype(np.float32) * 0.5
    return silueta, np.maximum(tinta, achurar(hondo, dentro, angulo + np.deg2rad(55), sep, rng, 0.7))
