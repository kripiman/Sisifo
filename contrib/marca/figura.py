# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.2.*", "numba==0.62.*", "opencv-python-headless==4.12.0.88"]
# ///
"""Convierte la pintura de `fuentes/` en un grabado por capas, listo para animar."""

import json
from pathlib import Path

import cv2
import numpy as np

from buril import achurar, campo

AQUI = Path(__file__).parent
SALIDA = AQUI / "capas"
ESCALA = 2  # La pintura mide 1920x1596; se achura al doble.

# Contornos a mano, en píxeles de la pintura.
CONTORNO = [
    (1200, 306), (1204, 298), (1218, 292), (1232, 272), (1262, 244), (1310, 228), (1365, 226), (1412, 242),
    (1446, 272), (1462, 312), (1466, 360), (1448, 402), (1420, 432), (1400, 445), (1330, 482), (1290, 505), (1250, 540), (1205, 592), (1212, 625),
    (1240, 665), (1268, 715), (1290, 770), (1302, 820), (1340, 850), (1390, 890), (1440, 940),
    (1500, 1010), (1550, 1062), (1600, 1102), (1640, 1108), (1690, 1085), (1735, 1045),
    (1760, 1038), (1770, 1052), (1745, 1085), (1716, 1106), (1742, 1119), (1800, 1115), (1832, 1119),
    (1838, 1131), (1815, 1141), (1786, 1147), (1784, 1155), (1806, 1152), (1832, 1157), (1835, 1170),
    (1802, 1182), (1776, 1186), (1774, 1194), (1794, 1199), (1790, 1213), (1758, 1222), (1744, 1237),
    (1700, 1240), (1645, 1222), (1590, 1200), (1500, 1152), (1400, 1100), (1336, 1066), (1340, 1090),
    (1362, 1150), (1392, 1220), (1412, 1290), (1442, 1370), (1480, 1440), (1512, 1475),
    (1560, 1493), (1610, 1514), (1662, 1512), (1698, 1520), (1702, 1534), (1684, 1547), (1672, 1562), (1654, 1575),
    (1600, 1586), (1500, 1572), (1400, 1560), (1376, 1540), (1378, 1500), (1390, 1462),
    (1350, 1410), (1300, 1352), (1258, 1300), (1212, 1240), (1195, 1180), (1186, 1100),
    (1186, 1035), (1128, 1040), (1132, 1100), (1146, 1160), (1158, 1230), (1150, 1290),
    (1120, 1322), (1060, 1336), (1000, 1322), (950, 1302), (830, 1300), (720, 1320),
    (640, 1328), (602, 1348), (612, 1400), (640, 1450), (696, 1468), (714, 1492), (717, 1512), (704, 1541),
    (650, 1546), (600, 1526), (580, 1490), (575, 1440), (540, 1390), (500, 1350), (486, 1310),
    (500, 1280), (530, 1270), (600, 1275), (700, 1245), (780, 1205), (860, 1187), (915, 1192),
    (900, 1130), (870, 1085), (850, 1056), (800, 1056), (720, 1046), (660, 1000), (620, 950),
    (605, 880), (605, 780), (615, 690), (660, 620), (700, 560), (750, 510), (770, 460),
    (830, 400), (900, 355), (1000, 322), (1100, 320), (1150, 306),
]  # fmt: skip
HUECO = [(1062, 745), (1105, 722), (1150, 790), (1195, 868), (1130, 846), (1060, 824), (985, 806), (1005, 772)]

# La cabeza lleva la trama más fina; el pelo se dibuja en mechones.
CABEZA = [(1150, 300), (1200, 210), (1480, 210), (1490, 440), (1300, 520), (1230, 560), (1168, 500), (1166, 420), (1190, 350)]
CARA = [(1196, 345), (1234, 318), (1262, 296), (1282, 274), (1326, 262), (1362, 264), (1386, 292), (1400, 322),
        (1396, 380), (1392, 450), (1290, 520), (1230, 560), (1168, 500), (1166, 420)]
OREJA = [(1196, 345), (1198, 312), (1212, 292), (1230, 296), (1226, 322), (1206, 350)]
# Separación entre dedos: la pintura la pierde en la sombra.
DEDOS = [[(1690, 1150), (1740, 1148), (1786, 1149)], [(1690, 1186), (1740, 1188), (1776, 1189)],
         [(1690, 1212), (1730, 1218), (1758, 1222)], [(1640, 1118), (1672, 1132), (1716, 1106)]]

