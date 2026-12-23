import { expect, test } from '@playwright/test';

test.use({ viewport: { width: 390, height: 844 }, hasTouch: true });

test('un corte no se muestra como lista vacía y se puede reintentar', async ({ page }) => {
	await page.goto('/');
	const ofertas = page.getByRole('article');
	const reintentar = page.getByRole('button', { name: 'Reintentar' });
	await expect(ofertas.first()).toBeVisible();

	// Lo que responde `tailscale serve` con radar apagado.
	await page.route('**/api/**', (ruta) => ruta.fulfill({ status: 502, body: '' }));
	await page.getByRole('tab', { name: /^Todas/ }).click();
	await expect(page.getByRole('alert')).toContainText('No se pudo conectar con radar');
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
	await expect(page.getByRole('alert')).toContainText('No se pudo conectar con radar');
	await page.unroute('**/api/**');
	await page.clock.runFor(16_000);
	await expect(page.getByRole('article').first()).toBeVisible();
	await expect(page.getByRole('alert')).toHaveCount(0);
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
