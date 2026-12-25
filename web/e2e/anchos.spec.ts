import { expect, test, type Page } from '@playwright/test';
import { agentes } from './paneles';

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

/** Cuando menos espacio queda en la barra. */
async function conAgenteYPendientes(page: Page): Promise<void> {
	await page.route('**/api/agentes', (r) =>
		r.fulfill({ json: { ...agentes, claude: true, agy: true } })
	);
	await page.route('**/api/pendientes', async (ruta) => {
		const respuesta = await ruta.fetch();
		const vacios = await respuesta.json();
		const [oferta] = await (await page.request.get('/api/listings?tab=todas')).json();
		const varias = Array.from({ length: 12 }, (_, i) => ({ ...oferta, id: 2000 + i }));
		await ruta.fulfill({
			json: { ...vacios, entrevistas: varias, por_cerrar: varias, sin_respuesta: varias }
		});
	});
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

test('la barra superior no monta los datos sobre «Buscar ahora»', async ({ page }) => {
	await simular(page);
	await conAgenteYPendientes(page);
	await page.goto('/');
	await expect(page.getByRole('button', { name: 'IA', exact: true }).first()).toBeVisible();
	const buscar = page.getByRole('button', { name: 'Buscar ahora' });
	for (const width of [900, 1024, 1152, 1280]) {
		await page.setViewportSize({ width, height: 800 });
		const tope = (await buscar.boundingBox())!.x;
		const cortados = await page.locator('.stats-bar').evaluate((barra, limite) => {
			const caja = barra.getBoundingClientRect();
			return [...barra.children]
				.map((dato) => dato.getBoundingClientRect())
				.filter((d) => d.top < caja.bottom - 2)
				.filter((d) => d.left < caja.left - 1 || d.right > Math.min(caja.right, limite) + 1).length;
		}, tope);
		expect(cortados, `a ${width} px`).toBe(0);
	}
	await expect(page.getByText('hace 59 minutos')).toBeVisible();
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

	test('con el teléfono acostado la barra va al costado y caben tres ofertas', async ({ page }) => {
		await page.setViewportSize({ width: 844, height: 390 });
		await simular(page);
		await page.goto('/');
		const barra = (await page.getByRole('navigation', { name: 'Principal' }).boundingBox())!;
		expect(barra.height).toBeGreaterThan(barra.width);
		const filas = page.getByRole('article');
		expect(barra.x + barra.width).toBeLessThan((await filas.first().boundingBox())!.x);
		await expect(filas.nth(2)).toBeInViewport({ ratio: 1 });
		await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
		await expect(page.locator('.topbar')).not.toBeInViewport();
		await expect(filas.last()).toBeInViewport({ ratio: 1 });
	});
});

test('la alerta de una fuente se oculta y vuelve si falla de nuevo', async ({ page }) => {
	const extra = await simular(page, { alerta: { corridas: 3, racha: 7, ultimo_error: null } });
	await page.goto('/');
	const alerta = page.getByText('Sin ofertas o con errores en las últimas');
	await expect(alerta).toBeVisible();
	await page.getByRole('button', { name: 'Ocultar la alerta de fuentes' }).click();
	await expect(alerta).toHaveCount(0);
	await expect(page.locator('#titulo-app')).toBeFocused();

	extra.alerta = { corridas: 6, racha: 7, ultimo_error: null };
	await page.reload();
	await expect(page.getByText('hace 59 minutos')).toBeVisible();
	await expect(alerta).toHaveCount(0);

	extra.alerta = { corridas: 3, racha: 20, ultimo_error: null };
	await page.reload();
	await expect(alerta).toBeVisible();
});

test('los controles de arriba no se tocan ni se salen, con la barra oculta o no', async ({
	page
}) => {
	await simular(page, { alerta: { corridas: 3, racha: 7, ultimo_error: 'sin respuesta' } });
	await conAgenteYPendientes(page);
	await page.goto('/');
	const barra = page.locator('.topbar');
	const agente = barra.getByRole('button', { name: 'IA', exact: true });
	await expect(agente).toBeVisible();
	const pendientes = barra.locator('.pendientes summary');
	await expect(pendientes).toBeVisible();
	for (const width of [1280, 900, 821, 760, 640, 390, 360, 320]) {
		await page.setViewportSize({ width, height: 800 });
		if (width >= 640) {
			const caja = (await pendientes.boundingBox())!;
			expect(caja.width, `pendientes a ${width} px`).toBeGreaterThan(150);
		}
		for (const oculta of width >= 640 ? [false, true] : [false]) {
			if (oculta) await barra.getByRole('button', { name: 'Ocultar barra' }).click();
			const caso = `a ${width} px${oculta ? ', oculta' : ''}`;
			const cajas = await barra
				.locator('.fila')
				.locator('h1, button:visible, a:visible, summary:visible')
				.evaluateAll((els) =>
					els.map((el) => {
						const { left, right, top, bottom } = el.getBoundingClientRect();
						return { left, right, top, bottom, texto: el.textContent?.trim().slice(0, 20) };
					})
				);
			expect(cajas.length).toBeGreaterThanOrEqual(5);
			const malas = cajas.filter((a) => a.left < 0 || a.right > width);
			expect(malas, `${caso} se salen`).toEqual([]);
			const pares = cajas.flatMap((a, i) =>
				cajas
					.slice(i + 1)
					.filter(
						(b) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
					)
					.map((b) => [a.texto, b.texto])
			);
			expect(pares, `${caso} se tocan`).toEqual([]);
			if (oculta) await barra.getByRole('button', { name: 'Mostrar barra' }).click();
		}
		await agente.click();
		const panel = page.getByRole('region', { name: 'Búsqueda con IA' });
		await expect(panel).toBeInViewport({ ratio: 1 });
		await page.keyboard.press('Escape');
		await expect(panel).toBeHidden();
	}
});

test('GitHub, perfil y ajustes están en la barra', async ({ page }) => {
	await page.goto('/');
	const barra = page.locator('.topbar');
	await expect(barra.getByRole('link', { name: 'Código en GitHub' })).toHaveAttribute(
		'href',
		'https://github.com/kripiman/radar-empleo-cl'
	);
	await expect(barra.getByRole('button', { name: /^Tu perfil/ })).toBeVisible();
	await page.setViewportSize({ width: 390, height: 844 });
	await expect(barra.getByRole('button', { name: /^Tu perfil/ })).toHaveCount(0);
	await expect(barra.getByRole('button', { name: 'Ajustes', exact: true })).toBeVisible();
});
