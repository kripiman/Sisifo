# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.2.*", "opencv-python-headless==4.12.0.88", "shapely==2.1.*", "fonttools==4.60.*"]
# ///
"""Símbolo y logotipo en vectores. Uso: `uv run marca.py`, después de `figura.py`."""

import re
from pathlib import Path

import cv2
import numpy as np
from fontTools.misc.transform import Transform
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from shapely import affinity, minimum_bounding_circle
from shapely.geometry import LineString, Polygon, box
from shapely.ops import unary_union

AQUI = Path(__file__).parent
CAPAS, SALIDA = AQUI / "capas", AQUI / "vectores"
TINTA, HUESO, COBALTO, AZUL = "#0e0d0b", "#f0e8d6", "#1b42c4", "#3062e8"
PENDIENTE = 15
# Mismas medidas que `escena.py`, sin inclinar: el suelo es horizontal hasta el giro final.
FX, FY, SUELO = 180, 640, 2220
AIRE_ALTO = 400  # la mano lejana se sale de la lámina por arriba


def contorno(m, suave):
    """Máscara a polígono. Sin dedos ni rizos: a tamaño de icono son ruido."""
    m = cv2.GaussianBlur(m, (0, 0), suave)
    bordes, arbol = cv2.findContours((m > 118).astype(np.uint8), cv2.RETR_CCOMP, cv2.CHAIN_APPROX_NONE)
    partes, huecos = [], []
    for b, h in zip(bordes, arbol[0]):
        if cv2.contourArea(b) > 1500:
            (partes if h[3] < 0 else huecos).append(Polygon(b[:, 0] + [FX, FY - AIRE_ALTO]))
    return unary_union(partes).difference(unary_union(huecos)).buffer(0)


def silueta():
    """Cuerpo y brazo lejano por separado, en coordenadas de la escena."""
    leer = lambda p: cv2.resize(  # noqa: E731
        cv2.imread(str(CAPAS / f"{p}-cuerpo.png"), cv2.IMREAD_GRAYSCALE), None, fx=0.5, fy=0.5, interpolation=cv2.INTER_AREA
    )
    m = np.maximum.reduce([leer(p) for p in ("pierna-atras", "torso", "brazo", "pierna")])
    brazo = leer("brazo")
    brazo[:, :1330] = 0
    a, k = np.deg2rad(-8), 0.88
    L = np.array([[np.cos(a), -np.sin(a)], [np.sin(a), np.cos(a)]]) @ np.diag([k, -k])
    M = np.hstack([L, (np.array([1330, 420]) - L @ np.array([1310, 930]))[:, None]])
    M[1, 2] += AIRE_ALTO
    alto = (m.shape[0] + AIRE_ALTO, m.shape[1])
    lejos = cv2.warpAffine(brazo, M, alto[::-1], flags=cv2.INTER_AREA)
    return contorno(np.vstack([np.zeros((AIRE_ALTO, m.shape[1]), np.uint8), m]), 8), contorno(lejos, 8)


def bola(centro, radio, lados=17, semilla=4):
    """Papel arrugado: polígono irregular con dobleces y renglones de currículo."""
    rng = np.random.default_rng(semilla)
    a = np.linspace(0, 2 * np.pi, lados, endpoint=False) + rng.uniform(-0.09, 0.09, lados)
    r = radio * (1 + rng.uniform(-0.035, 0.035, lados))
    return Polygon(np.stack([centro[0] + r * np.cos(a), centro[1] + r * np.sin(a)], 1))


def en_bola(centro, radio, puntos):
    return [(centro[0] + x * radio, centro[1] + y * radio) for x, y in puntos]


