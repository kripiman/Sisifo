# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.2.*", "numba==0.62.*", "opencv-python-headless==4.12.0.88"]
# ///
"""Compone figura, bola, corbata, colina y rayos. Uso: `uv run escena.py`."""

from pathlib import Path

import cv2
import numpy as np

from buril import achurar

AQUI = Path(__file__).parent
CAPAS, SALIDA = AQUI / "capas", AQUI / "salida"
ANCHO, ALTO = 3400, 2600
# Colores en BGR.
TINTA, HUESO = (11, 13, 14), (214, 232, 240)
COBALTO, COBALTO_PLACA = (196, 66, 27), (232, 98, 48)
PENDIENTE = 15  # grados
FX, FY = 180, 640  # dónde cae la pintura en el lienzo, antes de inclinar
BOLA, RADIO_BOLA = (FX + 2200, FY + 760), 820
SUELO = FY + 1580
EJE = (1500, SUELO)

GIRO = cv2.getRotationMatrix2D(EJE, PENDIENTE, 1.0)


def leer(nombre):
    return cv2.imread(str(CAPAS / f"{nombre}.png"), cv2.IMREAD_GRAYSCALE)


def poner(img, M):
    return cv2.warpAffine(img, M, (ANCHO, ALTO), flags=cv2.INTER_AREA).astype(np.float32) / 255


def componer(A, B):
    return (np.vstack([A, [0, 0, 1]]) @ np.vstack([B, [0, 0, 1]]))[:2]


def reducir(img, f):
    return cv2.resize(img, None, fx=f, fy=f, interpolation=cv2.INTER_AREA)


def capa_figura(nombre, tinta):
    img = reducir(leer(f"{nombre}-{tinta}"), 0.5)
    return poner(img, componer(GIRO, np.array([[1, 0, FX], [0, 1, FY]], float)))


def brazo_lejano(tinta):
    """El antebrazo cercano, dado vuelta, asoma tras la cabeza y se apoya en la bola."""
    img = reducir(leer(f"brazo-{tinta}"), 0.5)
    img[:, :1330] = 0
    a, k = np.deg2rad(-8), 0.88
    codo, destino = np.array([1310, 930]), np.array([1330, 420])
    L = np.array([[np.cos(a), -np.sin(a)], [np.sin(a), np.cos(a)]]) @ np.diag([k, -k])
    M = np.hstack([L, (destino - L @ codo + [FX, FY])[:, None]])
    m = poner(img, componer(GIRO, M))
    m[1052:] = 0  # termina detrás del pelo; más abajo asomaba suelto junto a la mandíbula
    return m


def capa_bola(tinta):
    img = leer(f"bola-{tinta}")
    f = RADIO_BOLA / 1500
    img = reducir(img, f)
    c = img.shape[0] / 2
    return poner(img, componer(GIRO, np.array([[1, 0, BOLA[0] - c], [0, 1, BOLA[1] - c]], float)))


def curva(p, n=400):
    """Catmull-Rom por los puntos dados; la última columna es el ancho."""
    p = np.array(p, float)
    p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    t = np.linspace(0, len(p) - 3 - 1e-6, n)
    i = t.astype(int)
    u = (t - i)[:, None]
    a, b, c, d = p[i], p[i + 1], p[i + 2], p[i + 3]
    return 0.5 * (2 * b + (c - a) * u + (2 * a - 5 * b + 4 * c - d) * u**2 + (3 * b - a - 3 * c + d) * u**3)


def cinta(p, punta=0):
    q = curva(p)
    d = np.gradient(q[:, :2], axis=0)
    d /= np.linalg.norm(d, axis=1, keepdims=True)
    n = np.stack([-d[:, 1], d[:, 0]], 1)
    izq, der = q[:, :2] + n * q[:, 2:] / 2, q[:, :2] - n * q[:, 2:] / 2
    fin = [q[-1, :2] + d[-1] * punta] if punta else []
    return q, d, n, np.vstack([izq, *[f[None] for f in fin], der[::-1]])


