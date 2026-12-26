# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.2.*", "numba==0.62.*", "opencv-python-headless==4.12.0.88"]
# ///
"""Bola de currículos arrugados. Las hojas giran; la sombra es otra capa y queda quieta."""

from pathlib import Path

import cv2
import numpy as np

from buril import achurar

SALIDA = Path(__file__).parent / "capas"
RADIO = 1500  # píxeles
HOJAS = 84


def hoja(rng):
    """Página de CV sin texto legible: foto, encabezado y renglones. 1 es papel, 0 es tinta."""
    h = np.ones((400, 290), np.float32)
    foto = rng.random() < 0.6
    if foto:
        x = 24 if rng.random() < 0.5 else 196
        cv2.rectangle(h, (x, 24), (x + 70, 112), 0, 5)
        cv2.circle(h, (x + 35, 56), 15, 0, -1)
        cv2.ellipse(h, (x + 35, 110), (28, 32), 0, 180, 360, 0, -1)
    izq = 112 if foto and x == 24 else 24
    cv2.rectangle(h, (izq, 30), (izq + 110, 46), 0, -1)
    y = 66
    while y < 372:
        if y > 120:
            izq = 24
        if rng.random() < 0.16:
            y += 14
            cv2.rectangle(h, (izq, y), (izq + int(rng.integers(60, 120)), y + 11), 0, -1)
        else:
            tope = 180 if foto and y < 118 else 266
            cv2.line(h, (izq, y + 5), (int(rng.integers(min(izq + 50, tope - 1), tope)), y + 5), 0, 5)
        y += 19
    return h


