"""Achurado de buril: líneas que siguen un campo de dirección, con grosor según el tono."""

import cv2
import numpy as np
from numba import njit


@njit(cache=True)
def trazar(tx, ty, mascara, zona, sep, paso, orden, max_pasos):
    """Líneas de corriente a distancia pareja (Jobard y Lefer). Devuelve puntos y cortes."""
    alto, ancho = mascara.shape
    celda = sep
    gh, gw = int(alto / celda) + 2, int(ancho / celda) + 2
    cupo = 24
    cuenta = np.zeros((gh, gw), np.int32)
    gx = np.zeros((gh, gw, cupo), np.float32)
    gy = np.zeros((gh, gw, cupo), np.float32)
    puntos = np.zeros((6_000_000, 2), np.float32)
    cortes = np.zeros(400_000, np.int64)
    n, k = 0, 0

    def libre(x, y, dist):
        cx, cy = int(x / celda), int(y / celda)
        for j in range(max(0, cy - 1), min(gh, cy + 2)):
            for i in range(max(0, cx - 1), min(gw, cx + 2)):
                for q in range(cuenta[j, i]):
                    if (gx[j, i, q] - x) ** 2 + (gy[j, i, q] - y) ** 2 < dist * dist:
                        return False
        return True

    ida = np.zeros((max_pasos, 2), np.float32)
    vuelta = np.zeros((max_pasos, 2), np.float32)
    tramo = np.zeros((2 * max_pasos + 1, 2), np.float32)
    for o in range(orden.shape[0]):
        x0, y0 = orden[o, 0], orden[o, 1]
        if not mascara[int(y0), int(x0)] or not libre(x0, y0, sep):
            continue
        largo = [0, 0]
        for s in range(2):
            x, y = x0, y0
            iy, ix = int(y), int(x)
            z0 = zona[iy, ix]
            sg = 1.0 if s == 0 else -1.0
            px, py = tx[iy, ix] * sg, ty[iy, ix] * sg
            for _ in range(max_pasos):
                iy, ix = int(y), int(x)
                dx, dy = tx[iy, ix], ty[iy, ix]
                if dx * px + dy * py < 0:
                    dx, dy = -dx, -dy
                x += dx * paso
                y += dy * paso
                px, py = dx, dy
                if not (1 <= x < ancho - 1 and 1 <= y < alto - 1):
                    break
                if not mascara[int(y), int(x)] or zona[int(y), int(x)] != z0 or not libre(x, y, sep * 0.55):
                    break
                if s == 0:
                    ida[largo[0], 0], ida[largo[0], 1] = x, y
                else:
                    vuelta[largo[1], 0], vuelta[largo[1], 1] = x, y
                largo[s] += 1
        m = 0
        for q in range(largo[1] - 1, -1, -1):
            tramo[m] = vuelta[q]
            m += 1
        tramo[m, 0], tramo[m, 1] = x0, y0
        m += 1
        for q in range(largo[0]):
            tramo[m] = ida[q]
            m += 1
        if m * paso < sep * 1.5:
            continue
        if n + m >= puntos.shape[0] or k + 1 >= cortes.shape[0]:
            break
        for q in range(m):
            puntos[n] = tramo[q]
            n += 1
            i, j = int(tramo[q, 0] / celda), int(tramo[q, 1] / celda)
            if cuenta[j, i] < cupo:
                gx[j, i, cuenta[j, i]], gy[j, i, cuenta[j, i]] = tramo[q, 0], tramo[q, 1]
                cuenta[j, i] += 1
        cortes[k] = n
        k += 1
    return puntos[:n], cortes[:k]


@njit(cache=True)
def entintar(lienzo, puntos, cortes, grosor, minimo):
    """Pinta cada punto como un disco cuyo radio es la mitad del grosor local."""
    alto, ancho = lienzo.shape
    ini = 0
    for k in range(cortes.shape[0]):
        fin = cortes[k]
        for q in range(ini, fin):
            x, y = puntos[q, 0], puntos[q, 1]
            g = grosor[int(y), int(x)]
            if g < minimo:
                continue
            # El buril entra y sale de la plancha: las puntas se afinan.
            g *= min(1.0, 0.25 + min(q - ini, fin - 1 - q) * 0.09)
            r = g * 0.5
            for j in range(max(0, int(y - r - 1)), min(alto, int(y + r + 2))):
                for i in range(max(0, int(x - r - 1)), min(ancho, int(x + r + 2))):
                    d = np.sqrt((i + 0.5 - x) ** 2 + (j + 0.5 - y) ** 2)
                    v = min(1.0, max(0.0, r + 0.5 - d))
                    if v > lienzo[j, i]:
                        lienzo[j, i] = v
        ini = fin


def semillas(mascara, sep, rng):
    ys, xs = np.nonzero(mascara[:: max(1, int(sep / 2)), :: max(1, int(sep / 2))])
    f = max(1, int(sep / 2))
    p = np.stack([xs * f, ys * f], 1).astype(np.float32)
    rng.shuffle(p)
    return p


def campo(guias, forma, alcance=30):
    """Ángulo por píxel, interpolado desde guías a mano (x, y, grados).

    Suma con el ángulo doble: una línea a 0° y otra a 180° son la misma.
    """
    alto, ancho = forma
    f = 8
    yy, xx = np.mgrid[0:alto:f, 0:ancho:f].astype(np.float32)
    c, s = np.zeros_like(xx), np.zeros_like(xx)
    for x, y, grados in guias:
        w = 1.0 / ((xx - x) ** 2 + (yy - y) ** 2 + alcance**2) ** 1.6
        c += w * np.cos(2 * np.deg2rad(grados))
        s += w * np.sin(2 * np.deg2rad(grados))
    n = np.hypot(c, s)
    c = cv2.resize(c / n, (ancho, alto), interpolation=cv2.INTER_CUBIC)
    s = cv2.resize(s / n, (ancho, alto), interpolation=cv2.INTER_CUBIC)
    return np.arctan2(s, c) / 2


def achurar(tono, mascara, angulo, sep, rng, peso, minimo=0.35, paso=1.0, zona=None):
    """`tono` 0..1 es cuánta tinta lleva; `peso` es el grosor máximo respecto de `sep`."""
    tx, ty = np.cos(angulo).astype(np.float32), np.sin(angulo).astype(np.float32)
    if zona is None:
        zona = np.zeros(mascara.shape, np.int32)
    pts, cor = trazar(tx, ty, mascara, zona, float(sep), paso, semillas(mascara, sep, rng), 6000)
    lienzo = np.zeros(mascara.shape, np.float32)
    entintar(lienzo, pts, cor, (tono * sep * peso).astype(np.float32), minimo)
    return lienzo
