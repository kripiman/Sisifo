"""El papelero de «Filtradas»: mimbre, con la forma de uno del catálogo de Whiteley de 1885, y el aviso que cae."""

import cv2
import numpy as np

from dedos import borrosa
from escena import COBALTO_PLACA, TINTA
from lamina import PAPEL, XX, YY, Lamina, forma
from trazos import Pliego, cana, halo, trazo

FRENTE, ATRAS = np.linspace(0, np.pi, 90), np.linspace(np.pi, 2 * np.pi, 90)


def aro(giro, bajo):
    """Un punto del canasto: `giro` da la vuelta (de 0 a pi es el frente) y `bajo` va de la boca al pie."""
    return np.array([1200 + (760 - 300 * bajo) * np.cos(giro), 1130 + 1020 * bajo + (190 - 85 * bajo) * np.sin(giro)])


def trenzar(lamina, giros):
    """Dos cordones que se cruzan alrededor de la boca."""
    for fase in (0, np.pi):
        for desde in giros:
            pasos = np.linspace(desde, desde + np.pi / 14, 8)
            cana(lamina, [aro(t, 0.055) + (0, 44 * np.cos((t - desde) * 14 + fase)) for t in pasos], 44, 24)


def mimbre():
    """La pared de adelante."""
    lamina, pared = Lamina(False), forma([aro(t, 0) for t in FRENTE] + [aro(t, 1) for t in FRENTE[::-1]])
    luz = np.clip(0.98 - np.clip((XX - 1090) / 620, 0, 1) ** 1.3 * 0.75 - np.clip((760 - XX) / 500, 0, 1) * 0.3, 0, 1)
    lamina.grabar(luz, pared, 13, 0, 9)
    for desde, hasta, varas, cruce in ((0.17, 0.42, 34, 0), (0.42, 0.72, 26, 2), (0.72, 0.93, 26, 0)):
        giros = np.linspace(0, np.pi, varas)
        for i, t in enumerate(giros):
            for d in (-cruce, cruce) if cruce else (0,):
                if 0 <= i + d < varas:
                    cana(lamina, [aro(t + (giros[i + d] - t) * u, desde + (hasta - desde) * u) for u in np.linspace(0, 1, 9)], 24, 11, pared)
    for bajo, g in ((0.17, 34), (0.42, 34), (0.72, 34), (0.93, 34), (0.985, 40)):
        cana(lamina, [aro(t, bajo) for t in FRENTE], g, g - 16)
    return lamina


def aviso(centro=(1130, 960), grados=-14, escala=0.86, comba=70):
    """Una hoja combada, con título, un bloque cobalto y pliegues."""
    ancho, alto = 870, 1200
    hoja = Pliego(ancho, alto).texto((435, 200), "SE BUSCA", 300)
    hoja.caja(70, 60, 800, 72)
    hoja.caja(70, 340, 800, 352)
    for i, largo in enumerate((730, 690, 730, 560, 0, 730, 700, 420)):
        if largo:
            hoja.caja(70, 640 + i * 62, 70 + largo, 662 + i * 62)
    raya = lambda q, g: hoja.lapiz.line(q, 255, g)  # noqa: E731
    raya([(0, 500), (330, 620), (870, 430)], 5)
    raya([(330, 620), (250, 1200)], 5)
    raya([(330, 620), (560, 0)], 4)
    for x in range(0, 230, 16):  # la sombra del pliegue
        raya([(330 + x, 620 - int(x * 0.35)), (437 + int(x * 0.93), 395 + int(x * 0.2))], 4)
    r = np.deg2rad(grados)
    dx, dy = XX - centro[0], YY - centro[1]
    y = (dy * np.cos(r) - dx * np.sin(r)) / escala + alto / 2
    x = (dx * np.cos(r) + dy * np.sin(r)) / escala + ancho / 2 + comba * np.sin(np.pi * np.clip(y / alto, 0, 1))
    tinta = np.clip(cv2.remap(hoja.plano(), x.astype(np.float32), y.astype(np.float32), cv2.INTER_CUBIC, borderValue=0), 0, 1)
    m = borrosa(((x > 0) & (x < ancho) & (y > 0) & (y < alto)).astype(np.float32), 1.2)
    bloque = ((x > ancho * 0.08) & (x < ancho * 0.92) & (y > alto * 0.33) & (y < alto * 0.49)).astype(np.float32)
    lamina = Lamina(False)
    lamina.poner(m, PAPEL)
    lamina.poner(tinta * m, TINTA)
    lamina.poner(bloque * m * (1 - tinta), COBALTO_PLACA)
    lamina.filo(m, TINTA, 10)
    return lamina


def papelero():
    canasto, boca = Lamina(False), forma([aro(t, 0) for t in (*FRENTE, *ATRAS)])
    canasto.poner(boca, TINTA)
    for t in np.linspace(np.pi, 2 * np.pi, 30)[1:-1]:
        trazo(canasto, [aro(t, 0), aro(t, 0.45)], 9, PAPEL, boca)
    vueltas = np.linspace(0, 2 * np.pi, 28, endpoint=False)
    trenzar(canasto, vueltas[14:])
    frente = mimbre()
    trenzar(frente, vueltas[:14])
    canasto.pegar(frente)
    yield "canasto", [halo(canasto)]
    yield "hoja", [halo(aviso())]
    # El mismo mimbre otra vez, solo donde tapa la hoja: así entra de verdad al canasto.
    frente.alfa *= (YY < 1600) * (np.abs(XX - 1180) < 620)
    yield "frente", [frente]
