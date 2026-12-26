import { expect, test, type Page } from '@playwright/test';

test('el logotipo conserva el nombre y el grabado sale solo sin ofertas', async ({ page }) => {
	const grabado = page.locator('.sisifo');
	await page.goto('/');
	await expect(page.getByRole('heading', { level: 1, name: 'Sísifo' })).toBeVisible();
	await expect(page.getByRole('button', { name: 'Técnico de prueba uno' })).toBeVisible();
	await expect(grabado).toHaveCount(0);

	// Con filtros puestos la persona está trabajando.
	await page.goto('/?text=nadie-publica-esto');
	await expect(page.getByRole('button', { name: 'Limpiar filtros' })).toBeVisible();
	await expect(grabado).toHaveCount(0);

	await page.goto('/?tab=cerradas');
	await expect(grabado).toBeVisible();
	await expect(grabado).toHaveAttribute('aria-hidden', 'true');
});

test('si la carga falla, el grabado acompaña al aviso con Reintentar', async ({ page }) => {
	await page.route('**/api/**', (ruta) => ruta.abort());
	await page.goto('/');
	await expect(page.getByRole('button', { name: 'Reintentar' })).toBeVisible();
	await expect(page.locator('.sisifo')).toBeVisible();
});

/** Estado de las animaciones de cada grabado en pantalla. */
const movimiento = (page: Page) =>
	page
		.locator('.sisifo')
		.evaluateAll((grabados) =>
			grabados.map((g) => [...new Set(g.getAnimations({ subtree: true }).map((a) => a.playState))])
		);

test('Sísifo camina en la barra mientras se busca y la lista sigue en su lugar', async ({
	page
}) => {
	let terminar = () => {};
	const fin = new Promise<void>((listo) => (terminar = listo));
	await page.route('**/api/run', async (ruta) => {
		await fin;
		await ruta.fulfill({ json: { nuevas: 0, por_fuente: [] } });
	});
	await page.goto('/');
	const oferta = page.getByRole('button', { name: 'Técnico de prueba uno' });
	const antes = await oferta.boundingBox();
	await page.getByRole('button', { name: 'Buscar ahora' }).click();
	await expect(page.locator('.vineta .sisifo')).toBeVisible();
	expect(await movimiento(page)).toEqual([['running']]);
	expect(await oferta.boundingBox()).toEqual(antes);
	terminar();
	await expect(page.locator('.sisifo')).toHaveCount(0);
});

test('en la lista vacía camina solo durante la búsqueda, y uno a la vez', async ({ page }) => {
	await page.route('**/api/run', () => {});
	await page.goto('/?tab=cerradas');
	await expect(page.locator('.sisifo')).toBeVisible();
	expect(await movimiento(page)).toEqual([['paused']]);
	await page.getByRole('button', { name: 'Buscar ahora' }).click();
	await expect.poll(() => movimiento(page)).toEqual([['running']]);
});

test('una carga lenta muestra a Sísifo; una corta, no', async ({ page }) => {
	await page.route('**/api/listings*', () => {});
	await page.goto('/');
	const hoja = page.locator('.lenta');
	await expect(hoja).toBeAttached();
	const aparicion = await hoja.evaluate((e) => {
		const [a] = e.getAnimations();
		a.pause();
		a.currentTime = 399;
		const antes = getComputedStyle(e).visibility;
		a.finish();
		return [antes, getComputedStyle(e).visibility];
	});
	expect(aparicion).toEqual(['hidden', 'visible']);
});

test('con movimiento reducido queda en la pose del grabado', async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await page.route('**/api/run', () => {});
	await page.goto('/');
	await page.getByRole('button', { name: 'Buscar ahora' }).click();
	await expect(page.locator('.vineta .sisifo')).toBeVisible();
	expect(await movimiento(page)).toEqual([[]]);
});

test('tras una carga fallida, buscar mueve el grabado y no suma otro', async ({ page }) => {
	await page.route('**/api/listings*', (ruta) => ruta.abort());
	await page.route('**/api/run', () => {});
	for (const direccion of ['/', '/?text=soporte']) {
		await page.goto(direccion);
		await expect(page.getByRole('button', { name: 'Reintentar' })).toBeVisible();
		await page.getByRole('button', { name: 'Buscar ahora' }).click();
		await expect.poll(() => movimiento(page)).toEqual([['running']]);
	}
});
