#!/usr/bin/env node
import { execFileSync, spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import path from 'node:path';
import { anonimizar, fugas, restaurar, validarMapa } from './anonimo.mjs';
import { CAREER_OPS, DOCUMENTOS, PRIVADO, VINCULOS } from './rutas.mjs';

const MAPA = path.join(PRIVADO, 'mapa.json');
const SALIDA = path.join(PRIVADO, 'salida');
const MAX_BYTES = 20 * 1024 * 1024;
const MAX_PAGINAS = 10;

const PLANTILLA = {
	cv: 'COMPLETAR: ruta absoluta al CV (.docx, .md o .txt)',
	reemplazos: [
		{ tipo: 'nombre', real: ['COMPLETAR nombre completo', 'COMPLETAR nombre y apellido'], ficticio: 'Alexis Anonimov' },
		{ tipo: 'contacto', real: ['COMPLETAR correo'], ficticio: 'correo@anonimo.invalid' },
		{ tipo: 'contacto', real: ['COMPLETAR teléfono'], ficticio: '+56 9 0000 0000' },
		{ tipo: 'contacto', real: ['COMPLETAR RUT'], ficticio: '1.111.111-4' },
		{ tipo: 'contacto', real: ['COMPLETAR dirección'], ficticio: 'Pasaje Vandoria 123' },
		{ tipo: 'contacto', real: ['COMPLETAR linkedin.com/in/usuario'], ficticio: 'linkedin.com/in/anonimov' },
		{ tipo: 'contacto', real: ['COMPLETAR usuario de GitHub, sin github.com/'], ficticio: 'anonimov-gh' },
		{ tipo: 'entidad', real: ['COMPLETAR empleador'], ficticio: 'Cadena de cines Vandor' },
		{ tipo: 'entidad', real: ['COMPLETAR universidad', 'COMPLETAR sigla'], ficticio: 'Universidad regional Kelmora' },
		{ tipo: 'entidad', real: ['COMPLETAR proyecto'], ficticio: 'Proyecto Zyntra' }
	]
};

function privado(dir) {
	mkdirSync(dir, { recursive: true, mode: 0o700 });
	chmodSync(dir, 0o700);
}

function escribirPrivado(ruta, texto) {
	writeFileSync(ruta, texto, { mode: 0o600 });
	chmodSync(ruta, 0o600);
}

function leerMapa() {
	if (!existsSync(MAPA)) throw new Error(`falta ${MAPA}: corre «cv.mjs plantilla»`);
	let mapa;
	try {
		mapa = JSON.parse(readFileSync(MAPA, 'utf8'));
	} catch {
		// El mensaje de JSON.parse cita parte del archivo.
		throw new Error('mapa.json no es JSON válido');
	}
	return validarMapa(mapa);
}

/** pandoc descarta encabezados, pies de página y cuadros de texto. */
function avisarOmitido(ruta) {
	const xml = (...partes) => spawnSync('unzip', ['-p', ruta, ...partes], { encoding: 'utf8', maxBuffer: MAX_BYTES }).stdout ?? '';
	const extra = xml('word/header*.xml', 'word/footer*.xml');
	if (/<w:t[ >][^<]*[\p{L}\p{N}]/u.test(extra)) console.log('El encabezado o pie de página del DOCX no pasa a cv.md; mueve ese texto al cuerpo si importa.');
	if (xml('word/document.xml').includes('<w:txbxContent')) console.log('El DOCX tiene cuadros de texto; revisa que cv.md esté completo.');
}

function leerCv(ruta) {
	if (typeof ruta !== 'string' || !existsSync(ruta)) throw new Error('mapa.json: «cv» no apunta a un archivo');
	const ext = path.extname(ruta).toLowerCase();
	if (ext === '.md' || ext === '.txt') return readFileSync(ruta, 'utf8');
	if (ext !== '.docx') throw new Error('el CV debe ser .docx, .md o .txt');
	avisarOmitido(ruta);
	const r = spawnSync('pandoc', ['-f', 'docx', '-t', 'gfm-raw_html', '--wrap=none', ruta], { encoding: 'utf8', maxBuffer: MAX_BYTES });
	if (r.status !== 0) throw new Error('pandoc no pudo leer el CV; revisa que esté instalado y que el .docx abra');
	return r.stdout.replace(/!\[[^\]]*\]\([^)]*\)|<img[^>]*>/g, '');
}