def main():
    SALIDA.mkdir(exist_ok=True)
    rng = np.random.default_rng(7)
    lado = int(RADIO * 2.3)
    c = lado / 2
    tono = np.zeros((lado, lado), np.float32)
    ang = np.zeros((lado, lado), np.float32)
    zona = np.zeros((lado, lado), np.int32)
    raya = np.zeros((lado, lado), np.uint8)
    cuerpo = np.zeros((lado, lado), np.uint8)
    cv2.circle(cuerpo, (int(c), int(c)), int(RADIO * 0.93), 255, -1)

    # Hojas repartidas en la media esfera visible; el centro queda encima.
    i = np.arange(HOJAS) + 0.5
    r = np.sqrt(i / HOJAS) * 0.985
    giro = i * np.pi * (3 - np.sqrt(5)) + rng.normal(0, 0.12, HOJAS)
    luz = np.array([-0.35, -0.55, 0.76])
    ident = 1
    for k in np.argsort(-r + rng.normal(0, 0.16, HOJAS)):
        n = np.array([r[k] * np.cos(giro[k]), r[k] * np.sin(giro[k]), np.sqrt(1 - r[k] ** 2)])
        a = np.cross(n, rng.standard_normal(3))
        a /= np.linalg.norm(a)
        b = np.cross(n, a)
        ancho = rng.uniform(0.42, 0.54)
        nu, nv = 4, 5
        us, vs = np.linspace(-0.5, 0.5, nu), np.linspace(-0.69, 0.69, nv)
        p = np.zeros((nv, nu, 3))
        for q, v in enumerate(vs):
            for w, u in enumerate(us):
                d = n + (a * (u + rng.normal(0, 0.055)) + b * (v + rng.normal(0, 0.055))) * ancho
                d /= np.linalg.norm(d)
                p[q, w] = d * (1 + rng.normal(0.0, 0.026))
        plano = (p[..., :2] * RADIO + c).astype(np.float32)
        pagina = hoja(rng)
        tx = np.stack(np.meshgrid(np.linspace(0, 289, nu), np.linspace(0, 399, nv)), -1).astype(np.float32)
        total = np.zeros((lado, lado), np.uint8)
        for q in range(nv - 1):
            for w in range(nu - 1):
                for t in (((q, w), (q, w + 1), (q + 1, w)), ((q + 1, w + 1), (q + 1, w), (q, w + 1))):
                    tri = np.array([plano[e] for e in t])
                    e3 = np.array([p[e] for e in t])
                    m = np.cross(e3[1] - e3[0], e3[2] - e3[0])
                    m /= np.linalg.norm(m) + 1e-9
                    if m @ n < 0:
                        m = -m
                    x0, y0 = np.maximum(np.floor(tri.min(0)).astype(int) - 2, 0)
                    x1, y1 = np.minimum(np.ceil(tri.max(0)).astype(int) + 2, lado)
                    if x1 - x0 < 3 or y1 - y0 < 3:
                        continue
                    M = cv2.getAffineTransform(np.array([tx[e] for e in t]), (tri - [x0, y0]).astype(np.float32))
                    rec = cv2.warpAffine(pagina, M.astype(np.float64), (int(x1 - x0), int(y1 - y0)), borderValue=1)
                    mk = np.zeros((y1 - y0, x1 - x0), np.uint8)
                    cv2.fillConvexPoly(mk, np.round(tri - [x0, y0]).astype(np.int32), 255)
                    s = mk > 0
                    # Luz relativa a la normal de la esfera: solo el doblez, no el volumen.
                    brillo = np.clip(0.74 + 1.5 * ((m - n) @ luz), 0.16, 1.0)
                    tono[y0:y1, x0:x1][s] = (rec * brillo)[s]
                    ang[y0:y1, x0:x1][s] = np.arctan2(m[1] + 0.3 * a[1], m[0] + 0.3 * a[0]) + np.pi / 2
                    zona[y0:y1, x0:x1][s] = ident
                    total[y0:y1, x0:x1][s] = 255
                    raya[y0:y1, x0:x1][s] = 0
                    ident += 1
        cuerpo = cv2.max(cuerpo, total)
        borde, _ = cv2.findContours(total, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_NONE)
        cv2.drawContours(raya, borde, -1, 255, 7, cv2.LINE_AA)

    dentro = cuerpo > 127
    zona[dentro & (zona == 0)] = ident
    sep = 10.0
    letra = cv2.GaussianBlur((tono < 0.02).astype(np.float32), (0, 0), 1.0) * (zona != ident)
    papel = np.where(tono < 0.02, 0.0, tono)
    r = raya.astype(np.float32) / 255
    # Donde hay letra la tinta manda sobre la trama, para que el renglón se lea.
    lleno = np.clip((papel - 0.8) * 6, 0, 1)
    claro = np.maximum(achurar(np.where(papel > 0, 0.38 + 0.6 * papel, 0), dentro, ang, sep, rng, 0.95, zona=zona), lleno)
    claro = claro * (1 - np.clip(letra * 1.6, 0, 1)) * (1 - r)
    oscuro = achurar(np.clip((0.86 - papel) * 1.25, 0, 0.9), dentro, ang, sep, rng, 0.75, zona=zona)
    oscuro = np.maximum.reduce([oscuro * (1 - letra), np.clip(letra * 1.6, 0, 1), r])
    ext = cv2.GaussianBlur(cv2.morphologyEx(cuerpo, cv2.MORPH_GRADIENT, np.ones((5, 5), np.uint8)), (0, 0), 1)
    oscuro = np.maximum(oscuro, ext / 255.0)

    # Volumen: líneas curvas de sombra abajo a la derecha, cruzadas en lo más oscuro.
    yy, xx = np.mgrid[0:lado, 0:lado].astype(np.float32)
    nx, ny = (xx - c) / RADIO, (yy - c) / RADIO
    nz = np.sqrt(np.clip(1 - nx**2 - ny**2, 0, 1))
    lam = np.clip(nx * luz[0] + ny * luz[1] + nz * luz[2], 0, 1)
    osc = np.clip((0.62 - lam) * 1.55, 0, 1)
    arco = np.arctan2(ny - luz[1] * 0.9, nx - luz[0] * 0.9) + np.pi / 2
    som = achurar(osc, dentro, arco, 13.0, rng, 0.9)
    som = np.maximum(som, achurar(np.clip(osc * 1.6 - 0.75, 0, 1), dentro, arco + 0.95, 13.0, rng, 0.7))

    for nombre, m in (("luz", claro), ("sombra", oscuro), ("cuerpo", cuerpo / 255.0), ("volumen", som)):
        cv2.imwrite(str(SALIDA / f"bola-{nombre}.png"), (np.clip(m, 0, 1) * dentro_suave(cuerpo) * 255).astype(np.uint8))


def dentro_suave(cuerpo):
    return cv2.GaussianBlur(cuerpo, (0, 0), 0.8).astype(np.float32) / 255


if __name__ == "__main__":
    main()