def corbata():
    """Devuelve silueta y pliegues. Collar, nudo y pala que vuela sobre la espalda."""
    f4 = 4
    sil, pli = np.zeros((ALTO, ANCHO), np.uint8), np.zeros((ALTO, ANCHO), np.uint8)
    aPix = lambda p: np.round((np.asarray(p) + [FX, FY]) * 2**f4).astype(np.int32)  # noqa: E731
    pala = [(1158, 322, 34), (1100, 268, 46), (1010, 222, 66), (900, 214, 84), (790, 236, 98), (680, 222, 112), (560, 160, 124)]
    q, d, n, poli = cinta(pala, 74)
    cola = [(1150, 326, 28), (1098, 296, 36), (1020, 276, 44), (930, 290, 50), (850, 322, 54)]
    _, _, _, poli2 = cinta(cola, 34)
    collar = [(1160, 312, 26), (1184, 360, 26), (1174, 425, 28), (1180, 500, 28), (1202, 590, 26)]
    _, _, _, poli3 = cinta(collar)
    nudo = [(1182, 306), (1176, 350), (1132, 338), (1130, 292)]
    for p in (poli2, poli):
        cv2.fillPoly(pli, [aPix(p)], 0, cv2.LINE_AA, f4)
        cv2.fillPoly(sil, [aPix(p)], 255, cv2.LINE_AA, f4)
        cv2.polylines(pli, [aPix(p)], True, 255, 5, cv2.LINE_AA, f4)
    # Franjas al sesgo en la pala.
    for k in range(70, 395, 34):
        a = q[k, :2] + n[k] * q[k, 2] * 0.47
        j = min(k + 26, 399)
        b = q[j, :2] - n[j] * q[j, 2] * 0.47
        cv2.line(pli, aPix(a), aPix(b), 255, 9, cv2.LINE_AA, f4)
    for p in (poli3, np.array(nudo, float)):
        cv2.fillPoly(pli, [aPix(p)], 0, cv2.LINE_AA, f4)
        cv2.fillPoly(sil, [aPix(p)], 255, cv2.LINE_AA, f4)
        cv2.polylines(pli, [aPix(p)], True, 255, 4, cv2.LINE_AA, f4)
    return poner(sil, GIRO), poner(pli, GIRO)


