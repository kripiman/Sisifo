"""Una lámina de la landing: color y opacidad, y cómo se graba o se estampa en ella. La usan `manos.py` y,
en la app, `objetos.py`."""

import cv2
import numpy as np

from busto import LADO, tramar
from escena import HUESO, TINTA

SALIDA, PASO = 1200, 13
# Como en `escena.py`, los colores van en azul, verde, rojo.
PAPEL = (0xEC, 0xF5, 0xFA)
GRIS = (0x88, 0x94, 0x9B)
YY, XX = np.mgrid[0:LADO, 0:LADO].astype(np.float32)


class Lamina:
    """Color y opacidad por separado: el fondo es el del afiche."""

    def __init__(self, oscura):
        self.oscura = oscura
        self.rgb = np.zeros((LADO, LADO, 3), np.float32)
        self.alfa = np.zeros((LADO, LADO), np.float32)

    def poner(self, m, color):
        self.rgb += (np.array(color, np.float32) - self.rgb) * m[..., None]
        self.alfa = np.maximum(self.alfa, m)

    def grabar(self, luz, m, paso=PASO, relieve=95, borde=6, papel=None):
        """Sobre cobalto la línea es la luz; sobre hueso, la sombra. Al revés daría un negativo."""
        fondo, linea = (TINTA, HUESO) if self.oscura else (papel or PAPEL, TINTA)
        self.poner(m, fondo)
        trazo = tramar(luz if self.oscura else np.clip(0.92 - luz, 0, 1), m, paso, relieve)
        self.poner(trazo * m, linea)
        self.filo(m, linea, borde)

    def estampar(self, m, tinta, borde=8):
        """Un grabado ya hecho: papel, su tinta y el contorno."""
        self.poner(m, PAPEL)
        self.poner(tinta * m, TINTA)
        self.filo(m, TINTA, borde)

    def pegar(self, capa, m=1):
        m = capa.alfa * m
        self.rgb += (capa.rgb - self.rgb) * m[..., None]
        self.alfa = np.maximum(self.alfa, m)

    def filo(self, m, color, grosor=6):
        dura = (m > 0.5).astype(np.uint8)
        borde = cv2.morphologyEx(dura, cv2.MORPH_GRADIENT, np.ones((grosor, grosor), np.uint8))
        self.poner(np.clip(cv2.GaussianBlur(borde.astype(np.float32), (0, 0), 1.2) * 1.3, 0, 1), color)

    def chica(self, caja=(0, 0, LADO, LADO), escala=SALIDA / LADO):
        x0, y0, x1, y1 = caja
        rgba = np.dstack([self.rgb[..., ::-1] * self.alfa[..., None], self.alfa * 255])[y0:y1, x0:x1]
        rgba = cv2.resize(rgba, None, fx=escala, fy=escala, interpolation=cv2.INTER_AREA)
        rgba[..., :3] /= np.maximum(rgba[..., 3:] / 255, 1e-3)
        return np.clip(rgba, 0, 255).astype(np.uint8)


def forma(puntos):
    m = np.zeros((LADO, LADO), np.uint8)
    cv2.fillPoly(m, [np.round(np.asarray(puntos, float) * 16).astype(np.int32)], 255, cv2.LINE_AA, 4)
    return m.astype(np.float32) / 255


def rectangulo(x0, y0, x1, y1, r=0):
    m = np.zeros((LADO, LADO), np.uint8)
    cv2.rectangle(m, (x0 + r, y0), (x1 - r, y1), 255, -1)
    cv2.rectangle(m, (x0, y0 + r), (x1, y1 - r), 255, -1)
    for x, y in ((x0 + r, y0 + r), (x1 - r, y0 + r), (x0 + r, y1 - r), (x1 - r, y1 - r)):
        cv2.circle(m, (x, y), r, 255, -1, cv2.LINE_AA)
    return m.astype(np.float32) / 255


def separar(lamina, m):
    """Un borde del color de fondo, para que no se pegue a lo que tiene detrás."""
    lamina.poner(np.clip(cv2.GaussianBlur(m, (0, 0), 7) * 1.7, 0, 1) * (lamina.alfa > 0.5), TINTA if lamina.oscura else PAPEL)
