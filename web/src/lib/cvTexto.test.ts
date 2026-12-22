import { describe, expect, it } from 'vitest';
import { ErrorCv, MAX_BYTES, leerCv, pareceEscaneado, htmlATexto, unirTrozos } from './cvTexto.ts';

describe('ErrorCv y límites', () => {
	it('define MAX_BYTES en 5 MB y ErrorCv hereda de Error', () => {
		expect(MAX_BYTES).toBe(5 * 1024 * 1024);
		const err = new ErrorCv('mensaje');
		expect(err).toBeInstanceOf(Error);
		expect(err).toBeInstanceOf(ErrorCv);
		expect(err.name).toBe('ErrorCv');
		expect(err.message).toBe('mensaje');
	});
});

describe('pareceEscaneado', () => {
	it('exige al menos 100 letras o dígitos por página en promedio', () => {
		expect(pareceEscaneado('', 1)).toBe(true);
		expect(pareceEscaneado('   • — | \n '.repeat(40), 1)).toBe(true);
		expect(pareceEscaneado('á'.repeat(99), 1)).toBe(true);
		expect(pareceEscaneado('á'.repeat(100), 1)).toBe(false);
		expect(pareceEscaneado('7'.repeat(100), 1)).toBe(false);
		expect(pareceEscaneado('ñ'.repeat(199), 2)).toBe(true);
		expect(pareceEscaneado('ñ'.repeat(200), 2)).toBe(false);
		expect(pareceEscaneado('texto', 0)).toBe(true);
	});
});

describe('leerCv validaciones', () => {
	it('rechaza archivos sobre 5 MB antes de revisar la extensión', async () => {
		const grande = new File([new Uint8Array(MAX_BYTES + 1)], 'notas.txt');
		await expect(leerCv(grande)).rejects.toMatchObject({
			name: 'ErrorCv',
			message: 'El archivo pasa de 5 MB.'
		});
	});

	it('rechaza extensiones distintas de PDF y DOCX', async () => {
		for (const nombre of ['cv.txt', 'cv.doc', 'cv']) {
			const archivo = new File(['hola'], nombre);
			await expect(leerCv(archivo)).rejects.toMatchObject({
				name: 'ErrorCv',
				message: 'Usa un archivo PDF o DOCX, o pega el texto.'
			});
		}
	});
});

it('htmlATexto conserva los saltos de línea suaves y decodifica una sola vez', () => {
	expect(htmlATexto('<p>Mesa de Ayuda<br />Antofagasta</p><p>I&amp;D &amp;lt;b&gt;</p>')).toBe(
		'Mesa de Ayuda\nAntofagasta\nI&D &lt;b>\n'
	);
});

it('unirTrozos separa celdas y líneas, no letras contiguas', () => {
	const t = (str: string, x: number, width: number, y = 100) => ({
		str,
		hasEOL: false,
		transform: [10, 0, 0, 10, x, y],
		width,
		height: 10
	});
	expect(unirTrozos([t('ana@correo.cl', 0, 60), t('2024', 200, 20)])).toBe('ana@correo.cl 2024');
	expect(unirTrozos([t('Sopor', 0, 25), t('te', 25, 10)])).toBe('Soporte');
	expect(unirTrozos([t('Perfil', 0, 30), t('Soporte', 0, 30, 80)])).toBe('Perfil\nSoporte');
});
