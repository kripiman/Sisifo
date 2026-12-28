"""Lo que comparten las láminas de la app: sacar la tinta de un catálogo, trazar y recortar. Lo usa `objetos.py`."""

from functools import cache
from io import BytesIO
from pathlib import Path

import cv2
import numpy as np
from fontTools.ttLib import TTFont
from PIL import Image, ImageDraw, ImageFont

from busto import LADO
from dedos import borrosa
from escena import TINTA
from lamina import PAPEL, Lamina

AQUI = Path(__file__).resolve().parent


def leer(archivo, canal=None):
    img = cv2.imread(str(AQUI / "fuentes" / archivo))
    return (cv2.cvtColor(img, cv2.COLOR_BGR2GRAY) if canal is None else img[..., canal]).astype(np.float32)


def tinta_de(archivo, canal=None, papel=31):
    """Oscuridad de 0 a 1 respecto del papel de alrededor, que viene amarillo o manchado."""
    gris = leer(archivo, canal)
    chico = cv2.resize(gris, None, fx=0.1, fy=0.1, interpolation=cv2.INTER_AREA)
    fondo = cv2.resize(cv2.GaussianBlur(cv2.dilate(chico, np.ones((papel, papel))), (0, 0), 5), gris.shape[::-1])
    return np.clip(1 - gris / np.maximum(fondo, 1), 0, 1)


def silueta_de(tinta, umbral=0.3, cierre=9):
    b = cv2.morphologyEx((tinta > umbral).astype(np.uint8), cv2.MORPH_CLOSE, np.ones((cierre, cierre)))
    contornos, _ = cv2.findContours(b, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_NONE)
    m = np.zeros_like(b)
    cv2.drawContours(m, [c for c in contornos if cv2.contourArea(c) > 0.02 * b.size], -1, 1, -1)
    return m.astype(np.float32)


def llevar(tinta, silueta, M, corte=(0.2, 0.45)):
    """Amplía el grabado con su línea nítida: la tinta entre los dos cortes pasa de blanco a negro."""
    escala = np.sqrt(abs(np.linalg.det(M[:, :2])))
    a = borrosa(cv2.warpAffine(tinta, M, (LADO, LADO), flags=cv2.INTER_CUBIC), max(0.6, 0.8 * escala))
    a = np.clip((a - corte[0]) / (corte[1] - corte[0]), 0, 1)
    s = borrosa(cv2.warpAffine(silueta, M, (LADO, LADO)), max(1.2, 0.7 * escala))
    return a * a * (3 - 2 * a), np.clip((s - 0.5) * 3 + 0.5, 0, 1)


def trazo(lamina, puntos, grosor, color=TINTA, m=None):
    """Línea por esos puntos. `grosor` puede ser una lista, uno por tramo. Toca solo su recuadro."""
    q = np.asarray(puntos, float)
    ancho = int(np.max(grosor)) + 4
    x0, y0 = np.maximum(np.floor(q.min(0)).astype(int) - ancho, 0)
    x1, y1 = np.minimum(np.ceil(q.max(0)).astype(int) + ancho, LADO)
    if x1 <= x0 or y1 <= y0:
        return
    lienzo = np.zeros((y1 - y0, x1 - x0), np.uint8)
    p = np.round((q - (x0, y0)) * 16).astype(np.int32)
    if np.ndim(grosor) == 0:
        cv2.polylines(lienzo, [p], False, 255, max(1, int(grosor)), cv2.LINE_AA, 4)
    else:
        for a, b, g in zip(p, p[1:], grosor):
            if g >= 1:
                cv2.line(lienzo, a.tolist(), b.tolist(), 255, int(g), cv2.LINE_AA, 4)
    zona = np.s_[y0:y1, x0:x1]
    v = lienzo.astype(np.float32) / 255 * (1 if m is None else m[zona])
    lamina.rgb[zona] += (np.array(color, np.float32) - lamina.rgb[zona]) * v[..., None]
    lamina.alfa[zona] = np.maximum(lamina.alfa[zona], v)


