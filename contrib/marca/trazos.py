"""Lo que comparten las láminas de la app: sacar la tinta de un grabado antiguo, trazar y recortar."""

import json
from dataclasses import dataclass, field
from pathlib import Path

import cv2
import numpy as np

from busto import LADO
from dedos import borrosa
from escena import TINTA
from lamina import PAPEL, Lamina

AQUI = Path(__file__).resolve().parent
CONTORNOS = json.loads((AQUI / "contornos.json").read_text())


@dataclass
class Pieza:
    """Una capa de la lámina. Si `cuadros` es una lista, es una tira que solo se ve durante la animación.

    `mueve` dice cómo llega a su lugar, en píxeles del lienzo y grados del reloj: `gesto`, `desde`, `medio`,
    `giro`, `escala`, `eje`, `pasos`, `dura` y `tras`. Los gestos están en `laminas.css`.
    """

    nombre: str
    cuadros: object
    mueve: dict = field(default_factory=dict)


def contorno(archivo, nombre):
    return np.array(CONTORNOS[archivo][nombre], float)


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


def suave(q, n=12):
    """Curva que pasa por todos los puntos."""
    q = np.vstack([q[0], q, q[-1]]).astype(float)
    t, tramos = np.linspace(0, 1, n, endpoint=False)[:, None], []
    for a, b, c, d in zip(q, q[1:], q[2:], q[3:]):
        tramos.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
    return np.vstack([*tramos, q[-1:]])


def lazo(q, n=6):
    """Como `suave`, con el último punto unido al primero."""
    q = np.asarray(q, float)
    return suave(np.vstack([q[-2:], q, q[:2]]), n)[2 * n : -n - 1]


def elipse(centro, radios, desde=0, hasta=360, giro=0, n=90):
    f, g = np.deg2rad(np.linspace(desde, hasta, n)), np.deg2rad(giro)
    q = np.c_[np.cos(f) * radios[0], np.sin(f) * radios[1]]
    return q @ np.array([[np.cos(g), np.sin(g)], [-np.sin(g), np.cos(g)]]) + centro


def mascara(alto_ancho, *llenos, huecos=()):
    m = np.zeros(alto_ancho, np.uint8)
    for q in llenos:
        cv2.fillPoly(m, [np.int32(np.round(q))], 1)
    for q in huecos:
        cv2.fillPoly(m, [np.int32(np.round(q))], 0)
    return m.astype(np.float32)


def llevar(tinta, silueta, M, corte=(0.2, 0.45)):
    """Amplía el grabado con su línea nítida: la tinta entre los dos cortes pasa de blanco a negro."""
    escala = np.sqrt(abs(np.linalg.det(M[:, :2])))
    a = borrosa(cv2.warpAffine(tinta, M, (LADO, LADO), flags=cv2.INTER_CUBIC), max(0.6, 0.8 * escala))
    a = np.clip((a - corte[0]) / (corte[1] - corte[0]), 0, 1)
    s = borrosa(cv2.warpAffine(silueta, M, (LADO, LADO)), max(1.2, 0.7 * escala))
    return a * a * (3 - 2 * a), np.clip((s - 0.5) * 3 + 0.5, 0, 1)


def estampa(tinta, silueta, M, corte, borde=9):
    """El grabado con sus líneas originales, recortado."""
    a, s = llevar(tinta, silueta, M, corte)
    lamina = Lamina(False)
    lamina.estampar(s, a, borde)
    return lamina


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


def copia(lamina):
    nueva = Lamina(lamina.oscura)
    nueva.rgb, nueva.alfa = lamina.rgb.copy(), lamina.alfa.copy()
    return nueva


def cambios(base, nueva):
    """Lo que `nueva` tiene distinto de `base`: el cuadro va encima de la imagen fija y no la repite."""
    resta = np.abs(nueva.rgb * nueva.alfa[..., None] - base.rgb * base.alfa[..., None]).max(-1)
    m = np.maximum(resta / 255, np.abs(nueva.alfa - base.alfa)) > 0.03
    # Con holgura: el borde suave de la imagen fija no debe asomar alrededor del cuadro.
    nueva.alfa = nueva.alfa * cv2.dilate(m.astype(np.uint8), np.ones((15, 15)))
    return nueva