# Cada parte con su punto de giro. El orden es de atrás hacia adelante.
PARTES = {
    "pierna-atras": {
        "giro": (1060, 1080),
        "zona": [(470, 1040), (1175, 1040), (1175, 1360), (740, 1560), (470, 1560)],
    },
    "torso": {"giro": (720, 900), "zona": None},
    "brazo": {
        "giro": (1080, 480),
        "zona": [(1105, 470), (1165, 560), (1204, 590), (1300, 760), (1860, 1040), (1860, 1250), (1335, 1100),
                 (1310, 960), (1270, 892), (1195, 868), (1105, 722), (1055, 620), (1010, 590), (1040, 480)],
    },
    "pierna": {
        "giro": (700, 900),
        "zona": [(790, 785), (985, 804), (1195, 868), (1268, 892), (1318, 950), (1334, 1010), (1336, 1066),
                 (1345, 1090), (1720, 1500), (1720, 1596), (1360, 1596), (1170, 1200), (1170, 1036),
                 (850, 1062), (640, 1062), (560, 900), (690, 880)],
    },
}  # fmt: skip

# Dirección de la línea en cada zona: cruza el miembro, como en el buril del siglo XVII.
GUIAS = [
    (1300, 250, 20), (1230, 330, 100), (1300, 350, 12), (1370, 330, 70), (1220, 420, 60), (1260, 470, 75),
    (1320, 440, 20), (1450, 330, 80), (1520, 350, 60), (1180, 470, 80), (1200, 550, 70),
    (1120, 330, 80), (1000, 345, 100), (900, 380, 120), (820, 440, 140), (760, 520, 145), (690, 600, 150),
    (640, 700, 170), (625, 800, 5), (1000, 450, 110), (900, 520, 130), (820, 600, 145), (740, 700, 165),
    (900, 630, 155), (960, 680, 150), (900, 720, 165), (1010, 700, 150), (800, 740, 170), (700, 800, 5),
    (1090, 480, 20), (1080, 580, 160), (1130, 650, 150), (1180, 740, 148), (1240, 800, 140), (1260, 720, 150),
    (1320, 890, 130), (1400, 980, 128), (1480, 1070, 125), (1560, 1130, 120), (1640, 1150, 110),
    (1720, 1080, 60), (1740, 1150, 95), (1800, 1140, 90),
    (640, 900, 30), (680, 980, 50), (760, 880, 80), (850, 900, 97), (950, 910, 100), (1050, 920, 102),
    (1150, 940, 104), (1240, 940, 120), (1300, 940, 150), (1290, 1010, 5), (800, 1020, 95), (1000, 1020, 95),
    (1240, 1080, 3), (1250, 1180, 170), (1300, 1280, 155), (1370, 1380, 145), (1430, 1460, 140),
    (1330, 1180, 165), (1420, 1520, 60), (1520, 1530, 100), (1600, 1540, 105), (1670, 1535, 110),
    (950, 1100, 150), (1050, 1120, 175), (1100, 1230, 20), (1040, 1280, 60), (960, 1230, 130),
    (870, 1240, 95), (750, 1270, 80), (640, 1300, 78), (540, 1310, 60), (560, 1370, 150), (600, 1430, 170),
    (620, 1500, 30), (690, 1510, 95),
]  # fmt: skip


def poligono(puntos, forma, suave=0):
    p = np.array(puntos, np.float32)
    if suave:  # Chaikin: redondea sin mover los puntos lejos del trazo.
        for _ in range(suave):
            q = np.roll(p, -1, 0)
            p = np.stack([0.75 * p + 0.25 * q, 0.25 * p + 0.75 * q], 1).reshape(-1, 2)
    m = np.zeros(forma, np.uint8)
    cv2.fillPoly(m, [np.round(p * 16).astype(np.int32)], 255, cv2.LINE_AA, 4)
    return m


