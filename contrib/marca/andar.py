# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.2.*", "numba==0.62.*", "opencv-python-headless==4.12.0.88"]
# ///
"""Paso de Sísifo: ocho poses sobre las capas del grabado, ladera sin costura y corbata al viento.

El suelo retrocede `AVANCE` por cuadro y el pie apoyado va con él. Una vuelta de la bola son
ocho pasos, y la ladera se repite cada media vuelta: todo calza al volver a empezar.
"""

import cv2
import numpy as np

from buril import achurar
from escena import ALTO, ANCHO, BOLA, CAPAS, FX, FY, GIRO, RADIO_BOLA, SUELO, brazo_lejano, cinta, leer, reducir

CUADROS = 8
VUELTA = 8 * CUADROS
AVANCE = 2 * np.pi * RADIO_BOLA / VUELTA
LARGO = round(AVANCE * VUELTA / 2)
HONDO = 900
CAJA = (300, 680, 1910, 2400)  # lo que ocupa la figura en la escena
MARGEN = 60  # sobra de ladera por arriba: su canto no es recto
# Cada capa sigue un poco bajo la que la tapa: al doblar no se abre un hueco.
TRASLAPE = {"pierna-atras": 130, "torso": 45, "brazo": 14}

# Articulaciones en píxeles de la pintura.
CADERA, RODILLA, TOBILLO = (700, 900), (1265, 960), (1430, 1450)
CADERA_2, RODILLA_2, TOBILLO_2 = (760, 930), (1070, 1240), (570, 1360)
PIE = [(1392, 1545), (1560, 1540), (1690, 1535)]
PIE_2 = [(600, 1460), (650, 1520), (700, 1510)]
FIJOS = [(1800, 1150), (1740, 1080), (1700, 1220), (1330, 420)]
TRONCO = [(1100, 330), (900, 380), (760, 520), (640, 700), (610, 880), (900, 640), (1300, 260), (1400, 340), (1250, 520)]


def rodilla(cadera, tobillo, a, b):
    """Dos huesos de largo fijo: dónde queda la rodilla, siempre hacia adelante."""
    c, t = np.array(cadera, float), np.array(tobillo, float)
    d = np.linalg.norm(t - c)
    u = (t - c) / d
    d = min(d, a + b - 1)
    x = (a * a - b * b + d * d) / (2 * d)
    return c + u * x + np.array([u[1], -u[0]]) * np.sqrt(max(a * a - x * x, 0))


def paso(k, inicio, alza):
    """Avance y altura del pie: cinco cuadros apoyado y tres en el aire."""
    k %= CUADROS
    if k <= 4:
        return inicio - AVANCE * k, 0.0
    f, h = {5: (0.3, 0.8), 6: (0.7, 1.0), 7: (0.94, 0.5)}[k]
    return inicio - AVANCE * 4 * (1 - f), -alza * h


def tramo(a, b, n=5):
    return [tuple(np.array(a, float) + (np.array(b, float) - np.array(a, float)) * t) for t in np.linspace(0, 1, n)]


def girar(puntos, centro, nuevo, grados):
    a = np.deg2rad(grados)
    R = np.array([[np.cos(a), -np.sin(a)], [np.sin(a), np.cos(a)]])
    return [tuple(R @ (np.array(p, float) - centro) + nuevo) for p in puntos]


