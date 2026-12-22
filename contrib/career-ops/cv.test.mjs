import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { after, test } from 'node:test';
import { anonimizar, contar, fugas, restaurar, validarMapa } from './anonimo.mjs';
import { aviso } from './pasar.mjs';

const mapa = {
	reemplazos: [
		{ tipo: 'nombre', real: ['Rocío Peñaloza Ibáñez', 'Rocío Peñaloza'], ficticio: 'Alexis Anonimov' },
		{ tipo: 'contacto', real: ['rocio.p@ejemplo.cl'], ficticio: 'correo@anonimo.invalid' },
		{ tipo: 'contacto', real: ['+56 9 8765 4321'], ficticio: '+56 9 0000 0000' },
		{ tipo: 'contacto', real: ['12.345.678-5'], ficticio: '1.111.111-4' },
		{ tipo: 'entidad', real: ['Cines Órbita & Cía', 'Órbita'], ficticio: 'Cadena de cines Vandor' }
	]
};
const temporales = [];
const temporal = () => {
	const d = mkdtempSync(path.join(tmpdir(), 'radar-cv-test-'));
	temporales.push(d);
	return d;
};
after(() => temporales.forEach((d) => rmSync(d, { recursive: true, force: true })));

test('reemplaza variantes de tildes, mayúsculas, formato y separadores', () => {
	for (const s of ['ROCIO PEÑALOZA IBAÑEZ', '**Rocío** **Peñaloza**', 'Rocío\nPeñaloza', 'Rocío\u00a0Peñaloza', 'Rocío Peñaloza'.normalize('NFD')]) {
		const r = anonimizar(`# ${s}`, mapa);
		assert.equal(r.reemplazos, 1, s);
		assert.match(r.texto, /Alexis Anonimov/);
		assert.equal(r.quedan + r.sueltas, 0);
	}
	for (const s of ['+56987654321', '9 8765 4321', '(+56) 9-8765-4321', '56 9 8765 4321', '09 8765 4321', '0056987654321', '12345678-5', '12.345.678']) {
		assert.equal(anonimizar(s, mapa).reemplazos, 1, s);
	}
	assert.equal(anonimizar('Cines Orbita &amp; Cia', mapa).texto, 'Cadena de cines Vandor');
});

test('no toca palabras que solo contienen un valor', () => {
	assert.equal(anonimizar('Orbitales y exorbita', mapa).reemplazos, 0);
	assert.equal(anonimizar('Folio 1987654321', mapa).reemplazos, 0);
});

test('avisa de apellidos sueltos y enmascara contactos sin declarar', () => {
	assert.equal(anonimizar('Informe de Ibáñez', mapa).sueltas, 1);
	const r = anonimizar('otra@persona.cl y rocio.p@ejemplo.cl', mapa);
	assert.equal(r.texto, '[correo] y correo@anonimo.invalid');
	assert.equal(r.sinDeclarar, 1);
});

test('encuentra datos con %XX en URL', () => {
	assert.equal(contar('https://x.cl/Roc%C3%ADo-Pe%C3%B1aloza', ['Rocío Peñaloza']), 1);
});

test('encuentra datos con entidades y etiquetas HTML', () => {
	for (const s of ['Roc&iacute;o Pe&ntilde;aloza', 'Roc&#237;o&nbsp;Pe&#xf1;aloza', '<b>Rocío</b> <span class="x">Peñaloza</span>', '<p>Rocío</p><p>Peñaloza</p>']) {
		assert.ok(fugas(s, mapa).identidad > 0, s);
	}
	assert.equal(restaurar('<b>Cadena</b> de cines&nbsp;Vandor', mapa).pendientes > 0, true);
	assert.equal(restaurar('Cadena de cines&nbsp;Vandor', mapa).texto, 'Cines Órbita &amp; Cía');
});

test('un empleador ficticio abreviado queda pendiente', () => {
	assert.equal(restaurar('En Vandor atendí tickets', mapa).pendientes, 1);
	assert.equal(restaurar('una cadena de cines a cargo', mapa).pendientes, 0);
});

