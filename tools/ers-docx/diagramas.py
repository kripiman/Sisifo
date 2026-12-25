"""Genera los diagramas del manual en SVG y PNG (rsvg-convert)."""
import math
import subprocess
import sys
from pathlib import Path

OUT = Path(sys.argv[1])
OUT.mkdir(parents=True, exist_ok=True)

AZUL = "#1F3864"
CELESTE = "#D9E2F3"
GRIS = "#595959"
FONT = "Liberation Sans, Arial, sans-serif"


def esc(t):
    return t.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


class Svg:
    def __init__(self, w, h):
        self.w, self.h, self.p = w, h, []

    def add(self, s):
        self.p.append(s)

    def text(self, x, y, t, size=15, anchor="middle", weight="normal", color="#000", italic=False, mono=False):
        fam = "Liberation Mono, Consolas, monospace" if mono else FONT
        st = ' font-style="italic"' if italic else ""
        self.add(f'<text x="{x}" y="{y}" font-family="{fam}" font-size="{size}" text-anchor="{anchor}" '
                 f'font-weight="{weight}" fill="{color}"{st}>{esc(t)}</text>')

    def lines(self, x, y, ts, size=15, lh=None, **kw):
        lh = lh or size * 1.25
        y0 = y - (len(ts) - 1) * lh / 2 + size * 0.35
        for i, t in enumerate(ts):
            self.text(x, y0 + i * lh, t, size, **kw)

    def line(self, x1, y1, x2, y2, dash=False, arrow=None, color="#333", w=1.4):
        d = ' stroke-dasharray="7 5"' if dash else ""
        m = f' marker-end="url(#{arrow})"' if arrow else ""
        self.add(f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{color}" stroke-width="{w}"{d}{m}/>')

    def save(self, name, escala=2):
        defs = (
            '<defs>'
            '<marker id="abierta" viewBox="0 0 12 12" refX="11" refY="6" markerWidth="11" markerHeight="11" orient="auto-start-reverse">'
            '<path d="M1,1 L11,6 L1,11" fill="none" stroke="#333" stroke-width="1.5"/></marker>'
            '<marker id="llena" viewBox="0 0 12 12" refX="11" refY="6" markerWidth="10" markerHeight="10" orient="auto-start-reverse">'
            '<path d="M0,0 L12,6 L0,12 z" fill="#333"/></marker>'
            '</defs>'
        )
        svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.w}" height="{self.h}" viewBox="0 0 {self.w} {self.h}">'
               f'<rect width="100%" height="100%" fill="white"/>{defs}{"".join(self.p)}</svg>')
        ruta = OUT / f"{name}.svg"
        ruta.write_text(svg, encoding="utf-8")
        subprocess.run(["rsvg-convert", "-z", str(escala), "-o", str(OUT / f"{name}.png"), str(ruta)], check=True)


def borde_elipse(cx, cy, rx, ry, tx, ty):
    ang = math.atan2(ty - cy, tx - cx)
    return cx + rx * math.cos(ang), cy + ry * math.sin(ang)


