# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.2.*", "numba==0.62.*", "opencv-python-headless==4.12.0.88", "pillow==11.*"]
# ///
"""La bola grande y las hojas sueltas de la landing. Uso: `uv run hojas.py`, después de `bola.py`.

`bola.webp` calza con la de la interfaz: mismo recorte y mismo ángulo. `hojas.webp` es una tira.
"""

from pathlib import Path

import cv2
import numpy as np
from PIL import Image

from bola import hoja
from buril import achurar
from escena import HUESO, TINTA, leer

DESTINO = Path(__file__).resolve().parents[2] / "landing/arte"
LADO_BOLA = 1500
VARIANTES, ANCHO, ALTO, FINO = 6, 290, 400, 3


def mezclar(m, fondo=TINTA, tinta=HUESO):
    a, b = np.array(fondo, np.float32), np.array(tinta, np.float32)
    return (a + (b - a) * m[..., None])[..., ::-1]


def bola():
    luz, cuerpo = (cv2.resize(leer(f"bola-{n}"), (LADO_BOLA, LADO_BOLA), interpolation=cv2.INTER_AREA) for n in ("luz", "cuerpo"))
    rgba = np.dstack([mezclar(luz.astype(np.float32) / 255), cuerpo]).clip(0, 255).astype(np.uint8)
    Image.fromarray(rgba).save(DESTINO / "papeles.webp", quality=42, alpha_quality=60, method=6)


def arrugada(rng):
    """Una hoja plana con pliegues: cada triángulo recibe su propia luz."""
    an, al = ANCHO * FINO, ALTO * FINO
    pagina = cv2.resize(hoja(rng), (an, al), interpolation=cv2.INTER_CUBIC).clip(0, 1)
    nu, nv = 4, 5
    x, y = np.meshgrid(np.linspace(0, an, nu), np.linspace(0, al, nv))
    x[:, 1:-1] += rng.normal(0, an * 0.05, (nv, nu - 2))
    y[1:-1] += rng.normal(0, al * 0.035, (nv - 2, nu))
    luz, angulo = np.ones((al, an), np.float32), np.zeros((al, an), np.float32)
    zona, doblez = np.zeros((al, an), np.int32), np.zeros((al, an), np.uint8)
    for q in range(nv - 1):
        for w in range(nu - 1):
            for t in (((q, w), (q, w + 1), (q + 1, w)), ((q + 1, w + 1), (q + 1, w), (q, w + 1))):
                tri = np.round([(x[e], y[e]) for e in t]).astype(np.int32)
                n = int(zona.max()) + 1
                cv2.fillConvexPoly(zona, tri, n)
                cv2.fillConvexPoly(luz, tri, float(rng.uniform(0.5, 1.0)))
                cv2.fillConvexPoly(angulo, tri, float(rng.uniform(0, np.pi)))
                cv2.polylines(doblez, [tri], True, 255, 3, cv2.LINE_AA)
    sombra = np.clip((0.88 - luz) * 1.5, 0, 0.62)
    trama = achurar(sombra, np.ones((al, an), bool), angulo, 9.0, rng, 0.8, zona=zona)
    tinta = np.maximum.reduce([1 - pagina, trama, doblez.astype(np.float32) / 255 * 0.7])
    cv2.rectangle(tinta, (0, 0), (an - 1, al - 1), 1.0, 9)
    return cv2.resize(tinta, (ANCHO, ALTO), interpolation=cv2.INTER_AREA)


def main():
    bola()
    rng = np.random.default_rng(1655)
    tira = np.hstack([arrugada(rng) for _ in range(VARIANTES)])
    Image.fromarray(mezclar(tira, HUESO, TINTA).clip(0, 255).astype(np.uint8)).save(DESTINO / "hojas.webp", quality=60, method=6)
    for n in ("papeles", "hojas"):
        print(n, (DESTINO / f"{n}.webp").stat().st_size // 1024, "KB")


if __name__ == "__main__":
    main()
