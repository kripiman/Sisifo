"""Las piezas de hoy, en color plano: celulares, tarjetas, el CV y las insignias. Las usan `pantallas.py` y `avisos.py`.

Cada una se dibuja en su propio plano, con el origen en su centro, y una matriz la lleva al lienzo.
"""

from functools import cache
from io import BytesIO

import cv2
import numpy as np
from fontTools.ttLib import TTFont
from PIL import Image, ImageDraw, ImageFont

from busto import LADO
from escena import COBALTO_PLACA, TINTA
from lamina import PAPEL, Lamina, forma
from recortes import matriz
from trazos import AQUI, elipse, halo, punto, trazo


def en(M, q):
    return np.asarray(q, float) @ M[:, :2].T + M[:, 2]


def plano(donde, grados=0, escala=1):
    return matriz(escala, grados, donde, (0, 0))


def escala_de(M):
    return float(np.sqrt(abs(np.linalg.det(M[:, :2]))))


def disco(centro, radio):
    return forma(elipse(centro, (radio, radio)))


def placa(lamina, M, x0, y0, x1, y1, r, color, borde=0):
    """Rectángulo de esquinas redondas."""
    esquinas = ((x1 - r, y1 - r, 0), (x0 + r, y1 - r, 90), (x0 + r, y0 + r, 180), (x1 - r, y0 + r, 270))
    m = forma(en(M, np.vstack([elipse((x, y), (r, r), a, a + 90, n=16) for x, y, a in esquinas])))
    lamina.poner(m, color)
    if borde:
        lamina.filo(m, TINTA, max(3, round(borde * escala_de(M))))
    return m


def renglon(lamina, M, x0, x1, y, grosor, color=TINTA, m=None):
    trazo(lamina, en(M, [(x0, y), (x1, y)]), grosor * escala_de(M), color, m)


@cache
def _letra():
    fuente, datos = TTFont(AQUI.parents[1] / "landing/letras/league-gothic-latin-wdth-normal.woff2"), BytesIO()
    fuente.flavor = None
    fuente.save(datos)
    return datos.getvalue()


def letras(lamina, M, palabras, donde, alto, color=TINTA):
    img = Image.new("L", (LADO, LADO))
    medio = LADO // 2
    ImageDraw.Draw(img).text((medio, medio), palabras, 255, ImageFont.truetype(BytesIO(_letra()), alto), anchor="mm")
    N = M.copy()
    N[:, 2] = en(M, [donde])[0] - M[:, :2] @ (medio, medio)
    lamina.poner(cv2.warpAffine(np.asarray(img, np.float32) / 255, N, (LADO, LADO)), color)


def persona(lamina, m, centro, radio, color=PAPEL):
    """La foto de perfil que falta."""
    x, y = centro
    lamina.poner(disco((x, y - radio * 0.28), radio * 0.4) * m, color)
    lamina.poner(forma(elipse((x, y + radio * 0.95), (radio * 0.78, radio * 0.74))) * m, color)


def curriculum(M, ancho, alto, titulo=None):
    lamina, x, y, a = Lamina(False), -ancho / 2, -alto / 2, ancho
    hoja = placa(lamina, M, x, y, -x, -y, 26, PAPEL)
    foto = placa(lamina, M, x + a * 0.09, y + a * 0.09, x + a * 0.44, y + a * 0.44, 20, COBALTO_PLACA)
    persona(lamina, foto, en(M, [(x + a * 0.265, y + a * 0.275)])[0], a * 0.175 * escala_de(M))
    lineas = [(0.09, 0.91, 0.58), (0.09, 0.84, 0.71), (0.09, 0.91, 0.84), (0.09, 0.6, 0.97), (0.09, 0.88, 1.1)]
    if titulo:
        letras(lamina, M, titulo, (x + a * 0.61, y + a * 0.26), round(a * 0.39))
    else:
        lineas += [(0.53, 0.91, 0.16), (0.53, 0.8, 0.3)]
    for desde, hasta, baja in lineas:
        if baja * a < alto - 20:
            renglon(lamina, M, x + desde * a, x + hasta * a, y + baja * a, a * 0.055)
    lamina.filo(hoja, TINTA, 14)
    return halo(lamina, 8)