function plantilla() {
	privado(PRIVADO);
	if (existsSync(MAPA)) throw new Error('mapa.json ya existe; no se toca');
	escribirPrivado(MAPA, `${JSON.stringify(PLANTILLA, null, 2)}\n`);
	console.log(`plantilla creada: ${MAPA}`);
}

function cmdAnonimizar() {
	const mapa = leerMapa();
	const r = anonimizar(leerCv(mapa.cv), mapa);
	if (r.reemplazos === 0) throw new Error('ningún dato del mapa aparece en el CV: revisa los valores');
	if (r.quedan + r.sueltas > 0) {
		throw new Error(
			`quedan ${r.quedan} datos reales y ${r.sueltas} partes sueltas del nombre; agrega esas variantes a «real». No se escribió cv.md`
		);
	}
	const destino = path.join(CAREER_OPS, 'cv.md');
	if (existsSync(destino) && readFileSync(destino, 'utf8') !== r.texto) {
		const copia = path.join(PRIVADO, `cv-anterior-${Date.now()}.md`);
		copyFileSync(destino, copia);
		chmodSync(copia, 0o600);
		console.log(`cv.md anterior guardado en ${copia}`);
	}
	writeFileSync(destino, r.texto);
	console.log(`cv.md escrito: ${r.reemplazos} reemplazos`);
	if (r.sinDeclarar > 0) {
		console.log(`${r.sinDeclarar} correos, RUT o teléfonos fuera del mapa quedaron enmascarados; agrégalos para reponerlos en el PDF`);
	}
	console.log('Lee cv.md completo antes de abrir Claude.');
}

const git = (...args) =>
	execFileSync('git', ['-C', CAREER_OPS, ...args], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 })
		.split('\0')
		.filter((f) => f && !/^(web\/)?(node_modules|\.next)\//.test(f));

/** Solo lo que no viene de career-ops: sus propios archivos nombran a cientos de personas. */
function archivosDelUsuario() {
	return [...new Set([...git('ls-files', '-o', '-z'), ...git('diff', '--name-only', '--diff-filter=d', '-z', 'HEAD')])];
}

function textoDe(ruta) {
	const info = lstatSync(ruta);
	if (!info.isFile() || info.size > MAX_BYTES) return null;
	if (/\.pdf$/i.test(ruta)) {
		const r = spawnSync('pdftotext', [ruta, '-'], { encoding: 'utf8', maxBuffer: MAX_BYTES });
		return r.status === 0 ? r.stdout : null;
	}
	const datos = readFileSync(ruta);
	return datos.includes(0) ? null : datos.toString('utf8');
}

function revisar() {
	const mapa = leerMapa();
	let bloquea = false;
	if (git('rev-list', '-n1', 'HEAD', '--not', '--remotes', '--tags').length > 0) {
		console.log('career-ops tiene commits locales que no se pueden revisar');
		bloquea = true;
	}
	const linea = (rel, texto) => console.log(`${Object.values(fugas(rel, mapa)).some((n) => n > 0) ? '(ruta con un dato real)' : rel}: ${texto}`);
	for (const rel of archivosDelUsuario()) {
		const texto = textoDe(path.join(CAREER_OPS, rel));
		if (texto === null) {
			linea(rel, 'no se puede revisar');
			bloquea = true;
			continue;
		}
		const f = fugas(`${rel}\n${texto}`, mapa);
		const propio = !/^(jds\/|reports\/|data\/|batch\/)/.test(rel);
		if (f.identidad > 0) linea(rel, `${f.identidad} datos de identidad`);
		if (f.entidad > 0) linea(rel, `${f.entidad} menciones a tus empleadores o estudios`);
		if (f.sueltas > 0) linea(rel, `${f.sueltas} palabras sueltas de tu nombre`);
		if (f.identidad > 0 || (propio && f.entidad + f.sueltas > 0)) bloquea = true;
	}
	console.log(bloquea ? 'revisión: hay datos reales o archivos sin revisar' : 'revisión: sin datos de identidad');
	return bloquea ? 1 : 0;
}

/** El HTML lo escribió un modelo y ya lleva los datos reales: se dibuja sin red ni otros archivos. */
function sinRed(raiz) {
	const navegadores = process.env.PLAYWRIGHT_BROWSERS_PATH || path.join(homedir(), '.cache/ms-playwright');
	return [
		'--ro-bind', '/usr', '/usr', '--ro-bind', '/etc/fonts', '/etc/fonts', '--ro-bind-try', '/etc/ld.so.cache', '/etc/ld.so.cache',
		'--symlink', 'usr/bin', '/bin', '--symlink', 'usr/lib', '/lib', '--symlink', 'usr/lib64', '/lib64',
		'--proc', '/proc', '--dev', '/dev', '--tmpfs', '/tmp',
		'--ro-bind', path.dirname(path.dirname(process.execPath)), '/opt/node',
		'--ro-bind', CAREER_OPS, '/career-ops', '--ro-bind', navegadores, '/navegadores', '--bind', raiz, '/datos',
		'--unshare-all', '--die-with-parent', '--clearenv',
		'--setenv', 'HOME', '/tmp', '--setenv', 'PATH', '/opt/node/bin:/usr/bin', '--setenv', 'LANG', 'C.UTF-8',
		'--setenv', 'PLAYWRIGHT_BROWSERS_PATH', '/navegadores', '--setenv', 'CAREER_OPS_ROOT', '/datos', '--chdir', '/datos'
	];
}

/** El archivo se adjunta a la postulación: su nombre tampoco puede llevar el ficticio. */
function nombreReal(nombre, mapa) {
	return mapa.reemplazos
		.filter((r) => r.tipo === 'nombre')
		.reduce((n, r) => n.replaceAll(enArchivo(r.ficticio), enArchivo(r.real[0])), nombre);
}

const enArchivo = (s) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/[^a-z0-9]+/g, '-');

