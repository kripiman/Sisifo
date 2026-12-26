import { expect, test } from '@playwright/test';
import { agentes, declararNombre, esperarPanel, reponerOfertas } from './paneles';

test.use({ viewport: { width: 390, height: 844 }, hasTouch: true });

test('un corte no se muestra como lista vacía y se puede reintentar', async ({ page }) => {
	await page.goto('/');
	const ofertas = page.getByRole('article');
	const reintentar = page.getByRole('button', { name: 'Reintentar' });
	await expect(ofertas.first()).toBeVisible();

	// Lo que responde `tailscale serve` con radar apagado.
	await page.route('**/api/**', (ruta) => ruta.fulfill({ status: 502, body: '' }));
	await page.getByRole('tab', { name: /^Todas/ }).click();
	await expect(page.getByRole('alert')).toContainText('No se pudo conectar con Sísifo');
	await expect(page.getByText(/Todavía no hay ofertas|0 ofertas/)).toHaveCount(0);
	await expect(page.getByRole('button', { name: 'Cerrar' })).toHaveCount(0);
	await reintentar.click();
	await expect(reintentar).toBeVisible();

	await page.unroute('**/api/**');
	await reintentar.click();
	await expect(ofertas.first()).toBeVisible();
	await expect(page.getByRole('alert')).toHaveCount(0);
	await expect(page.getByRole('tab', { name: /^Todas/ })).toBeFocused();
});

test('al volver la conexión se recupera sin tocar nada', async ({ page }) => {
	await page.clock.install();
	await page.route('**/api/**', (ruta) => ruta.abort());
	await page.goto('/');
	await expect(page.getByRole('alert')).toContainText('No se pudo conectar con Sísifo');
	await page.unroute('**/api/**');
	await page.clock.runFor(16_000);
	await expect(page.getByRole('article').first()).toBeVisible();
	await expect(page.getByRole('alert')).toHaveCount(0);
});

test('al volver la conexión aparecen también el agente y las iniciales', async ({ page }) => {
	await declararNombre(page);
	await page.clock.install();
	let cortado = true;
	await page.route('**/api/**', async (ruta) => {
		if (cortado) await ruta.abort();
		else if (ruta.request().url().endsWith('/api/agentes')) {
			await ruta.fulfill({ json: { ...agentes, claude: true } });
		} else await ruta.continue();
	});
	await page.goto('/');
	await expect(page.getByRole('alert')).toContainText('No se pudo conectar con Sísifo');
	const agente = page.getByRole('button', { name: /^IA\b/ });
	const perfil = page.getByRole('button', { name: 'Tu perfil' });
	await expect(agente).toHaveCount(0);
	await expect(perfil).not.toHaveText('AP');

	cortado = false;
	await page.clock.runFor(16_000);
	await expect(page.getByRole('article').first()).toBeVisible();
	await expect(agente).toBeVisible();
	await expect(perfil).toHaveText('AP');
});

test('si la lista vuelve al cambiar de pestaña, también vuelve el agente', async ({ page }) => {
	let cortado = true;
	await page.route(/\/api\/(listings\?|agentes$)/, async (ruta) => {
		if (cortado) await ruta.fulfill({ status: 502, body: '' });
		else if (ruta.request().url().endsWith('/api/agentes')) {
			await ruta.fulfill({ json: { ...agentes, claude: true } });
		} else await ruta.continue();
	});
	await page.goto('/');
	await expect(page.getByRole('button', { name: 'Reintentar' })).toBeVisible();
	cortado = false;
	await page.getByRole('tab', { name: /^Todas/ }).click();
	await expect(page.getByRole('article').first()).toBeVisible();
	await expect(page.getByRole('button', { name: /^IA\b/ })).toBeVisible();
});

test('el detalle abierto durante un corte se puede reintentar', async ({ page }) => {
	await page.goto('/');
	await expect(page.getByRole('article').first()).toBeVisible();
	await page.route('**/api/**', (ruta) => ruta.fulfill({ status: 502, body: '' }));
	await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	await esperarPanel(detalle);
	const reintentar = detalle.getByRole('button', { name: 'Reintentar' });
	const documentos = detalle.getByText('No se pudieron cargar los documentos');
	await expect(detalle.getByText('No se pudo conectar con Sísifo')).toBeVisible();
	await expect(documentos).toBeVisible();
	await expect(detalle.getByText('No se pudo buscar en otras fuentes.')).toBeVisible();
	await reintentar.click();
	await expect(reintentar).toBeVisible();

	await page.unroute('**/api/**');
	await reintentar.click();
	await expect(reintentar).toHaveCount(0);
	await expect(detalle.getByRole('alert')).toHaveCount(0);
	await expect(documentos).toHaveCount(0);
	await expect(
		detalle.getByText('No se encontraron publicaciones en otras fuentes.')
	).toBeVisible();
	await expect(detalle.locator('#estado-titulo')).toBeFocused();
});