test('ida y vuelta', () => {
	const original = '<h1>Rocío Peñaloza Ibáñez</h1><a href="tel:+56987654321">+56 9 8765 4321</a> <a href="mailto:rocio.p@ejemplo.cl">rocio.p@ejemplo.cl</a> Cines Órbita &amp; Cía';
	const anonimo = anonimizar(original, mapa);
	assert.equal(anonimo.quedan, 0);
	const vuelta = restaurar(anonimo.texto, mapa);
	assert.equal(vuelta.pendientes, 0);
	assert.equal(vuelta.texto, original);
	assert.match(restaurar('<a href="tel:+56900000000">', mapa).texto, /tel:\+56987654321"/);
	assert.equal(restaurar('https://wa.me/56900000000', mapa).texto, 'https://wa.me/56987654321');
});

test('restaurar informa ficticios parciales y máscaras', () => {
	assert.equal(restaurar('Atentamente, Alexis', mapa).pendientes, 1);
	assert.equal(restaurar('[teléfono]', mapa).pendientes, 1);
});

test('separa identidad de entidades', () => {
	assert.deepEqual(fugas('Órbita busca soporte', mapa), { identidad: 0, entidad: 1, sueltas: 0 });
	assert.equal(fugas('Peñaloza Ibáñez, Rocío', mapa).identidad > 0, true);
	assert.deepEqual(fugas('Contacto: Rocío Soto', mapa), { identidad: 0, entidad: 0, sueltas: 1 });
});

test('validarMapa rechaza sin citar valores', () => {
	const con = (r) => ({ reemplazos: [...mapa.reemplazos, r] });
	const malos = [
		{ tipo: 'otro', real: ['Secreto'], ficticio: 'Grupo Equinox' },
		{ tipo: 'entidad', real: ['COMPLETAR Secreto'], ficticio: 'Grupo Equinox' },
		{ tipo: 'entidad', real: ['Secreto'], ficticio: 'Alexis Anonimov' },
		{ tipo: 'entidad', real: ['Secreto'], ficticio: 'Grupo Secreto' },
		{ tipo: 'entidad', real: [''], ficticio: 'Grupo Equinox' }
	];
	for (const m of malos) {
		assert.throws(() => validarMapa(con(m)), (e) => !e.message.includes('Secreto'));
	}
	assert.throws(() => validarMapa(con({ tipo: 'contacto', real: ['https://x.cl/secreto'], ficticio: 'x.cl/anonimov' })));
	assert.throws(() => validarMapa(con({ tipo: 'nombre', real: ['Alexis Soto'], ficticio: 'Pedro Vandoria' })));
	assert.equal(validarMapa(mapa), mapa);
});

function escenario(cv) {
	const dir = temporal();
	const carpeta = path.join(dir, 'career-ops');
	const privado = path.join(dir, 'privado');
	mkdirSync(carpeta);
	mkdirSync(privado);
	execFileSync('git', ['init', '-q', carpeta]);
	execFileSync('git', ['-C', carpeta, '-c', 'user.name=x', '-c', 'user.email=x@x.invalid', '-c', 'commit.gpgsign=false', '-c', 'core.hooksPath=/dev/null', 'commit', '-q', '--allow-empty', '-m', 'x']);
	execFileSync('git', ['-C', carpeta, '-c', 'tag.gpgsign=false', 'tag', 'base']);
	writeFileSync(path.join(dir, 'cv.md'), cv);
	writeFileSync(path.join(privado, 'mapa.json'), JSON.stringify({ ...mapa, cv: path.join(dir, 'cv.md') }));
	const correr = (...args) => {
		const r = spawnSync(process.execPath, [path.join(import.meta.dirname, 'cv.mjs'), ...args], {
			encoding: 'utf8',
			env: { ...process.env, CAREER_OPS_DIR: carpeta, RADAR_CV_PRIVADO: privado }
		});
		assert.doesNotMatch(r.stdout + r.stderr, /Pe[nñ]aloza|87654321|rocio\.p/i);
		return r;
	};
	return { carpeta, privado, correr };
}

test('anonimizar no escribe cv.md si queda un dato', () => {
	const { carpeta, correr } = escenario('Rocío Peñaloza\nFamilia Ibáñez');
	assert.equal(correr('anonimizar').status, 2);
	assert.equal(existsSync(path.join(carpeta, 'cv.md')), false);
});

test('revisar bloquea identidad en contenido, rutas y binarios, no empleadores en avisos', () => {
	const { carpeta, correr } = escenario('Rocío Peñaloza, Órbita');
	assert.equal(correr('anonimizar').status, 0);
	mkdirSync(path.join(carpeta, 'jds'));
	writeFileSync(path.join(carpeta, 'jds/aviso.md'), 'Órbita busca soporte');
	assert.equal(correr('revisar').status, 0);
	for (const [nombre, datos] of [
		['nota.md', 'rocio penaloza'],
		['cv-rocio-penaloza.md', ''],
		['cv.docx', Buffer.from([80, 75, 0, 1])],
		['article-digest.md', 'Órbita'],
		['data/node_modules/x.md', 'rocio penaloza']
	]) {
		const ruta = path.join(carpeta, nombre);
		mkdirSync(path.dirname(ruta), { recursive: true });
		writeFileSync(ruta, datos);
		assert.equal(correr('revisar').status, 1, nombre);
		rmSync(ruta);
	}
});

test('revisar bloquea commits locales y anonimizar respalda cv.md', () => {
	const { carpeta, privado, correr } = escenario('Rocío Peñaloza');
	writeFileSync(path.join(carpeta, 'cv.md'), 'previo');
	assert.equal(correr('anonimizar').status, 0);
	assert.equal(readdirSync(privado).filter((f) => f.startsWith('cv-anterior-')).length, 1);
	assert.equal(correr('revisar').status, 0);
	execFileSync('git', ['-C', carpeta, '-c', 'user.name=x', '-c', 'user.email=x@x.invalid', '-c', 'commit.gpgsign=false', 'commit', '-q', '--allow-empty', '--no-verify', '-m', 'y']);
	assert.equal(correr('revisar').status, 1);
});

test('un archivo hostil no cuelga la revisión', () => {
	const inicio = performance.now();
	for (const t of [' '.repeat(1e6), '5 6 9 8 '.repeat(120_000), '<'.repeat(3e5), `rocio${'-'.repeat(1e6)}`]) fugas(t, mapa);
	assert.ok(performance.now() - inicio < 10_000);
});

test('restaurar no genera documentos si un hecho no está en cv.md', () => {
	const { carpeta, privado, correr } = escenario('Rocío Peñaloza');
	const html = path.join(carpeta, 'cv.html');
	writeFileSync(html, '<p>Alexis Anonimov redujo 87% los tickets</p>');
	assert.match(correr('restaurar', html).stderr, /verify-cv-facts/);
	// Doble del verificador de career-ops: falla si una cifra del documento no está en la fuente.
	writeFileSync(
		path.join(carpeta, 'verify-cv-facts.mjs'),
		`import { readFileSync } from 'node:fs';
const [doc, opcion, fuente] = process.argv.slice(2);
const cifra = /\\d+%/.exec(readFileSync(doc, 'utf8'))[0];
if (opcion !== '--source' || !readFileSync(fuente, 'utf8').includes(cifra)) { console.error(cifra); process.exitCode = 1; }`
	);
	assert.match(correr('restaurar', html).stderr, /falta cv\.md/);
	assert.equal(correr('anonimizar').status, 0);
	const r = correr('restaurar', html);
	assert.equal(r.status, 2);
	assert.match(r.stderr, /no respalda[\s\S]*87%/);
	assert.equal(existsSync(path.join(privado, 'salida')), false);
});

test('restaurar conserva los documentos anteriores si falla al generar', () => {
	const { carpeta, privado, correr } = escenario('Rocío Peñaloza');
	assert.equal(correr('anonimizar').status, 0);
	writeFileSync(path.join(carpeta, 'verify-cv-facts.mjs'), '');
	mkdirSync(path.join(carpeta, 'output'));
	const html = path.join(carpeta, 'output/cv.html');
	writeFileSync(html, '<p>Alexis Anonimov</p>');
	const salida = path.join(privado, 'salida');
	mkdirSync(salida);
	for (const ext of ['pdf', 'docx']) writeFileSync(path.join(salida, `cv.${ext}`), 'anterior');
	// Sin generate-pdf.mjs en la carpeta, generar falla.
	assert.match(correr('restaurar', html).stderr, /generate-pdf falló/);
	for (const ext of ['pdf', 'docx']) assert.equal(readFileSync(path.join(salida, `cv.${ext}`), 'utf8'), 'anterior');
});

test('particulas del nombre no bloquean', () => {
	const m = { reemplazos: [{ tipo: 'nombre', real: ['Juan de los Rios'], ficticio: 'Alexis Anonimov' }] };
	assert.equal(anonimizar('Juan de los Rios. Soporte a los usuarios', m).sueltas, 0);
});

test('plantilla queda privada, incompleta y no pisa la existente', () => {
	const { privado, correr } = escenario('x');
	assert.equal(correr('plantilla').status, 2);
	rmSync(path.join(privado, 'mapa.json'));
	assert.equal(correr('plantilla').status, 0);
	assert.equal(statSync(path.join(privado, 'mapa.json')).mode & 0o777, 0o600);
	assert.match(readFileSync(path.join(privado, 'mapa.json'), 'utf8'), /COMPLETAR/);
	assert.equal(correr('anonimizar').status, 2);
});

test('el aviso no lleva datos de la postulación ni pasa por un shell', () => {
	const o = { url: 'https://x.cl/1', title: '$(touch /tmp/x) "TI"', company: '--commit', description: 'Texto `id`', notes: 'NOTA', contacto: 'CONTACTO', cv_version: 'CVX' };
	const r = aviso(o);
	assert.ok(r.args.includes('--company=--commit'));
	assert.ok(r.args.includes('--role=$(touch /tmp/x) "TI"'));
	assert.doesNotMatch(JSON.stringify(r), /NOTA|CONTACTO|CVX/);
	assert.throws(() => aviso({ ...o, url: 'file:///etc/passwd' }));
	assert.throws(() => aviso({ ...o, description: ' ' }));
});
