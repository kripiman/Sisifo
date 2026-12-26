# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.2.*", "numba==0.62.*", "opencv-python-headless==4.12.0.88", "pillow==11.*"]
# ///
"""Capas de la escena para la interfaz. Uso: `uv run interfaz.py`, después de `figura.py` y `bola.py`.

La opacidad es la tinta; el color y el movimiento los pone `web/src/lib/assets/sisifo.css`.
Claro y oscuro llevan líneas distintas: teñir un solo juego daría un negativo fotográfico.
"""

from concurrent.futures import ProcessPoolExecutor
from functools import partial
from pathlib import Path

import cv2
import numpy as np
from PIL import Image

import andar
from escena import ANCHO, BOLA, GIRO, RADIO_BOLA, SUELO, leer

DESTINO = Path(__file__).resolve().parents[2] / "web/src/lib/assets"
# Sin el cielo vacío. La ladera sale cortada a la derecha y abajo: ahí se apoya en un borde.
X0, Y0, X1, Y1 = 60, 330, ANCHO, 2560
ESCALA = 960 / (X1 - X0)
HILOS = 4


def guardar(m, nombre, ancho, alto, niveles=7):
    m = cv2.resize(m.astype(np.float32), (ancho, alto), interpolation=cv2.INTER_AREA)
    # Pocos niveles: el borde queda suave y el archivo pesa la mitad.
    a = np.round(np.clip(m, 0, 1) * niveles) * (255 / niveles)
    rgba = np.zeros((*a.shape, 4), np.uint8)
    rgba[..., 3] = np.round(a)
    archivo = DESTINO / f"sisifo-{nombre}.webp"
    Image.fromarray(rgba).save(archivo, lossless=True, quality=100, method=6)
    print(archivo.name, (ancho, alto), archivo.stat().st_size // 1024, "KB")


def cuadro(k, capas):
    """El papel incluye la corbata, que tapa los trazos de la figura."""
    papel, luz, sombra = andar.figura(k, capas)
    silueta, tela = andar.corbata(k)
    lado = round((andar.CAJA[2] - andar.CAJA[0]) * ESCALA), round((andar.CAJA[3] - andar.CAJA[1]) * ESCALA)
    listo = lambda m: cv2.resize(m, lado, interpolation=cv2.INTER_AREA)  # noqa: E731
    return [listo(m) for m in (np.maximum(papel, silueta), sombra * (1 - silueta), luz * (1 - silueta), tela)]


def porcentajes(nombre, x0, y0, x1, y1):
    ancho, alto = X1 - X0, Y1 - Y0
    print(f"{nombre}: inset-inline-start {(x0 - X0) / ancho:.3%}; inset-block-start {(y0 - Y0) / alto:.3%}; "
          f"inline-size {(x1 - x0) / ancho:.3%}; block-size {(y1 - y0) / alto:.3%}")  # fmt: skip


def main():
    capas = andar.capas_figura()
    with ProcessPoolExecutor(HILOS) as grupo:
        # La tira parte en la pose del grabado: es la que queda sin movimiento.
        cuadros = grupo.map(partial(cuadro, capas=capas), [(k + 1) % andar.CUADROS for k in range(andar.CUADROS)])
        franja, contacto = grupo.submit(andar.ladera), grupo.submit(andar.contacto)
        for nombre, tira in zip(("paso-papel", "paso-claro", "paso-oscuro", "corbata"), zip(*cuadros)):
            m = np.hstack(tira)
            guardar(m, nombre, *m.shape[::-1], niveles=3 if nombre in ("paso-papel", "corbata") else 7)
        luz, sombra = franja.result()
        contacto = contacto.result()
    for nombre, m in (("ladera-claro", sombra), ("ladera-oscuro", luz)):
        guardar(m, nombre, round(m.shape[1] * ESCALA), round(m.shape[0] * ESCALA))

    lado = leer("bola-cuerpo").shape[0]
    radio = lado * RADIO_BOLA / 1500 / 2
    final = round(2 * radio * ESCALA)
    for nombre, capa in (("bola-papel", "cuerpo"), ("bola-claro", "sombra"), ("bola-oscuro", "luz")):
        guardar(leer(f"bola-{capa}") / 255, nombre, final, final, niveles=3 if capa == "cuerpo" else 7)

    # Volumen de la bola y sombra en el suelo: no giran ni corren, así que van juntas y encima.
    cx, cy = GIRO @ np.array([*BOLA, 1.0])
    x0, y0, x1, y1 = (round(v) for v in (cx - radio, cy - radio, cx + radio, cy + radio))
    f = RADIO_BOLA / 1500
    M = cv2.getRotationMatrix2D((lado / 2, lado / 2), 15, f)
    M[:, 2] += (x1 - x0) / 2 - lado / 2
    volumen = cv2.warpAffine(cv2.GaussianBlur(leer("bola-volumen"), (0, 0), 0.6), M, (x1 - x0, y1 - y0), flags=cv2.INTER_AREA) / 255
    guardar(np.maximum(volumen, contacto[y0:y1, x0:x1]), "sombra", final, final)

    porcentajes("paso", *andar.CAJA)
    porcentajes("bola y sombra", x0, y0, x1, y1)
    izquierda = GIRO @ np.array([(X0 - 60), SUELO - andar.MARGEN, 1.0])
    print("ladera: esquina", (izquierda - [X0, Y0]) / [X1 - X0, Y1 - Y0], "baldosa", andar.LARGO / (X1 - X0), "alto", (andar.HONDO + andar.MARGEN) / (Y1 - Y0))


if __name__ == "__main__":
    main()