test('si solo fallan los contadores, la lista no se recarga', async ({ page }) => {
	await page.clock.install();
	let contadores = 0;
	let listas = 0;
	let avisar = (): void => undefined;
	const fallaron = new Promise<void>((listo) => (avisar = listo));
	await page.route('**/api/stats', async (ruta) => {
		contadores += 1;
		await ruta.fulfill({ status: 502, body: '' });
		avisar();
	});
	// La lista llega después: su éxito no debe tapar el fallo de los contadores.
	await page.route('**/api/listings?*', async (ruta) => {
		await fallaron;
		await ruta.continue();
	});
	page.on('request', (pedido) => {
		if (pedido.url().includes('/api/listings')) listas += 1;
	});
	await page.goto('/');
	await expect(page.getByRole('article').first()).toBeVisible();
	await expect(page.getByRole('button', { name: 'Reintentar' })).toBeVisible();
	const antes = contadores;
	await page.clock.runFor(16_000);
	await expect.poll(() => contadores).toBeGreaterThan(antes);
	expect(listas).toBe(1);

	await page.unroute('**/api/stats');
	await page.getByRole('button', { name: 'Reintentar' }).click();
	await expect(page.getByRole('alert')).toHaveCount(0);
	expect(listas).toBe(1);
});

test('un cambio que no llega a radar avisa mientras espera', async ({ page, request }) => {
	await page.clock.install();
	let soltar = (): void => undefined;
	const vuelve = new Promise<void>((listo) => (soltar = listo));
	await page.route('**/estado', async (ruta) => {
		await vuelve;
		await ruta.continue();
	});
	await page.route('**/api/run', (ruta) => ruta.fulfill({ json: { por_fuente: [], nuevas: 0 } }));
	await page.goto('/');
	const aviso = page.getByText('Sin respuesta de Sísifo');
	const resultado = page.getByText('Búsqueda completada');
	await page.getByRole('button', { name: 'Buscar ahora' }).click();
	await expect(resultado).toBeVisible();
	const pedido = page.waitForRequest('**/estado');
	await page.getByRole('button', { name: 'Marcar postulada' }).first().click();
	await pedido;
	await expect(aviso).toHaveCount(0);
	await page.clock.runFor(5000);
	// El resultado de una búsqueda queda fijo y no debe tapar el aviso.
	await expect(aviso).toBeVisible();
	await expect(resultado).toHaveCount(0);

	// Un aviso breve sí se ve, y después vuelve el de espera.
	const detalle = page.getByRole('dialog');
	await page.getByRole('article').last().getByRole('button').first().click();
	await esperarPanel(detalle);
	await detalle.getByText('Bitácora y notas').click();
	await detalle.getByLabel('Nota personal').fill('Llamar');
	await page.keyboard.press('Escape');
	await expect(detalle).toBeHidden();
	await expect(page.getByText('Quedan cambios sin guardar en la bitácora')).toBeVisible();
	await page.clock.runFor(5000);
	await expect(aviso).toBeVisible();

	soltar();
	await expect(page.getByText('Marcada como postulada')).toBeVisible();
	await expect(aviso).toHaveCount(0);
	await reponerOfertas(request);
});

test('busca al abrir cuando toca: espera si radar está ocupado y no repite', async ({ page }) => {
	await page.clock.install();
	let contadores = 0;
	let busquedas = 0;
	await page.route('**/api/stats', async (ruta) => {
		const res = await ruta.fetch();
		await ruta.fulfill({ response: res, json: { ...(await res.json()), toca_buscar: true } });
		contadores += 1;
	});
	await page.route('**/api/run', (ruta) => {
		busquedas += 1;
		return busquedas === 1
			? ruta.fulfill({ status: 409, json: { error: 'ya hay una busqueda corriendo' } })
			: ruta.fulfill({ json: { por_fuente: [], nuevas: 0 } });
	});
	await page.goto('/');
	await expect.poll(() => busquedas).toBe(1);
	const buscar = page.getByRole('button', { name: 'Buscar ahora' });
	await expect(buscar).toBeEnabled();
	await expect(page.getByRole('alert')).toHaveCount(0);

	await page.clock.fastForward('06:00');
	await expect(page.getByText('Búsqueda completada')).toBeVisible();
	expect(busquedas).toBe(2);

	// Abierta por más de una hora vuelve a preguntar, pero ya buscó hoy.
	await expect(buscar).toBeEnabled();
	const antes = contadores;
	await page.clock.fastForward('01:01:00');
	await expect.poll(() => contadores).toBeGreaterThan(antes);
	expect(busquedas).toBe(2);
});

test('al volver a la ventana trae lo que encontró una búsqueda de otro proceso', async ({
	page
}) => {
	let corrida = '2026-01-01T08:00:00+00:00';
	await page.route('**/api/stats', async (ruta) => {
		const res = await ruta.fetch();
		await ruta.fulfill({
			response: res,
			json: { ...(await res.json()), toca_buscar: false, ultima_ejecucion: corrida }
		});
	});
	let listas = 0;
	page.on('request', (r) => void (r.url().includes('/api/listings?') && listas++));
	const volver = async (): Promise<void> => {
		const leida = page.waitForResponse('**/api/pendientes');
		await page.evaluate(() => document.dispatchEvent(new Event('visibilitychange')));
		await leida;
	};
	await page.goto('/');
	await expect(page.getByRole('article').first()).toBeVisible();
	const alAbrir = listas;

	await volver();
	await page.waitForTimeout(300);
	expect(listas).toBe(alAbrir);

	corrida = '2026-01-02T08:00:00+00:00';
	await volver();
	await expect.poll(() => listas).toBe(alAbrir + 1);
});
