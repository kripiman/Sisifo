import { ocultarDatos } from '../../web/src/lib/cv.ts';

export const TIPOS = ['nombre', 'contacto', 'entidad'];
const MASCARAS = ['[correo]', '[RUT]', '[teléfono]'];

const PARTICULAS = new Set(['del', 'las', 'los', 'van', 'von', 'der', 'san', 'santa']);
const MIN_PROPIA = 5;

const escaparRe = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/** Sin tildes ni mayúsculas y del mismo largo, para que los índices sirvan en el original. */
function plegar(texto) {
	return Array.from(texto, (c) => {
		const p = c.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
		return p.length === c.length ? p : c;
	}).join('');
}

const palabras = (s) => plegar(s.normalize('NFC')).match(/[\p{L}\p{N}]+/gu) ?? [];

// Tolera negritas, saltos de línea, espacios duros y `&` escapado entre palabras.
const ENTRE = '(?:&(?:amp|nbsp|#160);|[^\\p{L}\\p{N}]){1,12}';

/** Teléfonos y RUT se escriben con cualquier separador; el resto se compara por palabras. */
function fuente(valor) {
	const cuerpo = valor.trim();
	const digitos = cuerpo.replace(/\D/g, '');
	if (digitos.length >= 7 && /^[\d\s().+\-‐-―−kK]+$/.test(cuerpo)) {
		const esRut = /[-‐-―−]\s*[\dkK]$/.test(cuerpo) && digitos.length <= 9 && !cuerpo.startsWith('+');
		const sep = '[\\s().\\-\\u2010-\\u2015\\u2212]{0,5}';
		if (esRut) {
			const alnum = cuerpo.replace(/[^\dkK]/g, '').toLowerCase();
			const base = [...alnum.slice(0, -1)].join(sep);
			return `(?<![\\p{L}\\p{N}])${base}(?:${sep}${alnum.at(-1)})?(?![\\p{L}\\p{N}])`;
		}
		const local = digitos.length === 11 && digitos.startsWith('56') ? digitos.slice(2) : digitos;
		return `(?<!\\d)(?:(?:\\+${sep}|0${sep}0${sep})?5${sep}6${sep}|0${sep})?${[...local].join(sep)}(?!\\d)`;
	}
	return `(?<![\\p{L}\\p{N}])${palabras(cuerpo).map(escaparRe).join(ENTRE)}(?![\\p{L}\\p{N}])`;
}

function patron(valores) {
	const orden = [...valores].sort((a, b) => b.length - a.length);
	return new RegExp(orden.map((v) => `(${fuente(v)})`).join('|'), 'gu');
}

function* coincidencias(texto, valores) {
	if (valores.length === 0) return;
	const orden = [...valores].sort((a, b) => b.length - a.length);
	for (const m of plegar(texto).matchAll(patron(valores))) {
		yield { inicio: m.index, fin: m.index + m[0].length, valor: orden[m.slice(1).findIndex((g) => g !== undefined)] };
	}
}

/** Los mensajes citan la posición de la entrada, nunca su valor. */
export function validarMapa(mapa) {
	if (!Array.isArray(mapa?.reemplazos) || mapa.reemplazos.length === 0) {
		throw new Error('mapa.json: falta la lista «reemplazos»');
	}
	const vistos = new Set();
	mapa.reemplazos.forEach((r, i) => {
		const donde = `mapa.json: entrada ${i + 1}`;
		if (!TIPOS.includes(r?.tipo)) throw new Error(`${donde}: «tipo» debe ser ${TIPOS.join(', ')}`);
		if (!Array.isArray(r.real) || r.real.length === 0) throw new Error(`${donde}: «real» debe ser una lista`);
		for (const v of [...r.real, r.ficticio]) {
			if (typeof v !== 'string' || palabras(v).join('').length < 3) {
				throw new Error(`${donde}: hay un valor vacío o de menos de 3 letras`);
			}
			if (/^\s*https?:/i.test(v)) throw new Error(`${donde}: escribe el enlace sin https://`);
			if (v.includes('COMPLETAR')) throw new Error(`${donde}: falta completar`);
		}
		const clave = palabras(r.ficticio).join(' ');
		if (vistos.has(clave)) throw new Error(`${donde}: «ficticio» repetido`);
		vistos.add(clave);
		if (r.tipo === 'entidad' && palabras(r.ficticio).at(-1).length < MIN_PROPIA) {
			throw new Error(`${donde}: «ficticio» debe terminar en una palabra inventada de ${MIN_PROPIA} letras o más`);
		}
	});
	if (!mapa.reemplazos.some((r) => r.tipo === 'nombre')) throw new Error('mapa.json: falta una entrada «nombre»');
	const reales = mapa.reemplazos.flatMap((r) => r.real);
	mapa.reemplazos.forEach((r, i) => {
		if (contar(r.ficticio, reales) > 0) {
			throw new Error(`mapa.json: entrada ${i + 1}: «ficticio» contiene un dato real`);
		}
	});
	if (contar(ficticiosDe(mapa, 'nombre').join(' '), partesDelNombre(mapa)) > 0) {
		throw new Error('mapa.json: el nombre ficticio comparte una palabra con el real');
	}
	return mapa;
}

