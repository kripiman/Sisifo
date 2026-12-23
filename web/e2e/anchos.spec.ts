import { expect, test, type Page } from '@playwright/test';

interface Extra {
	alerta?: { corridas: number; racha: number; ultimo_error: string | null };
	ofertas?: number;
}

/** Contadores y ofertas con textos largos, que es donde la pantalla se aprieta. */
async function simular(page: Page, extra: Extra = {}): Promise<Extra> {
	await page.route('**/api/listings?*', async (ruta) => {
		const respuesta = await ruta.fetch();
		const [base] = await respuesta.json();
		const ofertas = Array.from({ length: extra.ofertas ?? 8 }, (_, i) => ({
			...base,
			id: 1000 + i,
			title:
				i % 2 ? 'Técnico de soporte' : 'Analista de mesa de ayuda y soporte a usuarios nivel 1',
			salary_min: 1200000,
			salary_max: 1500000,
			salary_currency: 'CLP',
			salary_kind: 'explicito',
			postulaste_empresa: true,
			company: 'Servicios Tecnológicos y Mantención Integral del Norte Grande Limitada'
		}));
		await ruta.fulfill({ response: respuesta, json: ofertas });
	});
	await page.route('**/api/stats', async (ruta) => {
		const respuesta = await ruta.fetch();
		const stats = {
			...(await respuesta.json()),
			ultima_ejecucion: new Date(Date.now() - 59 * 60_000).toISOString(),
			tasa_respuesta: 0.12,
			respondidas: 16,
			postulaciones: 134,
			alertas_fuentes: extra.alerta ? [{ fuente: 'bne', ...extra.alerta }] : []
		};
		await ruta.fulfill({ response: respuesta, json: stats });
	});
	return extra;
}

test('la fila deja leer el título y «Ya postulaste aquí» en anchos intermedios', async ({
	page
}) => {
	await simular(page);
	await page.goto('/');
	const fila = page.getByRole('article').first();
	const titulo = fila.getByRole('button', { name: /^Analista de mesa/ });
	for (const width of [640, 700, 760, 899]) {
		await page.setViewportSize({ width, height: 800 });
		expect((await titulo.boundingBox())!.width, `a ${width} px`).toBeGreaterThan(300);
	}
	for (const width of [320, 640, 1280]) {
		await page.setViewportSize({ width, height: 800 });
		await expect(fila.getByText('Ya postulaste aquí')).toBeInViewport({ ratio: 1 });
		const cabe = await fila.getByText('Ya postulaste aquí').evaluate((el) => {
			const texto = el.getBoundingClientRect();
			const linea = el.closest('p')!.getBoundingClientRect();
			return texto.right <= linea.right + 1 && texto.bottom <= linea.bottom + 1;
		});
		expect(cabe, `a ${width} px`).toBe(true);
	}
});

test.describe('con el dedo', () => {
	test.use({ hasTouch: true });

	test('«Marcar postulada» y «⋯» no se tocan', async ({ page }) => {
		await simular(page);
		await page.goto('/');
		for (const width of [320, 360, 407]) {
			await page.setViewportSize({ width, height: 800 });
			for (const i of [0, 1]) {
				const fila = page.getByRole('article').nth(i);
				const menu = (await fila.getByRole('button', { name: 'Más acciones' }).boundingBox())!;
				const marcar = (await fila
					.getByRole('button', { name: 'Marcar postulada' })
					.boundingBox())!;
				expect(marcar.y - (menu.y + menu.height), `a ${width} px`).toBeGreaterThanOrEqual(8);
				// La zona táctil del botón, más grande que lo que se ve, tampoco invade el menú.
				const x = menu.x + menu.width / 2;
				const zona = await page.evaluate(
					([px, py]) => document.elementFromPoint(px, py)?.closest('button')?.textContent?.trim(),
					[x, menu.y + menu.height + 4]
				);
				expect(zona).not.toBe('Marcar postulada');
			}
		}
	});
});
