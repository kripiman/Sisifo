# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.2.*", "numba==0.62.*", "opencv-python-headless==4.12.0.88", "pillow==11.*"]
# ///
"""Máscaras de la escena para la interfaz. Uso: `uv run interfaz.py`, después de `escena.py`.

La opacidad es la tinta; el color lo pone el CSS. Claro y oscuro llevan líneas distintas:
teñir un solo juego daría un negativo fotográfico.
"""

from pathlib import Path

import cv2
import numpy as np
from PIL import Image

from escena import ALTO, ANCHO, HUESO, SALIDA, TINTA, corbata

DESTINO = Path(__file__).resolve().parents[2] / "web/src/lib/assets"
# Sin el cielo vacío. La ladera sale cortada a la derecha y abajo: ahí se apoya en un borde.
X0, Y0, X1, Y1 = 60, 330, ANCHO, 2560
LADO = 960


def opacidad(nombre, papel, tinta):
    img = cv2.imread(str(SALIDA / nombre)).astype(np.float32)
    eje = np.array(tinta, np.float32) - np.array(papel, np.float32)
    return np.clip((img - np.array(papel, np.float32)) @ eje / (eje @ eje), 0, 1)


def guardar(m, nombre):
    m = m[Y0:Y1, X0:X1]
    alto = round(LADO * m.shape[0] / m.shape[1])
    m = cv2.resize(m, (LADO, alto), interpolation=cv2.INTER_AREA)
    # 8 niveles: el borde queda suave y el archivo pesa la mitad.
    a = np.round(np.clip(m, 0, 1) * 7) * (255 / 7)
    rgba = np.zeros((*a.shape, 4), np.uint8)
    rgba[..., 3] = np.round(a)
    Image.fromarray(rgba).save(DESTINO / nombre, lossless=True, quality=100, method=6)
    print(nombre, rgba.shape[1::-1], (DESTINO / nombre).stat().st_size // 1024, "KB")


def main():
    silueta, franjas = corbata()
    assert silueta.shape == (ALTO, ANCHO)
    for tema, papel, tinta in (("claro", HUESO, TINTA), ("oscuro", TINTA, HUESO)):
        guardar(opacidad(f"escena-{tema.replace('claro', 'hueso').replace('oscuro', 'negro')}.png", papel, tinta) * (1 - silueta), f"sisifo-{tema}.webp")
    guardar(silueta * (1 - franjas), "sisifo-corbata.webp")


if __name__ == "__main__":
    main()
