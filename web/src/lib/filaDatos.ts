import type { Listing, ListingStatus } from './api.ts';
import { formatLocation, formatModality, formatSource, normalizarEmpresa } from './format.ts';

export interface Segmento {
	texto: string;
	clase?: 'empresa' | 'riesgo' | 'deseable';
	titulo?: string;
	/** Visible también en la fila móvil, que solo muestra empresa, lugar y modalidad. */
	movil?: boolean;
}

export const SIGUIENTE: Partial<
	Record<ListingStatus, { etiqueta: string; estado: ListingStatus }>
> = {
	nueva: { etiqueta: 'Marcar postulada', estado: 'postulada' },
	vista: { etiqueta: 'Marcar postulada', estado: 'postulada' },
	postulada: { etiqueta: 'Marcar entrevista', estado: 'entrevista' },
	entrevista: { etiqueta: 'Marcar oferta', estado: 'oferta' },
	oferta: { etiqueta: 'Marcar aceptada', estado: 'aceptada' },
	descartada: { etiqueta: 'Volver a nuevas', estado: 'nueva' }
};

const APAGADAS: readonly ListingStatus[] = ['descartada', 'rechazada', 'cerrada'];
const POSTULADA_O_POSTERIOR: readonly ListingStatus[] = [
	'postulada',
	'entrevista',
	'oferta',
	'aceptada',
	'rechazada'
];

export function esApagada(listing: Listing): boolean {
	return !listing.filtered && APAGADAS.includes(listing.status);
}

export function mostrarYaPostulaste(listing: Listing): boolean {
	return listing.postulaste_empresa && !POSTULADA_O_POSTERIOR.includes(listing.status);
}

export function segmentosMeta(listing: Listing): Segmento[] {
	const r = listing.requirements;
	const modalidad = formatModality(listing.modality);
	const lugarBruto = formatLocation(listing.city, listing.region);
	const lugar =
		lugarBruto && modalidad && normalizarEmpresa(lugarBruto) === normalizarEmpresa(modalidad)
			? null
			: lugarBruto;

	const lista: Segmento[] = [];
	if (listing.company) lista.push({ texto: listing.company, clase: 'empresa', movil: true });
	if (lugar) lista.push({ texto: lugar, movil: true });
	if (modalidad) lista.push({ texto: modalidad, movil: true });
	if (listing.shift) lista.push({ texto: `Turno ${listing.shift}` });
	lista.push({
		texto: formatSource(listing.source),
		titulo: listing.is_original ? 'Aviso original' : undefined
	});
	if (r.driver_license === 'excluyente') {
		lista.push({ texto: 'Licencia excluyente', clase: 'riesgo', movil: true });
	} else if (r.driver_license === 'deseable') {
		lista.push({ texto: 'Licencia deseable', clase: 'deseable' });
	} else if (r.driver_license) {
		lista.push({ texto: 'Licencia' });
	}
	if (r.years_experience !== null) {
		const n = r.years_experience;
		lista.push({ texto: `${n}+ ${n === 1 ? 'año' : 'años'}`, titulo: 'Experiencia pedida' });
	}
	if (r.english) lista.push({ texto: 'Inglés' });
	if (r.high_altitude) lista.push({ texto: 'Altura geográfica' });
	return lista;
}