# ---------------------------------------------------------------- casos de uso
def casos_de_uso():
    s = Svg(1720, 1135)
    bx0, bx1, by0, by1 = 300, 1410, 20, 1120
    s.add(f'<rect x="{bx0}" y="{by0}" width="{bx1-bx0}" height="{by1-by0}" fill="#FAFBFE" stroke="{AZUL}" stroke-width="2"/>')
    s.text((bx0 + bx1) / 2, by0 + 28, "Sistema radar-empleo-cl", 19, weight="bold", color=AZUL)

    RX_A, RY = 160, 30
    RX_B = 175
    A = {}
    col_a = [
        ("CU-01", ["Ejecutar búsqueda"]),
        ("CU-02", ["Revisar ofertas"]),
        ("CU-03", ["Cambiar estado", "de una oferta"]),
        ("CU-04", ["Descartar con motivo", "o «No aplica»"]),
        ("CU-05", ["Rescatar oferta filtrada"]),
        ("CU-06", ["Registrar postulación"]),
        ("CU-07", ["Gestionar listas", "de empresas"]),
        ("CU-08", ["Buscar con agente IA"]),
        ("CU-09", ["Consultar pendientes"]),
        ("CU-10", ["Exportar ofertas a CSV"]),
        ("CU-11", ["Respaldar la base"]),
        ("CU-12", ["Usar radar", "en Android"]),
        ("CU-19", ["Cambiar ajustes"]),
        ("CU-20", ["Pasar los datos", "a otro equipo"]),
    ]
    xa = 570
    for i, (cid, txt) in enumerate(col_a):
        A[cid] = (xa, 105 + i * 75, RX_A)
    xb = 1135
    B = {
        "CU-13": (xb, 75, RX_B, ["Recolectar avisos", "de las fuentes"]),
        "CU-14": (xb, 175, RX_B, ["Filtrar y agrupar", "ofertas"]),
        "CU-15": (xb, 275, RX_B, ["Notificar ofertas nuevas"]),
        "CU-16": (xb, 470, RX_B, ["Enviar recordatorio", "por Telegram"]),
        "CU-17": (xb, 665, RX_B, ["Ejecutar agente y", "verificar URLs"]),
        "CU-18": (xb, 905, RX_B, ["Operar por MCP"]),
    }
    nombres = dict(col_a)
    for k, v in B.items():
        A[k] = v[:3]
        nombres[k] = v[3]

    def actor(x, y, etiqueta):
        s.add(f'<circle cx="{x}" cy="{y-46}" r="13" fill="white" stroke="#222" stroke-width="1.8"/>')
        s.line(x, y - 33, x, y + 2, color="#222", w=1.8)
        s.line(x - 22, y - 22, x + 22, y - 22, color="#222", w=1.8)
        s.line(x, y + 2, x - 17, y + 30, color="#222", w=1.8)
        s.line(x, y + 2, x + 17, y + 30, color="#222", w=1.8)
        s.lines(x, y + 52, etiqueta, 14, weight="bold")
        return x, y - 10

    def asoc(act, cid):
        cx, cy, rx = A[cid]
        ex = cx - rx if act[0] < cx else cx + rx
        s.line(act[0] + (22 if act[0] < cx else -22), act[1], ex, cy, color="#444", w=1.3)

    def rel(origen, destino, etiqueta):
        ox, oy, orx = A[origen]
        dx, dy, drx = A[destino]
        x1, y1 = borde_elipse(ox, oy, orx, RY, dx, dy)
        x2, y2 = borde_elipse(dx, dy, drx, RY, ox, oy)
        s.line(x1, y1, x2, y2, dash=True, arrow="abierta", color="#555", w=1.2)
        mx, my = (x1 + x2) / 2, (y1 + y2) / 2
        s.add(f'<rect x="{mx-42}" y="{my-11}" width="84" height="18" fill="white"/>')
        s.text(mx, my + 3, etiqueta, 12, color=GRIS, italic=True)

    usuario = actor(150, 470, ["Usuario"])
    timer = actor(150, 860, ["Temporizador", "(systemd)"])
    portales = actor(1580, 80, ["Portales", "de empleo"])
    telegram = actor(1580, 390, ["Telegram"])
    agentes = actor(1580, 670, ["Agente IA", "(CLI o API)"])
    asistente = actor(1580, 910, ["Asistente IA", "(cliente MCP)"])

    for cid, _ in col_a:
        asoc(usuario, cid)
    for cid in ("CU-01", "CU-09", "CU-11"):
        asoc(timer, cid)
    asoc(portales, "CU-13")
    asoc(telegram, "CU-15")
    asoc(telegram, "CU-16")
    asoc(agentes, "CU-17")
    asoc(asistente, "CU-18")

    rel("CU-01", "CU-13", "«include»")
    rel("CU-01", "CU-14", "«include»")
    rel("CU-15", "CU-01", "«extend»")
    rel("CU-16", "CU-09", "«extend»")
    rel("CU-08", "CU-17", "«include»")

    for cid, (cx, cy, rx) in A.items():
        s.add(f'<ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{RY}" fill="{CELESTE}" stroke="{AZUL}" stroke-width="1.6"/>')
        txt = nombres[cid]
        s.lines(cx, cy - 7 if len(txt) == 1 else cy - 6, txt, 14, lh=16)
        s.text(cx, cy + (17 if len(txt) == 1 else 24), cid, 11, color=GRIS)
    s.save("casos-de-uso")