def cinta(puntos, anchos, punta):
    p = np.array(puntos, float)
    t = np.linspace(0, len(p) - 1, 60)
    g = [np.polynomial.Polynomial.fit(range(len(p)), p[:, i], min(4, len(p) - 1))(t) for i in (0, 1)]
    q = np.stack(g, 1)
    d = np.gradient(q, axis=0)
    d /= np.linalg.norm(d, axis=1, keepdims=True)
    n = np.stack([-d[:, 1], d[:, 0]], 1) * np.interp(t, range(len(p)), anchos)[:, None] / 2
    return Polygon(np.vstack([q + n, [q[-1] + d[-1] * punta], (q - n)[::-1]])).buffer(0)


def trazo(geo, dec=1):
    partes = getattr(geo, "geoms", [geo])
    d = ""
    for p in partes:
        if p.is_empty or p.area < 12:
            continue
        for anillo in (p.exterior, *p.interiors):
            xy = np.round(np.array(anillo.coords)[:-1], dec)
            d += "M" + "L".join(f"{x:g} {y:g}" for x, y in xy) + "Z"
    return d


def simbolo():
    """Figura, bola, corbata y ladera ya inclinadas, en píxeles de la escena."""
    centro, radio = (FX + 2200, FY + 800), 780
    cuerpo, lejos = silueta()
    corbata = cinta(
        [(1150, 330), (1010, 218), (800, 236), (560, 150)], (60, 104, 140, 176), 100
    ).union(Polygon([(1192, 300), (1180, 372), (1118, 356), (1120, 280)]))
    corbata = affinity.translate(corbata, FX, FY)
    esfera = bola(centro, radio)
    aire = 34
    # El brazo lejano se corta antes del cráneo para que la cabeza se distinga.
    cuerpo = cuerpo.union(max(getattr(d := lejos.difference(cuerpo.buffer(aire)), "geoms", [d]), key=lambda g: g.area))
    # Dobleces y renglones, calados en la bola.
    calados = [LineString(en_bola(centro, radio, p)).buffer(w, cap_style="flat") for p, w in (
        ([(-0.42, -1.1), (-0.2, -0.42), (0.5, -0.62), (1.1, -0.5)], 17),
        ([(0.5, -0.62), (0.72, 0.18), (0.36, 1.1)], 17),
        ([(-0.2, -0.42), (-0.34, 0.42), (0.72, 0.18)], 17),
        ([(-0.34, 0.42), (-0.6, 1.1)], 17),
        ([(-0.02, -0.26), (0.36, -0.36)], 30),
        ([(-0.05, -0.06), (0.47, -0.19)], 30),
        ([(-0.09, 0.14), (0.3, 0.04)], 30),
    )]  # fmt: skip
    esfera = esfera.difference(unary_union([cuerpo.buffer(aire), corbata.buffer(aire), *calados]))
    cuerpo = cuerpo.difference(corbata.buffer(aire * 0.7))
    girar = lambda g: affinity.rotate(g, -PENDIENTE, origin=(1500, SUELO))  # noqa: E731
    ladera = box(-3000, SUELO + 6, 7000, SUELO + 6000)
    return {k: girar(g) for k, g in (("cuerpo", cuerpo), ("bola", esfera), ("corbata", corbata), ("ladera", ladera))}


def simbolo_chico():
    """Bajo 32 px: bola con tres renglones y ladera, en una rejilla de 16."""
    c, r = (8.6, 6.5), 4.9
    # Renglones en píxeles enteros: inclinados se empastan a 16 px.
    renglones = unary_union([box(6, 4, 10, 5), box(6, 6, 12, 7), box(6, 8, 9, 9)])
    papel = bola(c, r, 11, 9).difference(renglones)
    a = np.tan(np.deg2rad(20))
    y = lambda x: c[1] + r / np.cos(np.deg2rad(20)) + 0.75 - (x - c[0]) * a  # noqa: E731
    return {"bola": papel, "ladera": Polygon([(-1, y(-1)), (17, y(17)), (17, 17), (-1, 17)])}


