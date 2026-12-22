#!/usr/bin/env node
import { execFileSync } from 'node:child_process';
import { existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { CAREER_OPS, PRIVADO, RADAR_URL, VINCULOS } from './rutas.mjs';

const USO = 'uso: pasar.mjs <id>... | --top N';
const MAX_TOP = 50;
const MAX_LISTA = 500;

/** Solo datos del aviso: notas, contacto y ficha de postulación no salen de radar. */
export function aviso(o) {
	const url = new URL(o.url);
	if (!['http:', 'https:'].includes(url.protocol)) throw new Error('URL no es http ni https');
	if (!o.description?.trim()) throw new Error('sin descripción guardada');
	const zona = [o.city, o.region, o.modality].filter(Boolean).join(', ');
	const montos = [o.salary_min, o.salary_max].filter((n) => n != null).join(' - ');
	const lineas = [
		zona && `Ubicación: ${zona}`,
		montos && `Sueldo: ${montos} ${o.salary_currency ?? ''}`.trim(),
		o.shift && `Jornada: ${o.shift}`,
		o.contract_type && `Contrato: ${o.contract_type}`,
		o.expires_at && `Cierra: ${o.expires_at}`
	].filter(Boolean);
	return {
		args: [`--url=${o.url}`, `--company=${o.company || 'Confidencial'}`, `--role=${o.title}`, '--json'],
		texto: `${lineas.join('\n')}\n\n${o.description.trim()}\n`
	};
}

async function leer(ruta) {
	const r = await fetch(new URL(ruta, RADAR_URL), { signal: AbortSignal.timeout(15_000) });
	if (!r.ok) throw new Error(`radar respondió ${r.status}`);
	return r.json();
}

async function elegir(args) {
	if (args[0] === '--top') {
		const n = Number(args[1]);
		if (args.length !== 2 || !Number.isInteger(n) || n < 1 || n > MAX_TOP) throw new Error(`${USO} (N de 1 a ${MAX_TOP})`);
		const lista = await leer(`/api/listings?status=nueva&filtered=false&sort=prioridad&limit=${MAX_LISTA}`);
		return { ids: lista.map((o) => o.id), tope: n };
	}
	if (args.length === 0 || !args.every((a) => /^\d+$/.test(a))) throw new Error(USO);
	return { ids: args, tope: args.length };
}

/** Claude escribe en estas carpetas: un enlace ahí mandaría la escritura a otro lugar. */
function sinEnlaces() {
	for (const dir of ['data', 'jds'].map((d) => path.join(CAREER_OPS, d))) {
		const enlace =
			lstatSync(dir).isSymbolicLink() ||
			readdirSync(dir, { recursive: true, withFileTypes: true }).some((e) => e.isSymbolicLink());
		if (enlace) throw new Error(`hay un enlace simbólico en ${dir}`);
	}
}

/** `restaurar` deja cada documento en la oferta de su aviso. */
function vincular(url, id) {
	mkdirSync(PRIVADO, { recursive: true, mode: 0o700 });
	const vinculos = existsSync(VINCULOS) ? JSON.parse(readFileSync(VINCULOS, 'utf8')) : {};
	vinculos[url] = Number(id);
	writeFileSync(VINCULOS, `${JSON.stringify(vinculos, null, 2)}\n`, { mode: 0o600 });
}

async function main(args) {
	sinEnlaces();
	const { ids, tope } = await elegir(args);
	const top = args[0] === '--top';
	let fallas = 0;
	let nuevas = 0;
	for (const id of ids) {
		if (nuevas >= tope || fallas >= tope) break;
		try {
			const { oferta } = await leer(`/api/listings/${id}`);
			const { args: opciones, texto } = aviso(oferta);
			const salida = execFileSync(process.execPath, [path.join(CAREER_OPS, 'capture-jd.mjs'), ...opciones], {
				cwd: CAREER_OPS,
				input: texto,
				stdio: ['pipe', 'pipe', 'pipe']
			});
			vincular(oferta.url, id);
			if (JSON.parse(salida).duplicate) {
				if (!top) console.log(`${id}: ya estaba en career-ops`);
				continue;
			}
			nuevas += 1;
			console.log(`${id}: en la bandeja de career-ops`);
		} catch (err) {
			fallas += 1;
			console.error(`${id}: ${err.stderr?.toString().trim() || err.message}`);
		}
	}
	console.log(`${nuevas} nuevas`);
	return fallas > 0 ? 1 : 0;
}

if (import.meta.main ?? process.argv[1] === import.meta.filename) {
	main(process.argv.slice(2)).then(
		(codigo) => (process.exitCode = codigo),
		(err) => {
			console.error(`error: ${err.message}`);
			process.exitCode = 2;
		}
	);
}
