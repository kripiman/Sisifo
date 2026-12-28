"""El calendario de taco de «Seguimiento». Dibujado entero: no hubo un buen grabado de uno."""

import numpy as np

from escena import COBALTO_PLACA, TINTA
from busto import LADO
from lamina import PAPEL, XX, YY, Lamina, forma, rectangulo
from trazos import Pliego, cambios, girada, halo, punto, trazo

X0, Y0, X1, Y1 = 660, 560, 1700, 1990
CLAVO = np.array([1200, 330.0])


def carton():
    lamina, tabla = Lamina(False), rectangulo(520, 190, 1880, 2200, 40)
    lamina.poner(tabla, PAPEL)
    radios = np.linspace(110, 2100, 24)
    for a in np.linspace(0, 2 * np.pi, 180, endpoint=False):
        trazo(lamina, [CLAVO + np.array([np.cos(a), np.sin(a)]) * r for r in radios], [max(3, r * 0.0135 + 2) for r in radios[:-1]], TINTA, tabla)
    lamina.filo(tabla, TINTA, 15)
    lamina.filo(rectangulo(554, 224, 1846, 2166, 24), PAPEL, 12)
    punto(lamina, CLAVO, (196, TINTA), (172, PAPEL), (74, TINTA))
    punto(lamina, CLAVO - 10, (26, PAPEL))
    for i in range(9, 0, -1):  # el canto del taco
        hoja = rectangulo(X0 + i * 7, Y0 + i * 9, X1 + i * 7, Y1 + i * 9, 6)
        lamina.poner(hoja, PAPEL)
        lamina.filo(hoja, TINTA, 6)
    return lamina


def pagina(dia):
    lamina, hoja = Lamina(False), rectangulo(X0, Y0, X1, Y1, 6)
    lamina.poner(hoja, PAPEL)
    lamina.filo(hoja, TINTA, 13)
    lamina.poner(Pliego(LADO, LADO).texto((1180, 1310), str(dia), 1080).plano(), COBALTO_PLACA)
    for i in range(7):  # los días de la semana
        x = X0 + 92 + i * 126
        lamina.poner(rectangulo(x, Y0 + 150, x + 96, Y0 + 246, 10), TINTA)
        if i != dia % 7:
            lamina.poner(rectangulo(x + 12, Y0 + 162, x + 84, Y0 + 234, 5), PAPEL)
    trazo(lamina, [(785, 1812), (1575, 1812)], 26)
    trazo(lamina, [(868, 1886), (1492, 1886)], 26)
    return lamina


def enrollar(lamina, hoja, altura):
    """La hoja se levanta desde abajo: queda lo de arriba de `altura` y, sobre el corte, el rollo."""
    corte = lambda x: altura - (x - X0) * 0.30  # noqa: E731
    lamina.pegar(hoja, np.clip((corte(XX) - YY) / 2, 0, 1))
    grande = np.clip(min((2050 - altura) / 490, (altura - 560) / 700), 0.35, 1)
    a, b, pasos = np.array([X0 - 26, corte(X0) + 6]), np.array([X1 + 26, corte(X1) + 6]), np.linspace(0, 1, 40)
    abajo = [a + (b - a) * u for u in pasos]
    arriba = [a + (b - a) * u + np.array([90 * u - 40, -(330 + 120 * u)]) * grande for u in pasos]
    rollo = forma(abajo + arriba[::-1])
    lamina.poner(rollo, PAPEL)
    for f in np.linspace(0.02, 0.98, 34):
        g = (3 + 17 * abs(f - 0.42) ** 1.1 * (1.5 if f < 0.42 else 1)) * (0.45 + 0.55 * grande)
        trazo(lamina, [p + (q - p) * f for p, q in zip(abajo, arriba)], g, TINTA, rollo)
    lamina.filo(rollo, TINTA, 13)
    dentro = rectangulo(X0, Y0, X1, Y1)
    for i in range(8):  # su sombra en la hoja de abajo
        trazo(lamina, [(X0 + 10, corte(X0) + 16 + i * 14), (X1 - 10, corte(X1) + 16 + i * 14)], max(2, 11 - i * 1.4), TINTA, dentro)


def poner_pasador(lamina):
    lamina.poner(rectangulo(X0 - 20, Y0 - 30, X1 + 20, Y0 + 100, 14), TINTA)
    trazo(lamina, [(X0 + 20, Y0 + 4), (X1 - 20, Y0 + 4)], 8, PAPEL)
    for x in (860, 1500):
        punto(lamina, (x, Y0 + 40), (48, PAPEL))
        trazo(lamina, [(x - 12, Y0 + 28), (x + 12, Y0 + 52)], 9)


def calendario():
    fondo, hojas = carton(), {dia: pagina(dia) for dia in (12, 13, 14)}

    def dia(numero, altura=None):
        lamina = Lamina(False)
        lamina.pegar(fondo)
        if altura:
            lamina.pegar(hojas[numero + 1])
            enrollar(lamina, hojas[numero], altura)
        else:
            lamina.pegar(hojas[numero])
        poner_pasador(lamina)
        return halo(girada(lamina, 5, (1200, 1200)))

    hoy = dia(14)
    yield "taco", [hoy]
    yield "hojas", (cambios(hoy, dia(n, altura)) for n in (12, 13) for altura in (None, 1800, 1420, 1040))