def ruido(rng, sigma, sy=None):
    f = max(1, int((sy or sigma) / 4))  # ruido ancho: se calcula chico y se amplía
    r = rng.standard_normal((ALTO // f + 1, ANCHO // f + 1)).astype(np.float32)
    r = cv2.GaussianBlur(r, (0, 0), sigma / f, sigmaY=(sy or sigma) / f)
    return cv2.resize(r / r.std(), (ANCHO, ALTO), interpolation=cv2.INTER_CUBIC)


def colina(rng):
    """Ladera achurada. Devuelve cuerpo, línea de luz (placa negra) y de sombra (papel)."""
    yy, xx = np.mgrid[0:ALTO, 0:ANCHO].astype(np.float32)
    a = np.deg2rad(PENDIENTE)
    # Profundidad bajo la ladera, medida perpendicular a ella.
    prof = (yy - EJE[1]) * np.cos(a) + (xx - EJE[0]) * np.sin(a)
    largo = (xx - EJE[0]) * np.cos(a) - (yy - EJE[1]) * np.sin(a)
    canto = np.interp(largo, np.arange(-3000, 4000, 40), np.random.default_rng(5).normal(0, 7, 175))
    # El pie de atrás apoya más arriba que el de adelante: la ladera sube hasta él.
    p = prof - canto + 40 * np.exp(-(((largo - (FX + 640 - EJE[0])) / 260) ** 2))
    cuerpo = p > 0
    r1, r2 = ruido(rng, 110, 40), ruido(rng, 30, 9)
    piedra = np.clip(0.5 + 0.34 * r1 + 0.2 * r2, 0, 1)
    hondo = np.exp(-np.maximum(p, 0) / 420)
    # Sombras de contacto: bajo la bola, los pies y la rodilla.
    contacto = np.zeros_like(p)
    for x, w in ((BOLA[0], 380), (FX + 1540, 230), (FX + 650, 120), (FX + 1040, 100)):
        contacto = np.maximum(contacto, np.exp(-(((largo - (x - EJE[0])) / w) ** 2) - (np.maximum(p, 0) / 60) ** 2))
    ang = -a + 0.2 * r1 + 0.1 * r2
    luz = np.clip(piedra * hondo * 1.2 * (1 - 0.9 * contacto), 0, 1)
    sombra = np.clip(np.maximum((1 - piedra) * hondo * 1.1, contacto), 0, 1)
    lineas = [achurar(m, cuerpo, ang, 7.0, rng, 0.95, minimo=0.7) for m in (luz, sombra)]
    cruz = np.clip(sombra * 1.6 - 0.75, 0, 1)
    lineas[1] = np.maximum(lineas[1], achurar(cruz, cuerpo, ang + 0.8, 7.0, rng, 0.7, minimo=0.7))
    return cuerpo.astype(np.float32), *lineas


def rayos(centro, radio, rng):
    """Corona corta alrededor de la bola y un abanico largo: el barrido del radar."""
    m = np.zeros((ALTO, ANCHO), np.uint8)
    c = np.array(centro)
    for k in range(260):
        a = 2 * np.pi * k / 260
        u = np.array([np.cos(a), np.sin(a)])
        cv2.line(m, *[tuple(np.round((c + u * r) * 8).astype(int).tolist()) for r in (radio * 1.09, radio * 1.27)], 255, 4, cv2.LINE_AA, 3)
    for k in range(64):
        a = np.deg2rad(-172 + 1.25 * k + rng.normal(0, 0.12))
        u = np.array([np.cos(a), np.sin(a)])
        cv2.line(m, *[tuple(np.round((c + u * r) * 8).astype(int).tolist()) for r in (radio * 1.32, 4200)], 255, 3, cv2.LINE_AA, 3)
    return m.astype(np.float32) / 255


def grano(rng, m, fuerza=0.5):
    """Fotocopia: faltas de tinta y motas."""
    r = rng.random((ALTO, ANCHO)).astype(np.float32)
    r = cv2.GaussianBlur(r, (0, 0), 1.1)
    r = (r - r.min()) / (r.max() - r.min())
    return m * (r < 1 - 0.42 * fuerza)


def main():
    SALIDA.mkdir(exist_ok=True)
    rng = np.random.default_rng(1655)
    cuerpo_c, luz_c, sombra_c = colina(rng)
    sil, pli = corbata()
    centro = GIRO @ np.array([*BOLA, 1.0])
    ray = rayos(centro, RADIO_BOLA, rng)
    x0, y0, x1, y1 = 300, 250, 2450, 2350
    panel = np.zeros((ALTO, ANCHO), np.float32)
    panel[y0:y1, x0:x1] = 1
    orilla = np.minimum.reduce(
        [np.broadcast_to(np.arange(ANCHO)[None] - x0, panel.shape), x1 - np.broadcast_to(np.arange(ANCHO)[None], panel.shape),
         np.broadcast_to(np.arange(ALTO)[:, None] - y0, panel.shape), y1 - np.broadcast_to(np.arange(ALTO)[:, None], panel.shape)]
    )  # fmt: skip
    panel = grano(rng, panel) * (orilla > np.abs(ruido(rng, 3)) * 5)
    panel *= rng.random(panel.shape) < 0.55 + np.clip(orilla / 90, 0, 0.45)
    panel = cv2.GaussianBlur(panel.astype(np.float32), (0, 0), 0.8)

    bola = {t: capa_bola(t) for t in ("cuerpo", "luz", "sombra", "volumen")}
    lejos = {t: brazo_lejano(t) for t in ("cuerpo", "luz", "sombra")}
    partes = ("pierna-atras", "torso", "brazo", "pierna")
    figura = {(p, t): capa_figura(p, t) for p in partes for t in ("cuerpo", "luz", "sombra")}

    union = np.clip(sum(figura[p, "cuerpo"] for p in partes), 0, 1)

    for fondo in ("negro", "hueso"):
        papel, tinta = (TINTA, HUESO) if fondo == "negro" else (HUESO, TINTA)
        azul = COBALTO_PLACA if fondo == "negro" else COBALTO
        t = "luz" if fondo == "negro" else "sombra"
        for completa in (True, False):
            img = np.empty((ALTO, ANCHO, 3), np.float32)
            img[:] = papel

            def pintar(m, color):
                x, y, w, h = cv2.boundingRect((m > 0.004).astype(np.uint8))
                k = m[y : y + h, x : x + w, None]
                img[y : y + h, x : x + w] += (np.array(color, np.float32) - img[y : y + h, x : x + w]) * k

            if completa:
                pintar(panel, azul)
                pintar(ray, tinta)
            pintar(cuerpo_c, papel)
            pintar(luz_c if fondo == "negro" else sombra_c, tinta)
            pintar(bola["cuerpo"], papel)
            pintar(bola[t], tinta)
            pintar(bola["volumen"], TINTA)
            # Un halo por silueta completa: por parte dejaba costuras en hombro y cadera.
            for s, trazos in ((lejos["cuerpo"], (lejos[t],)), (union, [figura[p, t] for p in partes])):
                pintar(np.clip(cv2.GaussianBlur(s, (0, 0), 3) * 1.9, 0, 1), papel)
                pintar(np.maximum.reduce(trazos), tinta)
            # Sobre la placa azul la corbata va en hueso con franjas azules; sola, al revés.
            pintar(sil, HUESO if completa else azul)
            pintar(pli, azul if completa else HUESO)
            nombre = f"{'placa' if completa else 'escena'}-{fondo}.png"
            cv2.imwrite(str(SALIDA / nombre), np.clip(img, 0, 255).astype(np.uint8))


if __name__ == "__main__":
    main()