def recortar(img):
    """Afina el contorno a mano con GrabCut, sin dejar que se aleje más de 9 px."""
    forma = img.shape[:2]
    a_mano = poligono(CONTORNO, forma, 2)
    a_mano[poligono(HUECO, forma, 1) > 127] = 0
    k = cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (19, 19))
    m = np.full(forma, cv2.GC_BGD, np.uint8)
    m[cv2.dilate(a_mano, k) > 127] = cv2.GC_PR_BGD
    m[a_mano > 127] = cv2.GC_PR_FGD
    m[cv2.erode(a_mano, k) > 127] = cv2.GC_FGD
    claro = cv2.convertScaleAbs(np.power(img / 255.0, 0.5) * 255)
    cv2.setRNGSeed(1)
    cv2.grabCut(claro, m, None, np.zeros((1, 65)), np.zeros((1, 65)), 4, cv2.GC_INIT_WITH_MASK)
    fina = np.where((m == cv2.GC_FGD) | (m == cv2.GC_PR_FGD), 255, 0).astype(np.uint8)
    # En la sombra el borde no se distingue: ahí manda el contorno a mano.
    gris = cv2.GaussianBlur(cv2.cvtColor(img, cv2.COLOR_BGR2GRAY), (0, 0), 6)
    fina = np.where(gris < 45, a_mano, fina).astype(np.uint8)
    n, marcas, datos, _ = cv2.connectedComponentsWithStats((fina > 127).astype(np.uint8))
    fina = np.where(marcas == 1 + np.argmax(datos[1:, cv2.CC_STAT_AREA]), fina, 0).astype(np.uint8)
    # Espalda y miembros, lisos; cabeza, mano y pies conservan su forma.
    liso = cv2.GaussianBlur(fina, (0, 0), 6)
    detalle = np.zeros(forma, np.uint8)
    for x0, y0, x1, y1 in ((1170, 200, 1500, 440), (1600, 1010, 1900, 1260), (1560, 1480, 1720, 1596), (600, 1450, 740, 1560)):
        detalle[y0:y1, x0:x1] = 255
    f = cv2.GaussianBlur(detalle, (0, 0), 12).astype(np.float32) / 255
    return (cv2.GaussianBlur(fina, (0, 0), 1.6) * f + liso * (1 - f)).astype(np.uint8)


def mechones(forma, rng):
    """Ángulo y tono del pelo: rizos cortos que salen de la frente."""
    yy, xx = np.mgrid[0 : forma[0], 0 : forma[1]].astype(np.float32)
    dx, dy = xx - 1300 * ESCALA, yy - 380 * ESCALA
    radial = np.arctan2(dy, dx)
    ruido = cv2.GaussianBlur(rng.standard_normal(forma).astype(np.float32), (0, 0), 16)
    ruido /= np.abs(ruido).max()
    ang = radial + 0.5 + 2.6 * ruido
    vuelta = np.sin(radial * 26 + np.hypot(dx, dy) * 0.05 + 9 * ruido)
    return ang, np.clip(0.34 + 0.34 * vuelta, 0.05, 0.8)