def encajar(piezas, lado, margen, dx=0, dy=0):
    """Lleva figura, corbata y bola a un cuadrado; la ladera se corta en el borde."""
    x0, y0, x1, y1 = unary_union([piezas[k] for k in ("cuerpo", "corbata", "bola")]).bounds
    f = lado * (1 - 2 * margen) / max(x1 - x0, y1 - y0)
    tx, ty = lado / 2 - f * (x0 + x1) / 2 + dx, lado / 2 - f * (y0 + y1) / 2 + dy
    cabe = lambda g: affinity.affine_transform(g, [f, 0, 0, f, tx, ty])  # noqa: E731
    salida = {k: cabe(g).simplify(0.35 * lado / 1024) for k, g in piezas.items()}
    salida["ladera"] = salida["ladera"].intersection(box(0, 0, lado, lado))
    return salida


def svg(lado, dentro, alto=None):
    alto = alto or lado
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {lado:g} {alto:g}">{dentro}</svg>\n'


def forma(geo, color, dec=1):
    return f'<path fill="{color}" d="{trazo(geo, dec)}"/>'


def ficha(piezas, lado, fondo, papel, ladera, corbata, radio, dec=1):
    """Icono con fondo. El recorte redondeado va en la ladera, sin `clipPath`."""
    marco = box(radio, radio, lado - radio, lado - radio).buffer(radio, quad_segs=24) if radio else box(0, 0, lado, lado)
    cuerpo = forma(marco, fondo, dec) if radio else f'<path fill="{fondo}" d="M0 0H{lado}V{lado}H0Z"/>'
    cuerpo += forma(piezas["ladera"].intersection(marco), ladera, dec)
    cuerpo += "".join(forma(piezas[k].intersection(marco), papel, dec) for k in ("bola", "cuerpo") if k in piezas)
    if "corbata" in piezas:
        cuerpo += forma(piezas["corbata"], corbata, dec)
    return svg(lado, cuerpo)


class Letra:
    def __init__(self):
        self.f = TTFont(AQUI / "fuentes/IMFELLDoublePica-Regular.ttf")
        self.g, self.c = self.f.getGlyphSet(), self.f.getBestCmap()

    def caja(self, glifo, t):
        p = BoundsPen(self.g)
        self.g[glifo].draw(TransformPen(p, t))
        return p.bounds

    def trazo(self, glifo, t):
        p = SVGPathPen(self.g, ntos=lambda v: f"{v:.1f}".rstrip("0").rstrip("."))
        self.g[glifo].draw(TransformPen(p, t))
        return p.getCommands()

    def linea(self, texto, x, y, cuerpo):
        """Texto corrido a trazados. Devuelve el trazo y dónde termina."""
        k, d = cuerpo / self.f["head"].unitsPerEm, ""
        for ch in texto:
            g = self.c[ord(ch)]
            d += self.trazo(g, Transform(k, 0, 0, -k, x, y))
            x += self.g[g].width * k
        return d, x


# Letras del logotipo: glifo, escala y separación óptica con la anterior, en unidades de la fuente.
# La S baja de la línea y la «í» entra en su curva; el gancho de la «f» cubre la «o».
LOGO = [("S", 1.62, 0, 300), ("dotlessi", 1, -62, 0), ("s", 1, 34, 0), ("i", 1, 34, 0), ("f", 1, 18, 0), ("o", 1, -215, 0)]


def logotipo(letra):
    """Trazos en tinta y tilde aparte, con el origen en la esquina superior izquierda."""
    piezas, x = [], 0
    for glifo, k, sep, baja in LOGO:
        x0, _, x1, _ = letra.caja(glifo, Transform(k, 0, 0, -k))
        piezas.append((glifo, Transform(k, 0, 0, -k, x + sep - x0, baja)))
        if glifo == "dotlessi":
            tilde = x + sep + (x1 - x0) / 2
        x += sep + x1 - x0
    piezas.append(("acute", Transform(1.25, 0, 0, -1.25, 0, 0)))
    a = letra.caja("acute", piezas[-1][1])
    piezas[-1] = ("acute", Transform(1.25, 0, 0, -1.25, tilde - (a[0] + a[2]) / 2 + 40, 150))
    cajas = np.array([letra.caja(*p) for p in piezas])
    x0, y0, x1, y1 = cajas[:, 0].min(), cajas[:, 1].min(), cajas[:, 2].max(), cajas[:, 3].max()
    mover = Transform(1, 0, 0, 1, -x0, -y0)
    d = [letra.trazo(g, mover.transform(t)) for g, t in piezas]
    return "".join(d[:-1]), d[-1], x1 - x0, y1 - y0


