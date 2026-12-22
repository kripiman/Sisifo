import { homedir } from 'node:os';
import path from 'node:path';

const repo = path.resolve(import.meta.dirname, '../..');

export const CAREER_OPS = path.resolve(process.env.CAREER_OPS_DIR || path.join(repo, '../career-ops'));
export const PRIVADO = path.resolve(
	process.env.RADAR_CV_PRIVADO || path.join(homedir(), '.config/radar-empleo/career-ops')
);
/** Junto a la base de radar: `radar serve` muestra cada carpeta en su oferta. */
export const DOCUMENTOS = path.resolve(
	process.env.RADAR_DOCUMENTOS || path.join(homedir(), '.config/radar-empleo/data/documentos')
);
/** URL del aviso -> id de la oferta en radar. */
export const VINCULOS = path.join(PRIVADO, 'ofertas.json');
export const RADAR_URL = process.env.RADAR_URL || 'http://127.0.0.1:8787';
