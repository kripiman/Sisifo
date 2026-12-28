"""El computador y el teléfono de «¿Cómo lo instalo?», en la landing. Los usa `manos.py`."""

import cv2
import numpy as np

from busto import LADO
from escena import COBALTO_PLACA, HUESO, TINTA
from lamina import GRIS, PAPEL, XX, YY, forma, rectangulo, separar

# El teléfono visto de frente, antes de inclinarlo.
CARA = (100, 100, 628, 1156)
PANTALLA = (121, 124, 607, 1132)


def computador(lamina, x, y, ancho=1180, alto=880):
    """Abierto y de frente, sobre una mesa que entra por la izquierda. Devuelve dónde va su pantalla."""
    base = y + alto
    canto = base + 322
    lamina.grabar(np.full_like(XX, 0.2), forma([(0, base + 150), (2010, base + 150), (2140, canto), (0, canto)]), 20, 0, 8)
    lamina.grabar(np.full_like(XX, 0.5), forma([(0, canto), (2140, canto), (2140, canto + 68), (0, canto + 68)]), 12, 0, 8)
    lamina.grabar(np.clip(0.95 - (XX - x - 70) / 2600, 0, 1), rectangulo(x, y, x + ancho, base, 46), 12, 0, 9)
    lamina.grabar(np.clip(1 - (XX - x) / 2600, 0, 1), forma([(x + 10, base), (x + ancho - 10, base), (x + ancho + 80, base + 190), (x + ancho + 80, base + 250), (x - 80, base + 250), (x - 80, base + 190)]), 12, 0, 9)
    # La base se abre hacia adelante, y las teclas con ella.
    punto = lambda u, v: (x + 70 - 0.42 * v + (ancho - 140 + 0.84 * v) * u, base + v)  # noqa: E731
    teclas = np.zeros((LADO, LADO), np.uint8)
    for v in range(22, 122, 33):
        for k in range(15):
            a, b = (k + 0.09) / 15, (k + 0.91) / 15
            cv2.fillPoly(teclas, [np.int32([punto(a, v), punto(b, v), punto(b, v + 24), punto(a, v + 24)])], 255, cv2.LINE_AA)
    lamina.poner(teclas / np.float32(255), TINTA)
    return x + 58, y + 58, x + ancho - 58, base - 58


def telefono(lamina, M):
    """Ocupa el lugar del mazo de cartas del grabado, en su misma perspectiva.

    Devuelve el cuerpo y la función que inclina un dibujo hecho de frente.
    """
    x0, y0, x1, y1 = CARA
    mazo = ((179, -85), (464, -91), (607, 554), (255, 557))
    H = cv2.getPerspectiveTransform(np.float32([(x0, y0), (x1, y0), (x1, y1), (x0, y1)]), np.float32([M @ (*p, 1) for p in mazo]))
    inclinar = lambda img: cv2.warpPerspective(img, H, (LADO, LADO))  # noqa: E731
    cara = inclinar(rectangulo(*CARA, 69))
    dx, dy = M[:, :2] @ (-13, 33)
    cuerpo = cara
    for k in np.linspace(0, 1, 14):
        cuerpo = np.maximum(cuerpo, cv2.warpAffine(cara, np.float32([[1, 0, dx * k], [0, 1, dy * k]]), (LADO, LADO)))
    separar(lamina, cuerpo)
    lamina.grabar(np.full_like(XX, 0.3), cuerpo, 9, 0, 6)
    lamina.poner(cv2.dilate(cara, np.ones((9, 9))) * cuerpo, TINTA)
    lamina.grabar(np.clip(1.05 - (XX - XX[cara > 0.5].min()) / 1600, 0, 1), cara, 10, 0, 8)
    return cuerpo, inclinar


def ofertas():
    """La lista que muestra el teléfono, de frente."""
    img = np.zeros((LADO, LADO, 3), np.float32)
    img[:] = HUESO
    cv2.rectangle(img, (100, 100), (628, 244), COBALTO_PLACA, -1)
    for y, cargo, empresa in ((274, 225, 165), (442, 285, 135), (610, 195, 210), (778, 262, 150), (946, 240, 180), (1114, 225, 135)):
        cv2.rectangle(img, (151, y), (577, y + 141), PAPEL, -1)
        cv2.rectangle(img, (178, y + 30), (178 + cargo, y + 58), TINTA, -1)
        cv2.rectangle(img, (178, y + 87), (178 + empresa, y + 103), TINTA, -1)
        cv2.rectangle(img, (472, y + 42), (550, y + 102), GRIS if y == 610 else COBALTO_PLACA, -1)
    return img


def encender(k, x0, y0, x1, y1):
    """Lo que ya se encendió de una pantalla en el cuadro `k`, de 0 a 5: baja en diagonal, por escalones."""
    franja = np.floor((YY - y0) / (y1 - y0) * 18) / 18
    return ((XX - x0) / (x1 - x0) < np.clip(k / 5 * 1.9 - franja * 0.9, 0, 1)).astype(np.float32)