def pose(k):
    """Puntos de cada capa: dónde están en la pintura y a dónde van."""
    # El cuerpo empuja dos veces por ciclo, una con cada pierna.
    f = 4 * np.pi * (k - 1) / CUADROS
    vaiven = np.array([9 * np.sin(f), 7 * (1 - np.cos(f))])
    mover = lambda ps, peso=1.0: [tuple(np.array(p, float) + vaiven * peso) for p in ps]  # noqa: E731

    x, y = paso(k, TOBILLO[0] + 0.6 * AVANCE, 75)
    t1 = np.array([x, TOBILLO[1] + y])
    c1 = np.array(CADERA) + vaiven
    r1 = rodilla(c1, t1, np.hypot(*np.subtract(RODILLA, CADERA)), np.hypot(*np.subtract(TOBILLO, RODILLA)))
    x, y = paso(k + 3, TOBILLO_2[0] + 4 * AVANCE, 55)
    t2 = np.array([x, TOBILLO_2[1] + 34 + y])
    c2 = np.array(CADERA_2) + vaiven
    r2 = rodilla(c2, t2, np.hypot(*np.subtract(RODILLA_2, CADERA_2)), np.hypot(*np.subtract(TOBILLO_2, RODILLA_2)))

    tronco = [*FIJOS, *TRONCO, CADERA, (640, 980)], [*FIJOS, *mover(TRONCO), *mover([CADERA, (640, 980)])]
    pierna = (
        [(610, 880), (640, 1000), (690, 800), *tramo(CADERA, RODILLA), *tramo(RODILLA, TOBILLO)[1:], *PIE],
        [*mover([(610, 880), (640, 1000), (690, 800)]), *tramo(c1, r1), *tramo(r1, t1)[1:], *girar(PIE, TOBILLO, t1, 9 if y else 0)],
    )
    atras = (
        [*tramo(CADERA_2, RODILLA_2), *tramo(RODILLA_2, TOBILLO_2)[1:], *PIE_2],
        [*tramo(c2, r2), *tramo(r2, t2)[1:], *girar(PIE_2, TOBILLO_2, t2, 0)],
    )
    return {"pierna-atras": atras, "torso": tronco, "brazo": tronco, "pierna": pierna}


def doblar(origen, destino, xx, yy, paso_malla=8):
    """Mínimos cuadrados móviles, versión rígida (Schaefer 2006), del destino al origen."""
    q, p = np.array(origen, np.float64), np.array(destino, np.float64)
    gx, gy = xx[::paso_malla, ::paso_malla].astype(np.float64), yy[::paso_malla, ::paso_malla].astype(np.float64)
    v = np.stack([gx, gy], -1)[..., None, :]
    w = 1 / (((v - p) ** 2).sum(-1) + 4) ** 1.5
    w /= w.sum(-1, keepdims=True)
    pc, qc = (w[..., None] * p).sum(-2), (w[..., None] * q).sum(-2)
    ph, qh = p - pc[..., None, :], q - qc[..., None, :]
    c = (w * (ph * qh).sum(-1)).sum(-1)
    s = (w * (ph[..., 0] * qh[..., 1] - ph[..., 1] * qh[..., 0])).sum(-1)
    n = np.hypot(c, s) + 1e-9
    c, s = c / n, s / n
    d = v[..., 0, :] - pc
    mx, my = c * d[..., 0] - s * d[..., 1] + qc[..., 0], s * d[..., 0] + c * d[..., 1] + qc[..., 1]
    forma = xx.shape[::-1]
    # La malla cae en la esquina de cada celda, no en su centro: se amplía con la misma convención.
    A = np.array([[1 / paso_malla, 0, 0], [0, 1 / paso_malla, 0]])
    return [cv2.warpAffine(m.astype(np.float32), A, forma, flags=cv2.INTER_LINEAR | cv2.WARP_INVERSE_MAP, borderMode=cv2.BORDER_REPLICATE) for m in (mx, my)]


def capas_figura():
    """Cada parte con su traslape, a escala de la pintura."""
    partes = ("pierna-atras", "torso", "brazo", "pierna")
    cuerpo = {p: leer(f"{p}-cuerpo") for p in partes}
    # Bajo el antebrazo queda un borde de rodilla que el corte dejó en el brazo.
    yy, xx = np.mgrid[0 : cuerpo["brazo"].shape[0], 0 : cuerpo["brazo"].shape[1]].astype(np.float32) / 2
    resto = (xx < 1345) & (yy > 1066 - (1336 - xx) * 0.55)
    cuerpo["pierna"] = np.where(resto, cv2.max(cuerpo["pierna"], cuerpo["brazo"]), cuerpo["pierna"])
    cuerpo["brazo"] = np.where(resto, 0, cuerpo["brazo"]).astype(np.uint8)
    todo = np.maximum.reduce(list(cuerpo.values()))
    trazo = {t: np.maximum.reduce([leer(f"{p}-{t}") for p in partes]) for t in ("luz", "sombra")}
    x0, y0, x1, y1 = CAJA
    salida = {"lejos": {t: brazo_lejano(t)[y0:y1, x0:x1] for t in ("cuerpo", "luz", "sombra")}}
    for p in partes:
        lejos = cv2.distanceTransform((cuerpo[p] < 128).astype(np.uint8), cv2.DIST_L2, 5)
        zona = np.where(lejos <= 2 * TRASLAPE.get(p, 0), todo, cuerpo[p])
        salida[p] = {"cuerpo": reducir(zona, 0.5), **{t: reducir(cv2.min(m, zona), 0.5) for t, m in trazo.items()}}
    return salida