const MARCAS = { acute: '\u0301', grave: '\u0300', tilde: '\u0303', uml: '\u0308' };

/** El mismo texto como se lee en una URL y en una página: %XX, entidades y etiquetas resueltas. */
function lecturas(texto) {
	const url = texto.replace(/(?:%[0-9a-f]{2})+/gi, (s) => {
		try {
			return decodeURIComponent(s);
		} catch {
			return s;
		}
	});
	const pagina = texto
		.replace(/<\/?(?:a|b|em|font|i|mark|span|strong|sub|sup|u)\b[^<>]{0,500}>/gi, '')
		.replace(/<[^<>]{1,500}>/g, ' ')
		.replace(/&([a-z])(acute|grave|tilde|uml);/gi, (_, letra, marca) => letra + MARCAS[marca.toLowerCase()])
		.replace(/&#(?:x([0-9a-f]{1,5})|(\d{1,6}));/gi, (_, hex, dec) => {
			const n = hex ? parseInt(hex, 16) : Number(dec);
			return n > 0 && n <= 0x10ffff ? String.fromCodePoint(n) : ' ';
		})
		.replace(/&nbsp;/gi, ' ')
		.replace(/&amp;/gi, '&');
	return new Set([texto, url, pagina].map((t) => t.normalize('NFC')));
}

export function contar(texto, valores) {
	return Math.max(...[...lecturas(texto)].map((t) => [...coincidencias(t, valores)].length));
}

function reemplazar(texto, valores, nuevo, resto = (s) => s) {
	let salida = '';
	let desde = 0;
	for (const c of coincidencias(texto, valores)) {
		salida += resto(texto.slice(desde, c.inicio)) + nuevo(c, texto);
		desde = c.fin;
	}
	return salida + resto(texto.slice(desde));
}

const reales = (mapa, tipos = TIPOS) =>
	mapa.reemplazos.filter((r) => tipos.includes(r.tipo)).flatMap((r) => r.real);

/** Cada palabra del nombre por separado: «Pérez» suelto también identifica. */
const partesDelNombre = (mapa) => [
	...new Set(reales(mapa, ['nombre']).flatMap(palabras).filter((p) => p.length >= 3 && !PARTICULAS.has(p)))
];

const ficticiosDe = (mapa, tipo) => mapa.reemplazos.filter((r) => r.tipo === tipo).map((r) => r.ficticio);

/** Un teléfono dentro de `tel:` o wa.me va sin espacios. */
function segunContexto(valor, antes) {
	if (/tel:\s*$/i.test(antes)) return valor.replace(/[^\d+]/g, '');
	if (/(?:wa\.me\/|[?&]phone=)$/i.test(antes)) return valor.replace(/\D/g, '');
	return valor;
}

export function anonimizar(original, mapa) {
	const ficticio = new Map(mapa.reemplazos.flatMap((r) => r.real.map((v) => [v, r.ficticio])));
	let reemplazos = 0;
	const texto = reemplazar(
		original.normalize('NFC'),
		reales(mapa),
		(c, t) => {
			reemplazos += 1;
			return segunContexto(ficticio.get(c.valor), t.slice(0, c.inicio));
		},
		ocultarDatos
	);
	const sinDeclarar = MASCARAS.reduce((n, m) => n + texto.split(m).length - 1, 0);
	const quedan = contar(texto, reales(mapa));
	const sueltas = contar(texto, partesDelNombre(mapa));
	return { texto, reemplazos, sinDeclarar, quedan, sueltas };
}

const escaparHtml = (s) =>
	s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

export function restaurar(html, mapa) {
	const real = new Map(mapa.reemplazos.map((r) => [r.ficticio, r.real[0]]));
	const ficticios = [...real.keys()];
	const texto = reemplazar(html.normalize('NFC'), ficticios, (c, t) =>
		escaparHtml(segunContexto(real.get(c.valor), t.slice(0, c.inicio)))
	);
	// Un nombre o empleador abreviado deja suelta su palabra inventada.
	const sueltas = [
		...ficticiosDe(mapa, 'nombre').flatMap(palabras).filter((p) => p.length >= 3),
		...ficticiosDe(mapa, 'entidad').map((f) => palabras(f).at(-1))
	];
	const pendientes =
		contar(texto, [...new Set([...ficticios, ...sueltas])]) +
		MASCARAS.reduce((n, m) => n + texto.split(m).length - 1, 0);
	return { texto, pendientes };
}

/**
 * Un aviso puede nombrar a tu empleador o a alguien con tu apellido: `entidad` y `sueltas` se
 * informan aparte. Dos partes del nombre seguidas, en cualquier orden, ya son identidad.
 */
export function fugas(texto, mapa) {
	const partes = partesDelNombre(mapa);
	const pares = partes.flatMap((a) => partes.filter((b) => b !== a).map((b) => `${a} ${b}`));
	return {
		identidad: contar(texto, [...reales(mapa, ['nombre', 'contacto']), ...pares]),
		entidad: contar(texto, reales(mapa, ['entidad'])),
		sueltas: contar(texto, partes)
	};
}
