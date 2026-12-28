# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.2.*", "numba==0.62.*", "opencv-python-headless==4.12.0.88", "pillow==11.*", "fonttools[woff]==4.*"]
# ///
"""Las láminas de la app: pantallas vacías, avances, búsqueda y paneles. Uso: `uv run objetos.py [nombre]`.

Las dibujan `pantallas.py`, `avisos.py` y `estados_ia.py`; aquí se recortan y se guardan en `web/src/lib/assets/laminas`.
Lo que se ve sin animación es el último cuadro. Las piezas rígidas las mueve el CSS; las que cambian de forma
son una tira de cuadros, uno bajo otro, sin el último. Medidas y movimiento quedan en `medidas.json`, en
porcentaje de la lámina (`laminas.css` los lee como variables).
"""

import json
import re
import sys
from multiprocessing import Pool

import numpy as np
from PIL import Image

from avisos import candado, credencial, elefante, llamada, maquina, mensajero, paloma
from estados_ia import aerostato, anteojos, codice, llave, papelero, pintor, proyectil, puerta, sabueso, voceador
from lamina import Lamina
from pantallas import archivador, campana, embudo, lectora, lupa, reloj, tijeras
from trazos import AQUI

DESTINO = AQUI.parents[1] / "web/src/lib/assets/laminas"
# Las cajas van en múltiplos de REJA: así cada borde cae en un píxel entero de la salida.
# Una tira se ve cerca de un segundo, en movimiento: le basta con menos resolución. A los avisos y a la
# ayuda también, porque se ven en chico.
REJA, CALIDAD, FIJA, TIRA, CHICA = 50, 21, 0.4, 0.24, 0.26


PANTALLAS = (lectora, reloj, lupa, archivador, embudo, campana, tijeras)
AVISOS = (mensajero, llamada, paloma, credencial, candado, maquina, elefante)
ESTADOS = (anteojos, voceador, puerta, papelero)
BUSQUEDA = (sabueso, pintor, aerostato, llave, codice, proyectil)
LAMINAS = {f.__name__: f for f in (*PANTALLAS, *AVISOS, *ESTADOS, *BUSQUEDA)}


def guardar(lamina, pieza, caja, escala):
    """Recorta la pieza a lo que ocupa en todos sus cuadros y devuelve su lugar y su movimiento."""
    fija = isinstance(pieza.cuadros, Lamina)
    escala = escala if fija else TIRA
    chicos = [c.chica(escala=escala) for c in ([pieza.cuadros] if fija else pieza.cuadros)]
    ys, xs = np.nonzero(np.max([c[..., 3] for c in chicos], axis=0) > 8)
    paso = round(REJA * escala)
    x0, y0 = int(xs.min()) // paso, int(ys.min()) // paso
    x1, y1 = -(-(int(xs.max()) + 1) // paso), -(-(int(ys.max()) + 1) // paso)
    tira = np.vstack([c[y0 * paso : y1 * paso, x0 * paso : x1 * paso] for c in chicos])
    archivo = DESTINO / f"{lamina}-{pieza.nombre}.webp"
    Image.fromarray(tira).save(archivo, quality=CALIDAD, alpha_quality=30, method=6)
    ancho, alto = caja[2] - caja[0], caja[3] - caja[1]
    por = lambda v, de: round(float(100 * v / de), 3)  # noqa: E731
    medida = {"nombre": pieza.nombre, "cuadros": 0 if fija else len(chicos), "x": por(x0 * REJA - caja[0], ancho), "y": por(y0 * REJA - caja[1], alto)}
    medida |= {"ancho": por((x1 - x0) * REJA, ancho), "alto": por((y1 - y0) * REJA, alto)}
    mueve = dict(pieza.mueve)
    # El CSS mide los traslados en anchos de lámina (cqi) y el eje, en la propia pieza.
    for clave in ("desde", "medio"):
        if clave in mueve:
            mueve[clave] = [por(v, ancho) for v in mueve[clave]]
    if "eje" in mueve:
        x, y = mueve["eje"]
        mueve["eje"] = [por(x - x0 * REJA, (x1 - x0) * REJA), por(y - y0 * REJA, (y1 - y0) * REJA)]
    return medida | mueve, archivo.stat().st_size


def armar(nombre):
    lamina = LAMINAS[nombre]
    x0, y0, x1, y1 = lamina.caja
    escala = FIJA if lamina in PANTALLAS else CHICA
    piezas = [guardar(nombre, pieza, lamina.caja, escala) for pieza in lamina()]
    print(f"{nombre}: {sum(p for _, p in piezas) / 1024:.0f} KB {[(m['nombre'], p // 1024) for m, p in piezas]}", flush=True)
    return nombre, {"proporcion": round((x1 - x0) / (y1 - y0), 4), "piezas": [m for m, _ in piezas]}


def main():
    DESTINO.mkdir(parents=True, exist_ok=True)
    indice = DESTINO / "medidas.json"
    medidas = json.loads(indice.read_text()) if indice.exists() else {}
    with Pool(4) as procesos:
        medidas |= procesos.map(armar, sys.argv[1:] or LAMINAS, chunksize=1)
    texto = json.dumps({n: medidas[n] for n in LAMINAS if n in medidas}, indent="\t")
    # Los pares van en una línea, como los deja Prettier.
    indice.write_text(re.sub(r"\[\s+([-\d.]+),\s+([-\d.]+)\s+\]", r"[\1, \2]", texto) + "\n")


if __name__ == "__main__":
    main()