def figura(k, capas):
    """Silueta y trazos de un cuadro, ya inclinados sobre la ladera y recortados a `CAJA`."""
    x0, y0, x1, y1 = CAJA
    yy, xx = np.mgrid[y0:y1, x0:x1].astype(np.float32)
    I = cv2.invertAffineTransform(GIRO)
    ux, uy = I[0, 0] * xx + I[0, 1] * yy + I[0, 2] - FX, I[1, 0] * xx + I[1, 1] * yy + I[1, 2] - FY
    lejos = capas["lejos"]
    sil, tinta = lejos["cuerpo"], {t: lejos[t] for t in ("luz", "sombra")}
    for p, (origen, destino) in pose(k).items():
        mx, my = doblar(origen, destino, ux, uy)
        m = {n: cv2.remap(c, mx, my, cv2.INTER_LINEAR).astype(np.float32) / 255 for n, c in capas[p].items()}
        if p == "pierna-atras":
            # Al recogerse, la rodilla lejana pasaría por encima del muslo cercano.
            visible = uy > 930
            m = {n: c * visible for n, c in m.items()}
        sil = np.maximum(sil, m["cuerpo"])
        for t in tinta:
            tinta[t] = np.maximum(tinta[t] * (1 - m["cuerpo"]), m[t])
    halo = np.clip(cv2.GaussianBlur(sil, (0, 0), 3) * 1.9, 0, 1)
    return halo, tinta["luz"], tinta["sombra"]


def corbata(k):
    """La pala y la cola ondean; collar y nudo quedan quietos. Silueta y tela sin las franjas."""
    f4 = 4
    sil, pli = np.zeros((ALTO, ANCHO), np.uint8), np.zeros((ALTO, ANCHO), np.uint8)
    aPix = lambda p: np.round((np.asarray(p) + [FX, FY]) * 2**f4).astype(np.int32)  # noqa: E731

    def ondear(puntos, amplitud):
        n = len(puntos) - 1
        fase = 2 * np.pi * (k - 1) / CUADROS
        return [(x, y + amplitud * (i / n) ** 1.4 * (np.sin(fase - 1.1 * i) - np.sin(-1.1 * i)), w) for i, (x, y, w) in enumerate(puntos)]

    pala = ondear([(1158, 322, 34), (1100, 268, 46), (1010, 222, 66), (900, 214, 84), (790, 236, 98), (680, 222, 112), (560, 160, 124)], 34)
    cola = ondear([(1150, 326, 28), (1098, 296, 36), (1020, 276, 44), (930, 290, 50), (850, 322, 54)], 22)
    collar = [(1160, 312, 26), (1184, 360, 26), (1174, 425, 28), (1180, 500, 28), (1202, 590, 26)]
    nudo = np.array([(1182, 306), (1176, 350), (1132, 338), (1130, 292)], float)
    q, d, n, poli = cinta(pala, 74)
    poli2, poli3 = cinta(cola, 34)[3], cinta(collar)[3]
    for grueso, formas in ((5, (poli2, poli)), (4, (poli3, nudo))):
        for p in formas:
            cv2.fillPoly(pli, [aPix(p)], 0, cv2.LINE_AA, f4)
            cv2.fillPoly(sil, [aPix(p)], 255, cv2.LINE_AA, f4)
            cv2.polylines(pli, [aPix(p)], True, 255, grueso, cv2.LINE_AA, f4)
        if grueso == 5:
            for j in range(70, 395, 34):
                a, i = q[j, :2] + n[j] * q[j, 2] * 0.47, min(j + 26, 399)
                cv2.line(pli, aPix(a), aPix(q[i, :2] - n[i] * q[i, 2] * 0.47), 255, 9, cv2.LINE_AA, f4)
    x0, y0, x1, y1 = CAJA
    s, p = (cv2.warpAffine(m, GIRO, (ANCHO, ALTO), flags=cv2.INTER_AREA)[y0:y1, x0:x1].astype(np.float32) / 255 for m in (sil, pli))
    return s, s * (1 - p)


