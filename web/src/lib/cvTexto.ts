export const MAX_BYTES = 5 * 1024 * 1024;
const MAX_PAGINAS = 20;
const MIN_ALFANUM_POR_PAGINA = 100;
const ALFANUM = /[\p{L}\p{N}]/gu;

export class ErrorCv extends Error {
	constructor(mensaje: string) {
		super(mensaje);
		this.name = 'ErrorCv';
	}
}

export function pareceEscaneado(texto: string, paginas: number): boolean {
	if (paginas <= 0) return true;
	const cantidad = texto.match(ALFANUM)?.length ?? 0;
	return cantidad / paginas < MIN_ALFANUM_POR_PAGINA;
}

function esErrorClavePdf(err: unknown): boolean {
	return (
		typeof err === 'object' && err !== null && 'name' in err && err.name === 'PasswordException'
	);
}

export interface TrozoPdf {
	str: string;
	hasEOL: boolean;
	transform: number[];
	width: number;
	height: number;
}

/** Celdas y columnas llegan como trozos sin espacio entre ellos: «correo@x.cl» + «2024». */
export function unirTrozos(trozos: TrozoPdf[]): string {
	let texto = '';
	let previo: TrozoPdf | null = null;
	for (const t of trozos) {
		if (previo && !previo.hasEOL && t.str && !/\s$/.test(texto) && !/^\s/.test(t.str)) {
			const salto = Math.abs(t.transform[4] - (previo.transform[4] + previo.width));
			const otraLinea = Math.abs(t.transform[5] - previo.transform[5]) > t.height / 2;
			if (otraLinea) texto += '\n';
			else if (salto > t.height * 0.2) texto += ' ';
		}
		texto += t.str + (t.hasEOL ? '\n' : '');
		previo = t;
	}
	return texto;
}

async function leerPdf(archivo: File): Promise<string> {
	let tarea: { destroy: () => Promise<void> } | null = null;
	let texto: string;
	let paginas: number;
	try {
		const [pdfjs, worker] = await Promise.all([
			import('pdfjs-dist/legacy/build/pdf.mjs'),
			import('pdfjs-dist/legacy/build/pdf.worker.min.mjs?url')
		]);
		pdfjs.GlobalWorkerOptions.workerSrc = worker.default;
		const data = new Uint8Array(await archivo.arrayBuffer());
		const carga = pdfjs.getDocument({ data });
		tarea = carga;
		const doc = await carga.promise;
		paginas = Math.min(doc.numPages, MAX_PAGINAS);
		const hojas: string[] = [];
		for (let i = 1; i <= paginas; i++) {
			const pagina = await doc.getPage(i);
			const contenido = await pagina.getTextContent();
			hojas.push(unirTrozos(contenido.items.filter((item) => 'str' in item)));
		}
		texto = hojas.join('\n');
	} catch (err) {
		if (esErrorClavePdf(err)) {
			throw new ErrorCv('El PDF tiene contraseña; quítala o pega el texto.');
		}
		throw new ErrorCv('No se pudo leer el archivo; pega el texto.');
	} finally {
		if (tarea) {
			try {
				await tarea.destroy();
			} catch {}
		}
	}

	if (pareceEscaneado(texto, paginas)) {
		throw new ErrorCv('Este PDF parece escaneado; sube un DOCX o pega el texto.');
	}
	return texto;
}

const ENTIDADES: Record<string, string> = {
	'&lt;': '<',
	'&gt;': '>',
	'&quot;': '"',
	'&amp;': '&'
};

/** El texto plano de mammoth pega las líneas separadas con Mayús+Intro; el HTML las conserva. */
export function htmlATexto(html: string): string {
	return html
		.replace(/<br\s*\/?>|<\/(?:p|li|h[1-6]|td|th|tr)>/g, '\n')
		.replace(/<[^>]*>/g, '')
		.replace(/&(?:lt|gt|quot|amp);/g, (e) => ENTIDADES[e])
		.replace(/\n{3,}/g, '\n\n');
}

async function leerDocx(archivo: File): Promise<string> {
	let texto: string;
	try {
		const mammoth = await import('mammoth');
		const arrayBuffer = await archivo.arrayBuffer();
		const sinImagenes = mammoth.images.imgElement(async () => ({ src: '' }));
		const { value } = await mammoth.convertToHtml({ arrayBuffer }, { convertImage: sinImagenes });
		texto = htmlATexto(value);
	} catch {
		throw new ErrorCv('No se pudo leer el archivo; pega el texto.');
	}

	if (!texto.trim()) {
		throw new ErrorCv('El documento no tiene texto; pega el texto.');
	}
	return texto;
}

export async function leerCv(archivo: File): Promise<string> {
	if (archivo.size > MAX_BYTES) {
		throw new ErrorCv('El archivo pasa de 5 MB.');
	}
	const nombre = archivo.name.toLowerCase();
	if (nombre.endsWith('.pdf')) return leerPdf(archivo);
	if (nombre.endsWith('.docx')) return leerDocx(archivo);
	throw new ErrorCv('Usa un archivo PDF o DOCX, o pega el texto.');
}
