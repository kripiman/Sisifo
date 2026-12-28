# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.2.*", "numba==0.62.*", "opencv-python-headless==4.12.0.88", "pillow==11.*"]
# ///
"""Sísifo como busto de mármol, con la corbata sobre los ojos. Uso: `uv run busto.py`.

Sale de la misma pintura que la figura de la marca. Escribe `rostro.webp` y `venda.webp` en
`landing/arte`: las puntas van aparte, en una tira de cuadros.
"""

from pathlib import Path

import cv2
import numpy as np
from PIL import Image

from buril import achurar
from escena import COBALTO_PLACA, HUESO, TINTA, cinta
from figura import CABEZA, CARA, ESCALA, OREJA, mechones, poligono, recortar

AQUI = Path(__file__).resolve().parent
DESTINO = AQUI.parents[1] / "landing/arte"
LADO, SALIDA = 2400, 1200
# La pintura gira 28° para enderezar la cabeza. Las medidas van en ese plano, de 900 de lado.
GIRO, FACTOR, CENTRO = np.deg2rad(28), 0.8318, (1200, 550)
X0, Y0, AREA = 14, 88, 660
K = LADO / AREA
PASO, PASO_CARA = 13, 9  # separación de las líneas
CUADROS = 8
CAJA = (14, 170, 400, 380)
# Dónde se corta la piedra: espalda, pecho y brazo.
CORTE = [(60, 90), (640, 90), (640, 420), (520, 505), (462, 566), (418, 552), (392, 600), (330, 640), (262, 640), (200, 590), (150, 500), (90, 440)]
ZOCALO = [(236, 640), (356, 640), (350, 662), (376, 690), (380, 706), (212, 706), (216, 690), (242, 662)]
PLINTO = [(176, 706), (416, 706), (416, 800), (176, 800)]
VENDA = [(366, 296, 34), (388, 318, 36), (420, 333, 38), (456, 340, 39), (492, 337, 38), (520, 327, 35), (538, 315, 32)]
PALA = [(368, 292, 22), (326, 256, 30), (270, 240, 40), (206, 252, 48), (140, 262, 54), (74, 238, 58)]
COLA = [(368, 300, 18), (330, 286, 23), (286, 292, 27), (240, 312, 29), (196, 318, 30)]
NUDO = [(382, 278), (386, 314), (360, 312), (356, 282)]


def a_lienzo(p):
    return (np.asarray(p, float) - [X0, Y0]) * K


def pix(p):
    return np.round(a_lienzo(p) * 16).astype(np.int32)


def llenar(puntos, suave=0):
    return poligono(a_lienzo(puntos), (LADO, LADO), suave).astype(np.float32) / 255


def matriz(escala=1):
    """De la pintura (ampliada `escala` veces) al lienzo."""
    c, s = np.cos(GIRO) * FACTOR, np.sin(GIRO) * FACTOR
    giro = np.array([[c, s], [-s, c]])
    corrido = np.array([450, 450]) - giro @ CENTRO - [X0, Y0]
    return np.hstack([giro * K / escala, corrido[:, None] * K])


def llevar(img, escala=1, modo=cv2.INTER_CUBIC):
    return cv2.warpAffine(img, matriz(escala), (LADO, LADO), flags=modo)


def tramar(luz, dentro, paso=PASO, relieve=95):
    """Líneas que se curvan con el volumen; el grosor de cada una es la luz."""
    yy, xx = np.mgrid[0:LADO, 0:LADO].astype(np.float32)
    # La luz se promedia solo dentro de la piedra: en el borde las líneas no se disparan.
    m = (dentro > 0.5).astype(np.float32)
    volumen = relieve * cv2.GaussianBlur(luz * m, (0, 0), 24) / np.maximum(cv2.GaussianBlur(m, (0, 0), 24), 0.02)
    fase = (yy - 0.12 * xx + volumen) / paso
    dy, dx = np.gradient(fase)
    lejos = np.abs(fase - np.round(fase)) / np.maximum(np.hypot(dx, dy), 1e-3)
    grosor = paso * (0.05 + 0.87 * luz**1.15) / 2
    return np.clip(grosor - lejos + 0.5, 0, 1) * (grosor > 0.6) * dentro