def main():
    SALIDA.mkdir(exist_ok=True)
    img = cv2.imread(str(AQUI / "fuentes/ribera-sisifo-prado.jpg"))
    alfa = recortar(img)
    grande = (img.shape[1] * ESCALA, img.shape[0] * ESCALA)
    gris = cv2.cvtColor(img, cv2.COLOR_BGR2GRAY)
    gris = cv2.bilateralFilter(gris, 9, 22, 7)
    gris = cv2.resize(gris, grande, interpolation=cv2.INTER_CUBIC).astype(np.float32) / 255
    alfa = cv2.resize(alfa, grande, interpolation=cv2.INTER_CUBIC)
    dentro = alfa > 127

    # Luz pareja y con relieve: rango completo dentro de la figura y realce local.
    bajo, alto = np.percentile(gris[dentro], [3, 98])
    luz = np.clip((gris - bajo) / (alto - bajo), 0, 1) ** 0.75
    base = cv2.GaussianBlur(luz, (0, 0), 38)
    luz = np.clip(luz + 0.9 * (luz - base), 0, 1)
    fino = cv2.GaussianBlur(luz, (0, 0), 7)
    luz = np.clip(luz + 0.8 * (luz - fino), 0, 1)

    forma = img.shape[:2]
    a_escala = lambda p, s=1: cv2.resize(poligono(p, forma, s), grande) > 127  # noqa: E731
    cabeza = a_escala(CABEZA) & dentro
    # Borde del pelo irregular, por dentro y por fuera: rizos y no casco.
    onda = cv2.GaussianBlur(np.random.default_rng(3).standard_normal(luz.shape).astype(np.float32), (0, 0), 9)
    onda = onda / onda.std() * 9
    yy, xx = np.mgrid[0 : luz.shape[0], 0 : luz.shape[1]].astype(np.float32)
    mover = lambda m: cv2.remap(m.astype(np.uint8), xx + onda, yy + onda, cv2.INTER_NEAREST) > 0  # noqa: E731
    pelo = cabeza & ~mover(a_escala(CARA, 2)) & ~a_escala(OREJA, 1)
    fuera = pelo & ~mover(cv2.erode(dentro.astype(np.uint8), np.ones((13, 13), np.uint8)))
    fuera[:, : 1222 * ESCALA] = False
    fuera[388 * ESCALA :] = False  # bajo el pelo, la mandíbula conserva su contorno
    dentro = dentro & ~fuera
    alfa = np.where(fuera, 0, alfa).astype(np.uint8)
    cabeza &= dentro
    pelo &= dentro
    pelo &= cv2.GaussianBlur(luz, (0, 0), 5) < 0.42
    for d in DEDOS:
        surco = np.zeros(luz.shape, np.float32)
        cv2.polylines(surco, [np.array(d) * ESCALA], False, 1.0, 7, cv2.LINE_AA)
        luz *= 1 - cv2.GaussianBlur(surco, (0, 0), 1.5)

    rng = np.random.default_rng(1655)
    ang = campo([(x * ESCALA, y * ESCALA, g) for x, y, g in GUIAS], luz.shape, 60)
    ang_pelo, rizo = mechones(luz.shape, rng)
    piel = dentro & ~cabeza
    cara = cabeza & ~pelo
    sombra = 1 - luz
    # Placa negra: la línea es la luz. Papel: la línea es la sombra.
    # (zona, ángulo, luz, sombra, separación)
    pases = (
        (piel, ang, luz, sombra, 9.5),
        (cara, ang, luz, sombra, 5.2),
        (pelo, ang_pelo, rizo * 0.8, 1.0 - rizo * 0.55, 6.5),
    )
    claro, oscuro = np.zeros(luz.shape, np.float32), np.zeros(luz.shape, np.float32)
    for zona, a, l, s, sep in pases:
        claro = np.maximum(claro, achurar(0.10 + 0.86 * l**1.15, zona, a, sep, rng, 0.92))
        oscuro = np.maximum(oscuro, achurar(np.clip(s * 1.15 - 0.06, 0, 1), zona, a, sep, rng, 0.8))
        if zona is not pelo:
            cruz = np.clip((s - 0.45) * 1.7, 0, 1)
            oscuro = np.maximum(oscuro, achurar(cruz, zona, a + np.deg2rad(52), sep, rng, 0.62))

    # Contorno: solo donde la figura se perdería contra el fondo.
    borde = cv2.morphologyEx(dentro.astype(np.uint8), cv2.MORPH_GRADIENT, np.ones((3, 3), np.uint8))
    borde = cv2.GaussianBlur(borde.astype(np.float32), (0, 0), 0.9) * 1.7
    borde[cv2.dilate(pelo.astype(np.uint8), np.ones((9, 9), np.uint8)) > 0] = 0
    lado = np.clip(1.25 - 1.5 * cv2.GaussianBlur(luz, (0, 0), 9), 0, 1)
    claro = np.maximum(claro, np.clip(borde * lado, 0, 1))
    oscuro = np.maximum(oscuro, np.clip(borde * 1.4, 0, 1))

    resto = np.full(forma, 255, np.uint8)
    zonas = {}
    for nombre in ("pierna", "brazo", "pierna-atras"):
        z = cv2.min(poligono(PARTES[nombre]["zona"], forma), resto)
        resto = cv2.subtract(resto, z)
        zonas[nombre] = z
    zonas["torso"] = resto

    datos = {"ancho": grande[0], "alto": grande[1], "capas": []}
    for nombre, parte in PARTES.items():
        z = cv2.resize(zonas[nombre], grande, interpolation=cv2.INTER_LINEAR) > 127
        cuerpo = np.where(z, alfa, 0).astype(np.uint8)
        for tinta, trazo in (("luz", claro), ("sombra", oscuro)):
            m = (np.where(z & (alfa > 20), trazo, 0) * 255).astype(np.uint8)
            cv2.imwrite(str(SALIDA / f"{nombre}-{tinta}.png"), m)
        cv2.imwrite(str(SALIDA / f"{nombre}-cuerpo.png"), cuerpo)
        gx, gy = parte["giro"]
        datos["capas"].append({"nombre": nombre, "giro": [gx * ESCALA, gy * ESCALA]})
    (SALIDA / "capas.json").write_text(json.dumps(datos, indent=2) + "\n")


if __name__ == "__main__":
    main()