/** La oferta sale del informe con el mismo número (`001-...`), solo si `pasar.mjs` la vinculó. */
function ofertaDe(html, pedida) {
	if (pedida !== undefined) {
		if (!/^\d+$/.test(pedida)) throw new Error('el id de la oferta debe ser un número');
		return Number(pedida);
	}
	const numero = /^(\d{3,})-/.exec(path.basename(html))?.[1];
	const informes = path.join(CAREER_OPS, 'reports');
	if (!numero || !existsSync(informes) || !existsSync(VINCULOS)) return null;
	const informe = readdirSync(informes).find((f) => f.startsWith(`${numero}-`) && f.endsWith('.md'));
	const url = informe && /^\*\*URL:\*\*\s*(\S+)/m.exec(readFileSync(path.join(informes, informe), 'utf8'))?.[1];
	const vinculos = JSON.parse(readFileSync(VINCULOS, 'utf8'));
	return url && Object.hasOwn(vinculos, url) ? vinculos[url] : null;
}

/** pandoc ignora el CSS: los títulos y separadores que el PDF dibuja con clases van como etiquetas. */
function htmlParaWord(html) {
	return html
		.replace(/<head\b[\s\S]*?<\/head>/i, '<head><meta charset="utf-8"></head>')
		.replace(/<div class="section-title">([^<]*)<\/div>/g, '<h2>$1</h2>')
		.replace(/<div class="(?:job-role|header-title)">([^<]*)<\/div>/g, '<p><em>$1</em></p>')
		.replace(/<span class="(job-company|project-title|edu-title|cert-title|skill-category)">([^<]*)<\/span>/g, '<strong>$2</strong> ')
		.replace(/<span class="(job-period|project-badge|edu-year|cert-year|cert-org)">([^<]*)<\/span>/g, ' · $2')
		.replace(/<span class="competency-tag">([^<]*)<\/span>\s*(?=<span)/g, '$1 · ')
		.replace(/(<div class="contact-row">)([\s\S]*?)(<\/div>)/, (_, a, fila, z) => a + fila.trim().replace(/(<\/(?:a|span)>)\s+(?=<(?:a|span)\b)/g, '$1 · ') + z);
}

function guardar(destino, origen) {
	const parcial = `${destino}.parcial`;
	writeFileSync(parcial, readFileSync(origen), { mode: 0o600 });
	renameSync(parcial, destino);
}