def esculpir():
    pintura = cv2.imread(str(AQUI / "fuentes/ribera-sisifo-prado.jpg"))
    forma = pintura.shape[:2]
    grande = (forma[1] * ESCALA, forma[0] * ESCALA)
    figura = llevar(recortar(pintura)).astype(np.float32) / 255
    piedra = figura * llenar(CORTE, 2)
    dentro = piedra > 0.5

    gris = llevar(cv2.bilateralFilter(cv2.cvtColor(pintura, cv2.COLOR_BGR2GRAY), 7, 18, 5)).astype(np.float32) / 255
    cabeza = llevar(poligono(CABEZA, forma)).astype(np.float32) / 255
    cara = np.maximum(llevar(poligono(CARA, forma, 2)), llevar(poligono(OREJA, forma, 1))).astype(np.float32) / 255
    bajo, alto = np.percentile(gris[dentro], [2, 98])
    luz = np.clip((gris - bajo) / (alto - bajo), 0, 1).astype(np.float32) ** 0.85
    # En la pintura la cara está en penumbra: se aclara por partes hasta ver nariz, bigote y barba.
    parejo = cv2.createCLAHE(5.0, (12, 12)).apply((np.clip(luz**0.6, 0, 1) * 255).astype(np.uint8)).astype(np.float32) / 255
    en_cara = cv2.GaussianBlur(cabeza, (0, 0), 12)
    luz = luz * (1 - en_cara) + parejo * en_cara
    for sigma, fuerza in ((80, 0.6), (18, 0.9), (4, 0.7)):
        luz = np.clip(luz + fuerza * (luz - cv2.GaussianBlur(luz, (0, 0), sigma)), 0, 1)
    pelo = cabeza * (1 - cv2.GaussianBlur(cara, (0, 0), 4)) * piedra * (cv2.GaussianBlur(luz, (0, 0), 9) < 0.62)

    en_cara = en_cara > 0.5
    # Borde del pelo irregular: rizos y no casco.
    rng = np.random.default_rng(1655)
    onda = cv2.GaussianBlur(rng.standard_normal(luz.shape).astype(np.float32), (0, 0), 15)
    onda *= 17 / onda.std()
    yy, xx = np.mgrid[0:LADO, 0:LADO].astype(np.float32)
    adentro = cv2.erode(dentro.astype(np.uint8), np.ones((27, 27), np.uint8))
    rizado = cv2.remap(adentro, xx + onda, yy + np.roll(onda, 300, 1), cv2.INTER_NEAREST) > 0
    en_pelo = cv2.dilate((pelo > 0.5).astype(np.uint8), np.ones((31, 31), np.uint8)) > 0
    piedra = np.where(en_pelo & ~rizado, 0, piedra)
    pelo, dentro = pelo * (piedra > 0.5), piedra > 0.5

    trazo = tramar(luz, piedra * (1 - pelo) * ~en_cara)
    trazo = np.maximum(trazo, tramar(luz, piedra * (1 - pelo) * en_cara, PASO_CARA, 60))
    angulo, rizo = mechones((grande[1], grande[0]), rng)
    angulo = llevar(angulo.astype(np.float32), ESCALA, cv2.INTER_NEAREST) - GIRO
    rizo = llevar(rizo.astype(np.float32), ESCALA)
    trazo = np.maximum(trazo, achurar(0.16 + 0.95 * rizo, pelo > 0.5, angulo, 11, rng, 0.92))

    borde = cv2.morphologyEx(dentro.astype(np.uint8), cv2.MORPH_GRADIENT, np.ones((3, 3), np.uint8))
    borde[en_pelo] = 0
    return np.maximum(trazo, np.clip(cv2.GaussianBlur(borde.astype(np.float32), (0, 0), 1.4) * 2.2, 0, 1)), piedra


def base():
    """Zócalo y plinto: la luz viene de la izquierda, como en la figura."""
    xx = np.mgrid[0:LADO, 0:LADO][1].astype(np.float32) / K + X0
    trazo, cuerpo = np.zeros((LADO, LADO), np.float32), np.zeros((LADO, LADO), np.float32)
    for puntos, x0, x1, caida in ((ZOCALO, 212, 380, 1.0), (PLINTO, 176, 416, 0.55)):
        m = llenar(puntos)
        luz = np.clip(0.92 - caida * np.clip((xx - x0) / (x1 - x0) - 0.18, 0, 1), 0.08, 1)
        trazo = np.where(m > 0.5, tramar(luz, m), trazo)
        filo = np.zeros((LADO, LADO), np.uint8)
        cv2.polylines(filo, [pix(puntos)], True, 255, 5, cv2.LINE_AA, 4)
        trazo, cuerpo = np.maximum(trazo, filo.astype(np.float32) / 255), np.maximum(cuerpo, m)
    return trazo, cuerpo