def punto(lamina, p, *capas):
    """Un remache o un tornillo: discos concéntricos, del más grande al más chico."""
    p = np.asarray(p, float)
    for grosor, color in capas:
        trazo(lamina, [p, p + 1], grosor, color)


def cana(lamina, puntos, grosor=20, luz=9, m=None):
    """Una varilla: canto de tinta y centro de papel."""
    trazo(lamina, puntos, grosor, TINTA, m)
    trazo(lamina, puntos, luz, PAPEL, m)


def cordon(lamina, puntos, grosor=64):
    """Cable forrado en tela, con la trenza en diagonal."""
    q = np.asarray(puntos, float)
    cana(lamina, q, grosor, grosor - 16)
    largo = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
    en = lambda s: np.array([np.interp(s, largo, q[:, i]) for i in (0, 1)])  # noqa: E731
    for s in np.arange(10, largo[-1] - 10, 24):
        rumbo = en(s + 6) - en(s)
        rumbo /= np.hypot(*rumbo)
        cruce = np.array([-rumbo[1], rumbo[0]]) * grosor * 0.36 + rumbo * 11
        trazo(lamina, [en(s) - cruce, en(s) + cruce], 9)


def curva(a, b, c, d, n=60):
    u = np.linspace(0, 1, n)[:, None]
    return (1 - u) ** 3 * a + 3 * u * (1 - u) ** 2 * b + 3 * u * u * (1 - u) * c + u**3 * d


def halo(lamina, grosor=9):
    """Borde claro de recorte: despega el dibujo del negro y del cobalto."""
    disco = cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (2 * grosor + 1,) * 2)
    m = np.clip(borrosa(cv2.dilate((lamina.alfa > 0.5).astype(np.uint8), disco).astype(np.float32), 1.4), 0, 1)
    a = lamina.alfa[..., None]
    lamina.rgb = lamina.rgb * a + np.array(PAPEL, np.float32) * (1 - a)
    lamina.alfa = np.maximum(lamina.alfa, m)
    return lamina


def girada(lamina, grados, centro):
    M = cv2.getRotationMatrix2D(centro, grados, 1)
    nueva = Lamina(lamina.oscura)
    nueva.rgb = cv2.warpAffine(lamina.rgb, M, (LADO, LADO), flags=cv2.INTER_CUBIC)
    nueva.alfa = np.clip(cv2.warpAffine(lamina.alfa, M, (LADO, LADO)), 0, 1)
    return nueva


def cambios(base, nueva):
    """Lo que `nueva` tiene distinto de `base`: el cuadro va encima de la imagen fija y no la repite."""
    resta = np.abs(nueva.rgb * nueva.alfa[..., None] - base.rgb * base.alfa[..., None]).max(-1)
    m = np.maximum(resta / 255, np.abs(nueva.alfa - base.alfa)) > 0.03
    # Con holgura: el borde suave de la imagen fija no debe asomar alrededor del cuadro.
    nueva.alfa = nueva.alfa * cv2.dilate(m.astype(np.uint8), np.ones((15, 15)))
    return nueva


@cache
def _letra():
    fuente, datos = TTFont(AQUI.parents[1] / "landing/letras/league-gothic-latin-wdth-normal.woff2"), BytesIO()
    fuente.flavor = None
    fuente.save(datos)
    return datos.getvalue()


class Pliego:
    """Una página plana, en blanco y negro, para llevarla después al lienzo."""

    def __init__(self, ancho, alto):
        self.img = Image.new("L", (ancho, alto))
        self.lapiz = ImageDraw.Draw(self.img)

    def texto(self, centro, palabras, alto, color=255):
        letra = ImageFont.truetype(BytesIO(_letra()), alto)
        self.lapiz.text(centro, palabras, color, letra, anchor="mm")
        return self

    def caja(self, x0, y0, x1, y1, color=255, **k):
        self.lapiz.rectangle((x0, y0, x1, y1), color, **k)

    def plano(self):
        return np.asarray(self.img, np.float32) / 255