/** Compara el HTML, aún anónimo, con las fuentes del CV. Al dibujarlo ya no hay `cv.md` y no se revisaría. */
function verificarHechos(html) {
	const verificador = path.join(CAREER_OPS, 'verify-cv-facts.mjs');
	if (!existsSync(verificador)) throw new Error('career-ops no trae verify-cv-facts.mjs: actualízalo; no se generó el PDF');
	const fuentes = ['cv.md', 'article-digest.md'].map((f) => path.join(CAREER_OPS, f)).filter((f) => existsSync(f));
	if (!fuentes.some((f) => f.endsWith('cv.md'))) throw new Error('falta cv.md en career-ops: corre «cv.mjs anonimizar»');
	const r = spawnSync(process.execPath, [verificador, path.resolve(html), ...fuentes.flatMap((f) => ['--source', f])], {
		cwd: CAREER_OPS,
		encoding: 'utf8',
		maxBuffer: MAX_BYTES
	});
	const detalle = `${r.stdout ?? ''}${r.stderr ?? ''}`.trim();
	if (r.status !== 0) throw new Error(`el documento afirma algo que cv.md no respalda; no se generó el PDF\n${detalle}`);
	if (detalle) console.log(detalle);
}

function cmdRestaurar(html, pedida) {
	if (!html || !/\.html$/i.test(html)) throw new Error('uso: cv.mjs restaurar <archivo.html> [id de la oferta]');
	const mapa = leerMapa();
	verificarHechos(html);
	const r = restaurar(readFileSync(html, 'utf8'), mapa);
	if (r.pendientes > 0) throw new Error(`quedan ${r.pendientes} valores ficticios sin reponer; no se generó el PDF`);
	privado(PRIVADO);
	const oferta = ofertaDe(html, pedida);
	const carpeta = oferta === null ? SALIDA : path.join(DOCUMENTOS, String(oferta));
	if (oferta !== null) privado(DOCUMENTOS);
	privado(carpeta);
	const rel = path.relative(CAREER_OPS, path.resolve(html));
	const nombre = rel.startsWith('..') ? path.basename(html) : rel;
	const base = path.join(carpeta, nombreReal(nombre, mapa).replace(/\.html$/i, '').replace(/^output\//, '').replaceAll(path.sep, '_').replace(/[^\w.-]+/g, '-'));
	// Con la raíz normal, generate-pdf anotaría la ruta privada en data/pdf-index.tsv.
	const raiz = mkdtempSync(path.join(tmpdir(), 'radar-cv-'));
	try {
		const entrada = path.join(raiz, 'cv.html');
		escribirPrivado(entrada, r.texto);
		const pdf = path.join(raiz, 'cv.pdf');
		const g = spawnSync(
			'bwrap',
			[...sinRed(raiz), '/opt/node/bin/node', '/career-ops/generate-pdf.mjs', '/datos/cv.html', '/datos/cv.pdf', '--format=a4', `--max-pages=${MAX_PAGINAS}`, ...(/cover|carta/i.test(base) ? ['--kind=cover'] : [])],
			{ encoding: 'utf8' }
		);
		if (g.status !== 0 || !existsSync(pdf)) {
			privado(SALIDA);
			const log = path.join(SALIDA, 'generate-pdf.log');
			escribirPrivado(log, `${g.stdout ?? ''}${g.stderr ?? ''}`);
			throw new Error(`generate-pdf falló; detalle en ${log} (puede tener datos reales)`);
		}
		// --sandbox: pandoc no abre archivos ni direcciones que nombre el HTML.
		escribirPrivado(entrada, htmlParaWord(r.texto));
		const docx = path.join(raiz, 'cv.docx');
		const w = spawnSync('pandoc', ['--sandbox', '-f', 'html', '-t', 'docx', '-o', docx, entrada], { encoding: 'utf8' });
		if (w.status !== 0) throw new Error('pandoc no pudo generar el DOCX');
		guardar(`${base}.pdf`, pdf);
		guardar(`${base}.docx`, docx);
	} finally {
		rmSync(raiz, { recursive: true, force: true });
	}
	const paginas = /^Pages:\s+(\d+)/m.exec(spawnSync('pdfinfo', [`${base}.pdf`], { encoding: 'utf8' }).stdout ?? '')?.[1] ?? '?';
	console.log(`PDF (${paginas} páginas) y DOCX con tus datos, en ${carpeta}`);
	if (oferta === null) console.log('Sin oferta de radar vinculada: agrega su id al final para verlos en la ficha.');
}

const [orden, arg, id] = process.argv.slice(2);
try {
	if (orden === 'plantilla') plantilla();
	else if (orden === 'anonimizar') cmdAnonimizar();
	else if (orden === 'revisar') process.exitCode = revisar();
	else if (orden === 'restaurar') cmdRestaurar(arg, id);
	else throw new Error('uso: cv.mjs plantilla | anonimizar | revisar | restaurar <archivo.html> [id]');
} catch (err) {
	console.error(`error: ${err.message}`);
	process.exitCode = 2;
}
