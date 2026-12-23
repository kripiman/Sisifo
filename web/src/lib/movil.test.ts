// @ts-expect-error: el proyecto no usa @types/node; Vitest corre en Node.
import { readFileSync } from 'node:fs';
import { expect, test } from 'vitest';
import { ACOSTADO } from './movil.ts';

// Una `@media` no acepta variables: el CSS copia la consulta.
test.each(['./Topbar.svelte', './BarraInferior.svelte', '../routes/+page.svelte'])(
	'%s usa la misma consulta de teléfono acostado',
	(archivo) => {
		const fuente = readFileSync(new URL(archivo, import.meta.url), 'utf8');
		expect(fuente).toContain(`@media ${ACOSTADO} {`);
	}
);