def primer_plano(grande):
    """Android recorta el icono con la forma que elija el teléfono: todo cabe en el círculo de 66/108."""
    circulo = minimum_bounding_circle(unary_union([grande[k] for k in ("cuerpo", "corbata", "bola")]))
    x0, _, x1, _ = circulo.bounds
    f, c = 1024 * 66 / 108 / (x1 - x0), circulo.centroid
    piezas = {k: affinity.affine_transform(g, [f, 0, 0, f, 512 - f * c.x, 512 - f * c.y]).simplify(0.35) for k, g in grande.items()}
    piezas["ladera"] = piezas["ladera"].intersection(box(0, 0, 1024, 1024))
    return piezas


def portada(letra):
    """Columna de papel con el logotipo; la lámina va a su derecha (`iconos.py` las junta)."""
    d, t, w, _ = logotipo(letra)
    k = 340 / w
    lineas = ("Las ofertas de trabajo", "de varios portales chilenos,", "en una sola lista.")
    texto = "".join(letra.linea(x, 52, 420 + 38 * i, 30)[0] for i, x in enumerate(lineas))
    return svg(443, f'<path fill="{HUESO}" d="M0 0H443V640H0Z"/><g transform="translate(50 130) scale({k:.4f})">'
               f'<path fill="{TINTA}" d="{d}"/><path fill="{COBALTO}" d="{t}"/></g><path fill="{TINTA}" d="{texto}"/>', 640)  # fmt: skip


def main():
    SALIDA.mkdir(exist_ok=True)
    grande, chico, letra = simbolo(), simbolo_chico(), Letra()
    ic, movil = encajar(grande, 1024, 0.085, dy=-30), primer_plano(grande)
    guardar = lambda nombre, texto: (SALIDA / f"{nombre}.svg").write_text(texto)  # noqa: E731
    for nombre, col in (("negro", (TINTA, HUESO, AZUL, AZUL)), ("azul", (AZUL, HUESO, TINTA, TINTA))):
        guardar(f"icono-{nombre}", ficha(ic, 1024, *col, 150))
        guardar(f"icono-chico-{nombre}", ficha(chico, 16, *col, 2.2, 2))
    guardar("android-redondo", ficha(movil, 1024, TINTA, HUESO, AZUL, AZUL, 512))
    capas = (("ladera", AZUL), ("bola", HUESO), ("cuerpo", HUESO), ("corbata", AZUL))
    guardar("android-frente", svg(1024, "".join(forma(movil[k], c) for k, c in capas)))
    d, t, w, h = logotipo(letra)
    for nombre, tinta, azul in (("claro", TINTA, COBALTO), ("oscuro", HUESO, AZUL)):
        guardar(f"logotipo-{nombre}", svg(round(w), f'<path fill="{tinta}" d="{d}"/><path fill="{azul}" d="{t}"/>', round(h)))
    guardar("portada-letra", portada(letra))
    # Para la interfaz: una máscara por color, en 1000 de ancho y sin decimales.
    k = 1000 / w
    for nombre, trazos in (("letras", d), ("tilde", t)):
        corto = re.sub(r"[\d.]+", lambda n: str(round(float(n[0]) * k)), trazos)
        guardar(f"interfaz-{nombre}", svg(1000, f'<path d="{corto}"/>', round(h * k)))


if __name__ == "__main__":
    main()
