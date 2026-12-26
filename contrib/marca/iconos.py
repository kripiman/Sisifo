"""Lleva la marca al repo: favicon, iconos de la app, Android y portada.

Uso: `python3 iconos.py`, después de `escena.py` y `marca.py`. Requiere rsvg-convert, ImageMagick y tauri-cli.
"""

import re
import shutil
import subprocess
import tempfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parents[1]
VEC, APP = AQUI / "vectores", RAIZ / "crates/radar-app"
RES = APP / "gen/android/app/src/main/res"
DENSIDADES = {"mdpi": 1, "hdpi": 1.5, "xhdpi": 2, "xxhdpi": 3, "xxxhdpi": 4}


def correr(*orden, **k):
    subprocess.run([str(x) for x in orden], check=True, **k)


def png(nombre, lado, destino):
    correr("rsvg-convert", "-w", lado, "-h", lado, VEC / f"{nombre}.svg", "-o", destino)


def main():
    shutil.copy(VEC / "icono-negro.svg", APP / "app-icon.svg")
    shutil.copy(VEC / "icono-chico-negro.svg", RAIZ / "web/src/lib/assets/favicon.svg")
    for parte in ("letras", "tilde"):
        shutil.copy(VEC / f"interfaz-{parte}.svg", RAIZ / f"web/src/lib/assets/logotipo-{parte}.svg")
    correr("cargo", "tauri", "icon", "app-icon.svg", cwd=APP, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    # Hasta 32 px la figura no se lee: van bola y ladera.
    for archivo, lado in (("32x32", 32), ("Square30x30Logo", 30)):
        png("icono-chico-negro", lado, APP / f"icons/{archivo}.png")
    with tempfile.TemporaryDirectory() as t:
        capas = []
        for lado in (32, 16, 24, 48, 64, 256):
            capas.append(Path(t) / f"{lado}.png")
            png("icono-chico-negro" if lado <= 32 else "icono-negro", lado, capas[-1])
        correr("magick", *capas, APP / "icons/icon.ico")
        letra = Path(t) / "letra.png"
        correr("rsvg-convert", VEC / "portada-letra.svg", "-w", 443, "-h", 640, "-o", letra)
        portada = RAIZ / "docs/marca/portada.png"
        portada.parent.mkdir(exist_ok=True)
        lamina = ["(", AQUI / "salida/placa-negro.png", "-resize", "x640", "-gravity", "west", "-crop", "837x640+0+0", "+repage", ")"]
        correr("magick", letra, *lamina, "+append", "-strip", "+dither", "-colors", "200", portada)
    # `tauri icon` deja el fondo en blanco.
    fondo = RES / "values/ic_launcher_background.xml"
    fondo.write_text(re.sub(r"#[0-9A-Fa-f]{6}", "#0E0D0B", fondo.read_text()))
    for d, k in DENSIDADES.items():
        png("android-frente", round(108 * k), RES / f"mipmap-{d}/ic_launcher_foreground.png")
        png("icono-negro", round(48 * k), RES / f"mipmap-{d}/ic_launcher.png")
        png("android-redondo", round(48 * k), RES / f"mipmap-{d}/ic_launcher_round.png")
    for nombre in ("claro", "oscuro"):
        shutil.copy(VEC / f"logotipo-{nombre}.svg", RAIZ / "docs/marca")


if __name__ == "__main__":
    main()