def tela(formas):
    """Silueta y líneas de hueso de cada pieza; la última tapa a las anteriores."""
    sil, pli = np.zeros((LADO, LADO), np.uint8), np.zeros((LADO, LADO), np.uint8)
    for puntos, punta, franjas in formas:
        if franjas is None:
            poli = np.array(puntos, float)
        else:
            q, _, n, poli = cinta(puntos, punta)
        cv2.fillPoly(pli, [pix(poli)], 0, cv2.LINE_AA, 4)
        cv2.fillPoly(sil, [pix(poli)], 255, cv2.LINE_AA, 4)
        for j in range(*franjas) if franjas else ():
            i = min(j + 26, 399)
            a, b = q[j, :2] + n[j] * q[j, 2] * 0.47, q[i, :2] - n[i] * q[i, 2] * 0.47
            cv2.line(pli, pix(a), pix(b), 255, 11, cv2.LINE_AA, 4)
        cv2.polylines(pli, [pix(poli)], True, 255, 8, cv2.LINE_AA, 4)
    return sil.astype(np.float32) / 255, pli.astype(np.float32) / 255


def ondear(puntos, amplitud, k):
    n, fase = len(puntos) - 1, 2 * np.pi * k / CUADROS
    return [(x, y + amplitud * (i / n) ** 1.3 * np.sin(fase - 1.2 * i), w) for i, (x, y, w) in enumerate(puntos)]


def pintar(img, m, color):
    img += (np.array(color, np.float32) - img) * m[..., None]


def main():
    lienzo = np.empty((LADO, LADO, 3), np.float32)
    lienzo[:] = TINTA
    for trazo, cuerpo in (base(), esculpir()):
        pintar(lienzo, np.clip(cv2.GaussianBlur(cuerpo, (0, 0), 5) * 1.6, 0, 1), TINTA)
        pintar(lienzo, trazo, HUESO)
    sil, pli = tela([(VENDA, 0, (24, 390, 46))])
    pintar(lienzo, np.clip(cv2.GaussianBlur(sil, (0, 0), 6) * 1.8, 0, 1), TINTA)
    pintar(lienzo, sil, COBALTO_PLACA)
    pintar(lienzo, pli, HUESO)
    chico = cv2.resize(lienzo, (SALIDA, SALIDA), interpolation=cv2.INTER_AREA)
    Image.fromarray(np.clip(chico, 0, 255).astype(np.uint8)[..., ::-1]).save(DESTINO / "rostro.webp", quality=50, method=6)

    f = SALIDA / LADO
    x0, y0 = np.round(a_lienzo(CAJA[:2]) * f).astype(int)
    x1, y1 = np.round(a_lienzo(CAJA[2:]) * f).astype(int)
    tira = []
    for k in range(CUADROS):
        piezas = [(ondear(COLA, 12, k), 16, ()), (ondear(PALA, 17, k), 30, (60, 395, 40)), (NUDO, 0, None)]
        capas = [cv2.resize(m, (SALIDA, SALIDA), interpolation=cv2.INTER_AREA)[y0:y1, x0:x1] for m in tela(piezas)]
        color = np.empty((*capas[0].shape, 3), np.float32)
        color[:] = COBALTO_PLACA
        pintar(color, capas[1], HUESO)
        alfa = np.round(np.maximum(*capas) * 7) * (255 / 7)
        tira.append(np.dstack([np.round(color[..., ::-1] / 8) * 8 * (alfa > 0)[..., None], alfa]))
    tira = np.clip(np.vstack(tira), 0, 255).astype(np.uint8)
    Image.fromarray(tira).save(DESTINO / "venda.webp", lossless=True, quality=100, method=6)
    print("puntas:", {"x": int(x0), "y": int(y0), "ancho": int(x1 - x0), "alto": int(y1 - y0)})
    for n in ("rostro", "venda"):
        print(n, (DESTINO / f"{n}.webp").stat().st_size // 1024, "KB")


if __name__ == "__main__":
    main()
