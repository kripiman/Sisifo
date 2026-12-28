"""El buzón de «Nuevas». La forma es la de un catálogo de Sears de 1911; el metal lo rayan estas líneas."""

import cv2
import numpy as np

from busto import LADO
from dedos import borrosa
from escena import COBALTO_PLACA, TINTA
from lamina import PAPEL, Lamina, forma
from trazos import Pliego, cambios, halo, punto, trazo

DERECHA, FONDO, ESQUINA = np.array([350, 60.0]), np.array([858, -255.0]), np.array([125, 1110.0])
MEDIO = ESQUINA + DERECHA / 2
RECTO, ALTO = 440, 628
CONTORNO = np.linspace(0, 1, 120)


def al_lienzo(p):
    return np.asarray(p, float) * 1.42 + (500, 240)


def perfil(s):
    """Medio cañón: 0 es abajo a la derecha, 1 abajo a la izquierda. Devuelve lado (-1 a 1) y altura."""
    if s < 0.3:
        return 1, RECTO * s / 0.3
    if s > 0.7:
        return -1, RECTO * (1 - s) / 0.3
    f = (s - 0.3) / 0.4 * np.pi
    return np.cos(f), RECTO + (ALTO - RECTO) * np.sin(f)


def arco(s, hondo, encoge=1.0):
    """Un punto del cañón: `hondo` va de la boca (0) al fondo (1)."""
    lado, altura = perfil(s)
    centro = MEDIO + FONDO * hondo - (0, (1 - encoge) * 220)
    return al_lienzo(centro + (DERECHA / 2 * lado - (0, altura)) * (1 - 0.24 * hondo) * encoge)


def canon():
    lamina = Lamina(False)
    borde = np.float32([arco(s, h) for h in (0, 1) for s in CONTORNO])
    m = forma(cv2.convexHull(borde)[:, 0])
    lamina.poner(m, PAPEL)
    # Las líneas corren a lo largo del metal y engordan con la sombra.
    for s in np.linspace(0, 0.62, 62):
        luz = 0.28 + 0.5 * np.exp(-(((s - 0.40) / 0.07) ** 2)) + 0.3 * np.exp(-(((s - 0.17) / 0.05) ** 2)) - 0.25 * (s > 0.5)
        hondos = np.linspace(0.02, 1, 24)
        trazo(lamina, [arco(s, h) for h in hondos], [max(2, 17 * (1 - luz) * (1 - 0.25 * h) + 1.6 * np.sin(h * 23 + s * 40)) for h in hondos[:-1]], TINTA, m)
    trazo(lamina, [arco(s, 1) for s in CONTORNO[:78]], 30)
    trazo(lamina, [arco(s, 0.965) for s in CONTORNO[:78]], 9, TINTA, m)
    lamina.filo(m, TINTA, 13)
    for h in (0.1, 0.36, 0.62, 0.88):
        punto(lamina, arco(0.035, h), (22, TINTA))
    numero = Pliego(700, 500).texto((350, 250), "274", 430).plano()
    esquinas = [arco(0.285, 0.43), arco(0.285, 0.86), arco(0.055, 0.86), arco(0.055, 0.43)]
    H = cv2.getPerspectiveTransform(np.float32([[60, 40], [640, 40], [640, 460], [60, 460]]), np.float32(esquinas))
    numero = cv2.warpPerspective(numero, H, (LADO, LADO))
    lamina.poner(borrosa(cv2.dilate(numero, np.ones((27, 27))), 2), PAPEL)
    lamina.poner(numero, TINTA)
    boca, hueco = (forma([arco(s, 0, z) for s in CONTORNO]) for z in (1, 0.93))
    lamina.poner(boca, PAPEL)
    lamina.filo(boca, TINTA, 16)
    lamina.poner(hueco, TINTA)
    for s in np.linspace(0.60, 0.99, 22):
        trazo(lamina, [arco(s, h, 0.93) for h in np.linspace(0, 0.42, 10)], [7 - i for i in range(9)], PAPEL, hueco)
    return lamina


def poner_tapa(lamina, abre):
    """Gira sobre el borde de abajo: 0 cerrada, 1 caída. Por dentro el metal es más claro."""
    giro = np.deg2rad(104 * abre)
    arriba = np.array([0, -1.0]) * np.cos(giro) + np.array([-0.66, 0.20]) * np.sin(giro)
    dentro = np.clip(3 * abre, 0, 1)

    def canto(s, encoge=1.0):
        lado, altura = perfil(s)
        return al_lienzo(MEDIO + DERECHA / 2 * lado * encoge + arriba * (ALTO / 2 + (altura - ALTO / 2) * encoge))

    m = forma([canto(s) for s in CONTORNO])
    lamina.poner(m, PAPEL)
    for v in np.linspace(0.015, 0.985, 46):
        luz = (0.62 + 0.3 * np.sin(v * 5 + 1.2)) * (1 - dentro) + (0.74 + 0.14 * v) * dentro
        a, pasos = ESQUINA + arriba * ALTO * v, np.linspace(0, 1, 14)
        trazo(lamina, [al_lienzo(a + DERECHA * u) for u in pasos], [max(2, (15 - 6 * dentro) * (1 - luz) + (5 - 2 * dentro) * abs(u - 0.42)) for u in pasos[:-1]], TINTA, m)
    trazo(lamina, [canto(s, 0.9) for s in (*CONTORNO, 0)], 9)
    lamina.filo(m, TINTA, 15)
    eje = MEDIO + arriba * 545
    tirador = forma([al_lienzo(eje + DERECHA * x + arriba * y) for x, y in ((-0.10, -95), (0.10, -95), (0.075, 70), (-0.075, 70))])
    lamina.poner(tirador, PAPEL)
    lamina.filo(tirador, TINTA, 12)
    punto(lamina, al_lienzo(eje), (34, TINTA), (14, PAPEL))


def poner_bandera(lamina):
    pie = arco(0.30, 0.2)
    punta = pie - (0, 640)
    trazo(lamina, [pie, punta], 44)
    trazo(lamina, [pie, punta], 22, PAPEL)
    tela = forma([punta + (14, -8), punta + (330, -106), punta + (330, 104), punta + (14, 200)])
    lamina.poner(tela, COBALTO_PLACA)
    lamina.filo(tela, TINTA, 13)
    punto(lamina, pie, (76, TINTA), (48, PAPEL), (18, TINTA))


def buzon():
    vacio = canon()

    def con_tapa(abre):
        lamina = Lamina(False)
        lamina.pegar(vacio)
        poner_tapa(lamina, abre)
        poner_bandera(lamina)
        return halo(lamina)

    cerrado = con_tapa(0)
    yield "caja", [cerrado]
    yield "tapa", (cambios(cerrado, con_tapa(k)) for k in (1, 0.94, 0.78, 0.52, 0.26, 0.08))
