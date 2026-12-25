import type { Stats } from './api.ts';
import type { Textos } from './i18n/es/index.ts';

type Ocultas = Textos['listado']['ocultas'];

/** Cuántas ofertas dejó fuera el filtro y por qué. Vacío si no ocultó ninguna. */
export function resumenOcultas(
	stats: Pick<Stats, 'filtradas' | 'filtradas_rubro' | 'filtradas_motivos'>,
	t: Ocultas
): string {
	const otras = stats.filtradas - stats.filtradas_rubro;
	if (stats.filtradas_rubro === 0) return otras > 0 ? t.soloOtras(otras) : '';
	const motivos: Record<string, ((n: number) => string) | undefined> = t.motivos;
	const partes = stats.filtradas_motivos.map(([motivo, n]) =>
		(motivos[motivo] ?? t.motivos.cargo)(n)
	);
	const tuyas = t.tuyas(stats.filtradas_rubro, partes.join(', '));
	return otras > 0 ? `${tuyas} ${t.otras(otras)}` : tuyas;
}
