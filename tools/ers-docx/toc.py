"""Calcula la página de cada título a partir del PDF de la pasada 1.

Uso: python3 toc.py <pasada1.pdf> <titulos.json> <toc.json>
"""
import json
import re
import subprocess
import sys

pdf, titulos_path, salida = sys.argv[1:4]
texto = subprocess.run(["pdftotext", "-layout", pdf, "-"], check=True, capture_output=True, text=True).stdout
paginas = [re.sub(r"\s+", " ", p) for p in texto.split("\f")]
titulos = json.load(open(titulos_path, encoding="utf-8"))

# El cuerpo empieza en la página donde aparece el primer título fuera del índice.
inicio = next(i for i, p in enumerate(paginas) if "Tabla de Contenidos" in p) + 1
pagina = inicio
toc = []
for t in titulos:
    clave = re.sub(r"\s+", " ", t["title"])
    while pagina < len(paginas) and not re.search(rf"(^| ){re.escape(clave)}( |$)", paginas[pagina]):
        pagina += 1
    if pagina == len(paginas):
        sys.exit(f"no encontré el título «{t['title']}» en el PDF")
    toc.append({**t, "page": pagina + 1})

json.dump(toc, open(salida, "w", encoding="utf-8"), ensure_ascii=False)
print(f"{len(toc)} títulos, último en la página {toc[-1]['page']}")