def carpeta(M, ancho, arriba, abajo, lineas, r=34):
    """Una carpeta de computador, con su pestaña a la izquierda."""
    lamina, x, pestana = Lamina(False), ancho / 2, arriba + 0.26 * ancho / 2
    placa(lamina, M, -x, arriba, x * 0.05, 0, r, COBALTO_PLACA, 13)
    placa(lamina, M, -x, pestana, x, abajo, r, COBALTO_PLACA, 13)
    lamina.poner(forma(en(M, [(-x + 13, pestana + 11), (x * 0.05 - 13, pestana + 11), (x * 0.05 - 13, pestana + 54), (-x + 13, pestana + 54)])), COBALTO_PLACA)
    for i, largo in enumerate(lineas):
        renglon(lamina, M, -x * 0.7, -x * 0.7 + largo * ancho, pestana + 86 + 64 * i, 24, PAPEL)
    return halo(lamina, 8)


def sobre(M, ancho, alto):
    lamina, x, y = Lamina(False), ancho / 2, alto / 2
    placa(lamina, M, -x, -y, x, y, 20, PAPEL, 13)
    trazo(lamina, en(M, [(-x + 7, -y + 8), (0, alto * 0.09), (x - 7, -y + 8)]), 14)
    punto(lamina, en(M, [(0, alto * 0.095)])[0], (96, TINTA), (72, COBALTO_PLACA))
    return halo(lamina, 8)


def tarjeta(M, color=TINTA, marcada=False):
    """Un aviso de trabajo en la pantalla: logotipo y dos líneas."""
    lamina, x, y = Lamina(False), 330, 112
    fondo, lapiz = (color, PAPEL) if marcada else (PAPEL, TINTA)
    placa(lamina, M, -x, -y, x, y, 44, fondo, 14)
    placa(lamina, M, -x + 40, -y + 40, -x + 184, y - 40, 26, PAPEL if marcada else color)
    renglon(lamina, M, -x + 234, x - 60, -34, 30, lapiz)
    renglon(lamina, M, -x + 234, x - 180, 34, 22, lapiz)
    if marcada:
        trazo(lamina, en(M, [(-252, 4), (-226, 30), (-184, -28)]), 24, color)
    return halo(lamina)


def insignia(centro, radio, color=COBALTO_PLACA, borde=16):
    lamina = Lamina(False)
    m = disco(centro, radio)
    lamina.poner(m, color)
    lamina.filo(m, TINTA, borde)
    return halo(lamina, 10)


def globo(numero, centro, radio):
    """Cuántos avisos hay sin ver."""
    lamina = insignia(centro, radio)
    letras(lamina, plano((0, 0)), str(numero), (centro[0], centro[1] + radio * 0.06), round(radio * 1.45), PAPEL)
    return lamina


def visto(centro, radio):
    lamina = insignia(centro, radio, borde=14)
    trazo(lamina, np.array([(-0.46, 0.02), (-0.12, 0.36), (0.48, -0.32)]) * radio + centro, round(radio * 0.24), PAPEL)
    return lamina


def descarga(centro, radio):
    lamina, o = insignia(centro, radio), np.array(centro, float)
    for q, grosor in (((0, -105), (0, 43)), 38), (((-66, -20), (0, 46), (66, -20)), 38), (((-94, 60), (-94, 106), (94, 106), (94, 60)), 34):
        trazo(lamina, o + q, grosor, PAPEL)
    return lamina


def sin_red(centro, radio):
    lamina, c = insignia(centro, radio, PAPEL), np.array(centro, float)
    o = c + (0, 118)
    for r in (110, 200, 290):
        trazo(lamina, elipse(o, (r, r), -136, -44, n=30), 46)
    punto(lamina, o, (72, TINTA))
    for grosor, color in ((84, PAPEL), (44, COBALTO_PLACA)):
        trazo(lamina, [c - 190, c + 190], grosor, color)
    return lamina