def ruido_periodico(rng, sx, sy, forma, periodo):
    r = rng.standard_normal((forma[0], periodo)).astype(np.float32)
    r = np.tile(r, (1, 3))
    f = max(1, int(sy / 4))
    chico = cv2.resize(r, None, fx=1 / f, fy=1 / f, interpolation=cv2.INTER_AREA)
    chico = cv2.GaussianBlur(chico, (0, 0), sx / f, sigmaY=sy / f)
    r = cv2.resize(chico, (3 * periodo, forma[0]), interpolation=cv2.INTER_CUBIC)[:, periodo : 2 * periodo]
    r = np.tile(r / r.std(), (1, 2))
    return r[:, : forma[1]]


def ladera():
    """Franja horizontal que se repite cada `LARGO`: luz y sombra."""
    rng = np.random.default_rng(1655)
    cose = 260
    forma = (HONDO + MARGEN, LARGO + cose)
    yy = np.mgrid[0 : forma[0], 0 : forma[1]][0].astype(np.float32) - MARGEN
    ruta = np.random.default_rng(5).normal(0, 7, 65)
    canto = np.interp(np.arange(forma[1]) % LARGO, np.linspace(0, LARGO, 65), np.append(ruta[:-1], ruta[0]))
    p = yy - canto.astype(np.float32)
    r1, r2 = (ruido_periodico(rng, *s, forma, LARGO) for s in ((110, 40), (30, 9)))
    piedra = np.clip(0.5 + 0.34 * r1 + 0.2 * r2, 0, 1)
    hondo = np.exp(-np.maximum(p, 0) / 420)
    ang = 0.2 * r1 + 0.1 * r2
    luz, sombra = np.clip(piedra * hondo * 1.2, 0, 1), np.clip((1 - piedra) * hondo * 1.1, 0, 1)
    lineas = [achurar(m, p > 0, ang, 7.0, rng, 0.95, minimo=0.7) for m in (luz, sombra)]
    lineas[1] = np.maximum(lineas[1], achurar(np.clip(sombra * 1.6 - 0.75, 0, 1), p > 0, ang + 0.8, 7.0, rng, 0.7, minimo=0.7))
    # El tono ya calza; cada línea se corta en un punto distinto para que la unión no se vea.
    corte = rng.uniform(20, cose - 20, forma[0] // 7 + 1).repeat(7)[: forma[0], None]
    usar = np.arange(cose)[None] < corte
    for m in lineas:
        m[:, :cose] = np.where(usar, m[:, LARGO:], m[:, :cose])
    return [m[:, :LARGO] for m in lineas]


def contacto():
    """Sombra fija bajo la bola: la ladera corre y ella no."""
    yy, xx = np.mgrid[0:ALTO, 0:ANCHO].astype(np.float32)
    I = cv2.invertAffineTransform(GIRO)
    largo, p = I[0, 0] * xx + I[0, 1] * yy + I[0, 2] - BOLA[0], I[1, 0] * xx + I[1, 1] * yy + I[1, 2] - SUELO
    m = np.exp(-((largo / 380) ** 2) - (np.maximum(p, 0) / 60) ** 2)
    a = -np.deg2rad(15)
    rng = np.random.default_rng(2)
    dentro = (p > 0) & (m > 0.05)
    return np.maximum(*(achurar(np.clip(t, 0, 1), dentro, np.full_like(m, a + g), 7.0, rng, 0.95, minimo=0.7) for t, g in ((m, 0), (m * 1.6 - 0.75, 0.8))))