# ---------------------------------------------------------------- entidad-relación
def tabla(s, x, y, w, titulo, filas, cols=1):
    h_tit, h_fila = 30, 20
    n = math.ceil(len(filas) / cols)
    h = h_tit + n * h_fila + 10
    s.add(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="white" stroke="{AZUL}" stroke-width="1.6"/>')
    s.add(f'<rect x="{x}" y="{y}" width="{w}" height="{h_tit}" fill="{AZUL}"/>')
    s.text(x + w / 2, y + 20, titulo, 15, weight="bold", color="white")
    cw = w / cols
    for i, (marca, nombre, tipo) in enumerate(filas):
        c, r = divmod(i, n)
        fx = x + c * cw + 10
        fy = y + h_tit + 18 + r * h_fila
        if marca:
            s.text(fx, fy, marca, 11, anchor="start", weight="bold", color="#9C2B2B" if "PK" in marca else AZUL)
        s.text(fx + 34, fy, nombre, 13, anchor="start", mono=True)
        s.text(x + (c + 1) * cw - 10, fy, tipo, 11, anchor="end", color=GRIS)
    if cols > 1:
        s.line(x + cw, y + h_tit, x + cw, y + h, color="#C8D0E0", w=1)
    return h


def raya(s, x, *ys):
    """Marcas de «uno» sobre una relación vertical."""
    for y in ys:
        s.line(x - 9, y, x + 9, y, color="#222", w=1.6)


def entidad_relacion():
    s = Svg(1500, 990)
    listings = [
        ("PK", "id", "INTEGER"), ("UK", "source", "TEXT"), ("UK", "source_job_id", "TEXT"), ("", "url", "TEXT"),
        ("", "is_original", "INTEGER"), ("", "title", "TEXT"), ("", "company", "TEXT"), ("", "city", "TEXT"),
        ("", "region", "TEXT"), ("", "modality", "TEXT"), ("", "shift", "TEXT"), ("", "contract_type", "TEXT"),
        ("", "salary_min", "INTEGER"), ("", "salary_max", "INTEGER"), ("", "salary_currency", "TEXT"),
        ("", "salary_kind", "TEXT"), ("", "salary_ref_clp", "INTEGER"), ("", "score", "INTEGER"),
        ("", "posted_at", "TEXT"), ("", "expires_at", "TEXT"), ("", "description", "TEXT"),
        ("", "requirements", "TEXT"), ("", "matched_keywords", "TEXT"), ("", "filtered", "INTEGER"),
        ("", "filter_reason", "TEXT"), ("", "rescatada", "INTEGER"), ("", "status", "TEXT"),
        ("", "motivo_descarte", "TEXT"), ("", "verificada", "INTEGER"), ("", "notes", "TEXT"), ("", "applied_at", "TEXT"),
        ("", "cv_version", "TEXT"), ("", "carta", "INTEGER"), ("", "contacto", "TEXT"),
        ("", "entrevista_at", "TEXT"), ("", "origin", "TEXT"), ("", "group_key", "TEXT"),
        ("", "first_seen", "TEXT"), ("", "last_seen", "TEXT"), ("", "raw_json", "TEXT"),
    ]
    lx, ly, lw = 40, 40, 720
    lh = tabla(s, lx, ly, lw, "listings", listings, cols=2)

    hx, hy, hw = 1000, 60, 420
    hist = [("PK", "id", "INTEGER"), ("FK", "listing_id", "INTEGER"), ("", "de", "TEXT"), ("", "a", "TEXT"), ("", "at", "TEXT")]
    hh = tabla(s, hx, hy, hw, "status_history", hist)

    rx, ry = 1000, 330
    runs = [("PK", "id", "INTEGER"), ("", "started_at", "TEXT"), ("", "finished_at", "TEXT"), ("", "source", "TEXT"),
            ("", "items", "INTEGER"), ("", "new_items", "INTEGER"), ("", "error", "TEXT"),
            ("", "alerta_avisada", "INTEGER"), ("", "tokens_entrada, tokens_salida", "INTEGER"),
            ("", "turnos", "INTEGER"), ("", "costo_usd", "REAL")]
    rh = tabla(s, rx, ry, hw, "runs", runs)

    ex, ey = 1000, 630
    emp = [("PK", "nombre_norm", "TEXT"), ("", "nombre", "TEXT"), ("", "lista", "TEXT (negra | blanca)")]
    eh = tabla(s, ex, ey, hw, "empresas", emp)

    # listings 1 — N status_history
    y1 = hy + hh / 2
    s.line(lx + lw, y1, hx, y1, color="#222", w=1.6)
    s.line(lx + lw + 10, y1 - 9, lx + lw + 10, y1 + 9, color="#222", w=1.6)
    s.line(lx + lw + 16, y1 - 9, lx + lw + 16, y1 + 9, color="#222", w=1.6)
    s.line(hx, y1 - 10, hx - 16, y1, color="#222", w=1.6)
    s.line(hx, y1 + 10, hx - 16, y1, color="#222", w=1.6)
    s.add(f'<circle cx="{hx-24}" cy="{y1}" r="6" fill="white" stroke="#222" stroke-width="1.6"/>')
    s.text((lx + lw + hx) / 2, y1 - 12, "1 : N  (listing_id → listings.id)", 13, color="#222")
    s.text((lx + lw + hx) / 2, y1 + 22, "historial de cambios de estado", 12, color=GRIS, italic=True)

    # listings 1 — N respuestas
    qx, qy, x = lx, ly + lh + 80, lx + 50
    qh = tabla(s, qx, qy, 350, "respuestas", [("PK", "id", "INTEGER"), ("FK", "listing_id", "INTEGER"), ("", "pregunta", "TEXT"),
          ("", "respuesta", "TEXT"), ("", "actualizada_at", "TEXT")])
    s.line(x, ly + lh, x, qy, color="#222", w=1.6)
    raya(s, x, ly + lh + 10, ly + lh + 16)
    s.line(x - 10, qy, x, qy - 16, color="#222", w=1.6)
    s.line(x + 10, qy, x, qy - 16, color="#222", w=1.6)
    s.add(f'<circle cx="{x}" cy="{qy-24}" r="6" fill="white" stroke="#222" stroke-width="1.6"/>')
    s.text(x + 130, qy - 20, "1 : N  (listing_id → listings.id)", 13, color="#222")
    tabla(s, 430, qy, 290, "perfil", [("PK", "id", "INTEGER (= 1)"), ("", "texto", "TEXT"), ("", "actualizado_at", "TEXT")])

    # listings 1 — 0..1 cartas
    cx, cy = 410, qy + qh + 40
    carta = [("", "cuerpo", "TEXT"), ("", "actualizada_at", "TEXT")]
    tabla(s, cx - 180, cy, 350, "cartas", [("PK", "listing_id", "INTEGER (FK)"), *carta])
    s.line(cx, ly + lh, cx, cy, color="#222", w=1.6)
    raya(s, cx, ly + lh + 10, ly + lh + 16, cy - 10)
    s.add(f'<circle cx="{cx}" cy="{cy-22}" r="6" fill="white" stroke="#222" stroke-width="1.6"/>')
    s.text(cx + 140, qy - 20, "1 : 0..1  (listing_id → listings.id)", 13, color="#222")
    tabla(s, 630, cy, 290, "carta_base", [("PK", "id", "INTEGER (= 1)"), *carta])

    # relaciones lógicas
    y2 = ry + rh / 2
    s.line(lx + lw, y2, rx, y2, dash=True, color="#555", w=1.4)
    s.text((lx + lw + rx) / 2, y2 - 10, "lógica: runs.source = listings.source", 13, color="#222")
    s.text((lx + lw + rx) / 2, y2 + 20, "una fila por fuente y corrida", 12, color=GRIS, italic=True)

    y3 = ey + eh / 2
    s.line(lx + lw - 10, ly + lh, lx + lw - 10, y3, dash=True, color="#555", w=1.4)
    s.line(lx + lw - 10, y3, ex, y3, dash=True, color="#555", w=1.4)
    s.text((lx + lw + ex) / 2, y3 - 10, "company normalizada = nombre_norm", 13, color="#222")
    s.text((lx + lw + ex) / 2, y3 + 20, "lista negra filtra · lista blanca suma 20", 12, color=GRIS, italic=True)

    s.text(400, 930, "listings: UNIQUE(source, source_job_id) · índices en status, group_key, first_seen, score y applied_at", 12, color=GRIS)
    s.text(400, 950, "Esquema v14 (PRAGMA user_version = 14)", 13, color=GRIS)
    s.text(400, 970, "Línea continua: clave foránea · discontinua: relación por valor", 12, color=GRIS)
    s.save("entidad-relacion")


# ---------------------------------------------------------------- paquetes
def paquete(s, x, y, w, h, nombre, estereotipo, lineas, relleno=CELESTE):
    s.add(f'<rect x="{x}" y="{y}" width="{min(170, w*0.5)}" height="24" fill="{relleno}" stroke="{AZUL}" stroke-width="1.6"/>')
    s.add(f'<rect x="{x}" y="{y+24}" width="{w}" height="{h-24}" fill="{relleno}" stroke="{AZUL}" stroke-width="1.6"/>')
    s.text(x + 10, y + 17, estereotipo, 12, anchor="start", color=GRIS, italic=True)
    s.text(x + w / 2, y + 52, nombre, 17, weight="bold", color=AZUL)
    for i, l in enumerate(lineas):
        s.text(x + 16, y + 82 + i * 20, l, 13, anchor="start", mono=True)


def paquetes():
    s = Svg(1500, 980)
    paquete(s, 560, 30, 380, 170, "radar", "«binario»", [
        "main.rs   subcomandos (clap)", "mcp.rs    servidor MCP (rmcp)", "mcp/dto.rs  parámetros MCP"])
    paquete(s, 60, 290, 400, 250, "radar-app", "«Tauri 2»", [
        "src/lib.rs  escritorio y Android", "src/main.rs", "shell/index.html", "tauri.conf.json  CSP", "capabilities/  permisos"])
    paquete(s, 560, 290, 380, 250, "radar-server", "«biblioteca axum»", [
        "lib.rs       router y estado", "ofertas.rs   empresas.rs", "resumen.rs   corrida.rs", "agentes.rs   seguridad.rs",
        "error.rs     assets.rs", "             (rust-embed)"])
    paquete(s, 1040, 290, 400, 250, "web", "«SPA SvelteKit»", [
        "src/routes/+page.svelte", "src/lib/*.svelte  componentes", "src/lib/*.svelte.ts  estado", "src/lib/api.ts  cliente HTTP",
        "src/tokens.css  paleta", "build/  (adapter-static)"])
    # core
    cx, cy, cw, ch = 60, 620, 1380, 330
    s.add(f'<rect x="{cx}" y="{cy}" width="200" height="24" fill="#EEF2FA" stroke="{AZUL}" stroke-width="1.6"/>')
    s.add(f'<rect x="{cx}" y="{cy+24}" width="{cw}" height="{ch-24}" fill="#EEF2FA" stroke="{AZUL}" stroke-width="1.6"/>')
    s.text(cx + 10, cy + 17, "«biblioteca»", 12, anchor="start", color=GRIS, italic=True)
    s.text(cx + cw / 2, cy + 52, "radar-core", 17, weight="bold", color=AZUL)
    subs = [
        ("dominio", ["model.rs", "filter.rs", "filter/requisitos.rs", "filter/puntaje.rs", "postulacion.rs"]),
        ("fuentes", ["sources/mod.rs", "getonboard  career", "chiletrabajos  bne", "computrabajo  firstjob", "trabajando  laborum", "empleospublicos", "ats/ (3 proveedores)"]),
        ("proceso", ["pipeline.rs", "agents.rs", "agents/prompt.rs", "agents/salida.rs", "notify.rs", "exportar.rs"]),
        ("datos", ["db.rs", "db/esquema  consultas", "db/escritura  estados", "db/empresas  stats", "db/pendientes  agente", "db/respaldo"]),
        ("infraestructura", ["config.rs", "bloqueo.rs", "red.rs  urls.rs", "proceso.rs", "complemento.rs", "sources/obscura.rs"]),
    ]
    sw = (cw - 40 - 4 * 16) / 5
    for i, (n, ls) in enumerate(subs):
        x = cx + 20 + i * (sw + 16)
        y = cy + 72
        s.add(f'<rect x="{x}" y="{y}" width="{sw}" height="232" fill="white" stroke="#8EA2C8" stroke-width="1.2" rx="3"/>')
        s.text(x + sw / 2, y + 22, n, 14, weight="bold", color=AZUL)
        for j, l in enumerate(ls):
            s.text(x + 12, y + 48 + j * 25, l, 12.5, anchor="start", mono=True)

    def dep(x1, y1, x2, y2, et, dx=0):
        s.line(x1, y1, x2, y2, dash=True, arrow="abierta", color="#333", w=1.5)
        s.add(f'<rect x="{(x1+x2)/2+dx-34}" y="{(y1+y2)/2-11}" width="68" height="18" fill="white"/>')
        s.text((x1 + x2) / 2 + dx, (y1 + y2) / 2 + 3, et, 12, color=GRIS, italic=True)

    dep(750, 200, 750, 290, "«use»")
    s.add('<polyline points="940,115 990,115 990,600 990,616" fill="none" stroke="#333" stroke-width="1.5" stroke-dasharray="7 5" marker-end="url(#abierta)"/>')
    s.add('<rect x="956" y="250" width="68" height="18" fill="white"/>')
    s.text(990, 264, "«use»", 12, color=GRIS, italic=True)
    dep(750, 540, 750, 620, "«use»")
    dep(260, 540, 260, 620, "«use»")
    dep(460, 400, 560, 400, "«use»")
    dep(940, 500, 1040, 500, "«embed»")
    s.save("paquetes")


# ---------------------------------------------------------------- despliegue
def nodo(s, x, y, w, h, titulo, estereotipo):
    d = 14
    s.add(f'<polygon points="{x},{y} {x+d},{y-d} {x+w+d},{y-d} {x+w},{y}" fill="#C5D3EC" stroke="{AZUL}" stroke-width="1.6"/>')
    s.add(f'<polygon points="{x+w},{y} {x+w+d},{y-d} {x+w+d},{y+h-d} {x+w},{y+h}" fill="#AFC1E2" stroke="{AZUL}" stroke-width="1.6"/>')
    s.add(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#F3F6FC" stroke="{AZUL}" stroke-width="1.6"/>')
    s.text(x + w / 2, y + 22, estereotipo, 12, color=GRIS, italic=True)
    s.text(x + w / 2, y + 42, titulo, 16, weight="bold", color=AZUL)


def artefacto(s, x, y, w, h, titulo, detalle=(), est="«ejecutable»"):
    s.add(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="white" stroke="#6F86B6" stroke-width="1.3" rx="2"/>')
    s.text(x + w / 2, y + 17, est, 11, color=GRIS, italic=True)
    s.text(x + w / 2, y + 36, titulo, 14, weight="bold")
    for i, d in enumerate(detalle):
        s.text(x + w / 2, y + 55 + i * 17, d, 12, color="#333")


def despliegue():
    s = Svg(1600, 1000)
    nodo(s, 40, 60, 1020, 900, "PC Linux del usuario", "«dispositivo»")
    X = [70, 420, 770]
    Y = [130, 330, 530, 730]
    W, H = 260, 120
    def art(c, f, *a):
        artefacto(s, X[c], Y[f], W, H, *a)
    art(0, 0, "systemd --user", ["radar.timer (08:00)", "radar.service", "radar-serve.service"], "«servicio»")
    art(1, 0, "radar serve", ["API HTTP + SPA embebida", "127.0.0.1:8787"])
    art(2, 0, "tailscale serve", ["proxy HTTPS", "<pc>.<tailnet>.ts.net"], "«servicio»")
    art(0, 1, "radar run", ["corrida de búsqueda", "respaldar · recordar"])
    art(1, 1, "CLIs de IA", ["claude, agy, codex, kimi", "subprocesos aislados"])
    art(2, 1, "radar-app (escritorio)", ["WebView WebKitGTK 4.1", "abre la SPA local"])
    art(0, 2, "obscura", ["navegador headless", "career · EP · LinkedIn"])
    art(1, 2, "radar.db", ["SQLite en modo WAL", "data/ · respaldos/"], "«archivo»")
    art(2, 2, "radar mcp", ["servidor MCP por stdio"])
    art(0, 3, ".env", ["~/.config/radar-empleo/.env", "configuración y tokens"], "«archivo»")
    art(1, 3, "<DB_PATH>.lock", ["bloqueo exclusivo", "de corrida"], "«archivo»")
    art(2, 3, "Cliente MCP", ["por ejemplo, Claude Code"], "«aplicación»")

    nodo(s, 1180, 60, 380, 230, "Teléfono Android", "«dispositivo»")
    artefacto(s, 1210, 140, 320, 110, "radar-app (APK)", ["WebView Android aarch64", "o base propia (RF-61)"])
    nodo(s, 1180, 400, 380, 560, "Servicios externos", "«nube»")
    ext = [("Portales de empleo", "Get on Board, BNE, UCN, ATS…"), ("Apify", "Laborum · Indeed (vía agy)"),
           ("Telegram Bot API", "avisos y recordatorios"), ("LinkedIn Jobs", "listado público (vía IA)"),
           ("APIs de los modelos", "CLIs o proveedores por API")]
    for i, (t, d) in enumerate(ext):
        artefacto(s, 1210, 470 + i * 96, 320, 80, t, [d], "«servicio»")

    def et(x, y, t, size=12):
        s.add(f'<rect x="{x-len(t)*3.5-4}" y="{y-13}" width="{len(t)*7+8}" height="18" fill="white"/>')
        s.text(x, y, t, size, color="#222")

    def ln(pts):
        s.add('<polyline points="' + " ".join(f"{x},{y}" for x, y in pts) + '" fill="none" stroke="#333" stroke-width="1.6"/>')

    mid = lambda f: Y[f] + H / 2
    ln([(330, mid(0)), (420, mid(0))]); et(375, mid(0) - 8, "inicia")
    ln([(200, 250), (200, 330)]); et(200, 295, "inicia")
    ln([(770, mid(0)), (680, mid(0))]); et(725, mid(0) - 8, "HTTP")
    ln([(900, 330), (900, 300), (620, 300), (620, 250)]); et(760, 304, "HTTP local")
    ln([(550, 250), (550, 330)]); et(550, 295, "subproceso")
    ln([(200, 450), (200, 530)]); et(200, 495, "subproceso")
    ln([(330, mid(1)), (375, mid(1)), (375, mid(2)), (420, mid(2))])
    ln([(420, 230), (375, 230), (375, mid(1))])
    et(375, 512, "rusqlite")
    ln([(770, mid(2)), (680, mid(2))]); et(725, mid(2) - 8, "rusqlite")
    ln([(900, 650), (900, 730)]); et(900, 695, "stdio")
    ln([(1030, mid(0)), (1210, 195)]); et(1120, 172, "HTTPS por la tailnet")
    ln([(1060, 640), (1180, 640)]); et(1120, 628, "HTTPS")
    s.save("despliegue")


casos_de_uso()
entidad_relacion()
paquetes()
despliegue()
print("ok")
