import { expect, test } from '@playwright/test';
import { esperarPanel, reponerOfertas } from './paneles';

test.afterEach(({ request }) => reponerOfertas(request));

for (const width of [320, 390, 844, 1280]) {
	test(`a ${width} px, volver y el aviso quedan a los lados del título`, async ({ page }) => {
		await page.setViewportSize({ width, height: 700 });
		await page.goto('/');
		await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
		const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
		await esperarPanel(detalle);
		const volver = detalle.getByRole('button', { name: 'Volver' });
		await expect(volver).toBeFocused();
		const aviso = detalle.getByRole('link', { name: 'Ver aviso original' });
		const titulo = detalle.getByRole('heading', { name: 'Técnico de prueba uno' });
		const [a, b, c] = await Promise.all([volver, titulo, aviso].map((l) => l.boundingBox()));
		expect(a!.x + a!.width).toBeLessThanOrEqual(b!.x);
		expect(b!.x + b!.width).toBeLessThanOrEqual(c!.x);

		await detalle.locator('.Drawer-sheet').evaluate((hoja) => hoja.scrollTo(0, 400));
		for (const control of [volver, titulo, aviso]) {
			await expect(control).toBeInViewport({ ratio: 1 });
		}
	});
}

test('la fila abierta queda iluminada, también al cerrar', async ({ page }) => {
	await page.goto('/');
	const fila = page.getByRole('listitem').filter({ hasText: 'Técnico de prueba uno' });
	const fondo = () => fila.locator('.fila').evaluate((el) => getComputedStyle(el).backgroundColor);
	const antes = await fondo();
	await expect(fila).not.toHaveAttribute('aria-current');

	await fila.getByRole('button', { name: 'Técnico de prueba uno' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	await esperarPanel(detalle);
	await expect(page.locator('li[aria-current="true"]')).toHaveCount(1);
	await detalle.getByRole('button', { name: 'Volver' }).click();
	await expect(detalle).toBeHidden();
	await expect(fila).toHaveAttribute('aria-current', 'true');
	expect(await fondo()).not.toBe(antes);

	await page.getByRole('button', { name: 'Técnico de prueba dos' }).click();
	await esperarPanel(page.getByRole('dialog', { name: 'Técnico de prueba dos' }));
	await expect(page.locator('li[aria-current="true"]')).toHaveText(/Técnico de prueba dos/);
});

test('abrir desde el detalle una oferta de otra pestaña conserva la marca', async ({ page }) => {
	const [ajena] = await (await page.request.get('/api/listings?filtered=true')).json();
	const previa = { ...ajena, status: 'postulada', applied_at: ajena.first_seen };
	await page.route(/\/api\/listings\/\d+$/, async (ruta) => {
		const respuesta = await ruta.fetch();
		const json = { ...(await respuesta.json()), postulaciones_empresa: [previa] };
		await ruta.fulfill({ response: respuesta, json });
	});
	await page.goto('/');
	await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
	const detalle = page.locator('dialog[open]');
	await esperarPanel(detalle);
	await detalle.getByRole('button', { name: ajena.title }).click();
	await expect(detalle.locator('#drawer-title')).toHaveText(ajena.title);
	await detalle.getByRole('button', { name: 'Volver' }).click();
	await expect(detalle).toHaveCount(0);
	await expect(page.locator('li[aria-current="true"]')).toHaveText(/Técnico de prueba uno/);
});

test('en el teléfono, abajo va solo la acción siguiente', async ({ page }) => {
	await page.setViewportSize({ width: 390, height: 844 });
	await page.goto('/?tab=filtradas');
	await page.getByRole('article').first().getByRole('button').first().click();
	const detalle = page.getByRole('dialog');
	await esperarPanel(detalle);
	await expect(detalle.locator('.Drawer-pie')).toHaveCount(0);
	await detalle.getByRole('button', { name: 'Volver' }).click();

	await page.goto('/');
	await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
	await esperarPanel(detalle);
	await expect(detalle.locator('.Drawer-pie').getByRole('button')).toHaveText(['Marcar postulada']);
});

for (const [width, height] of [
	[1280, 800],
	[390, 844]
]) {
	test(`a ${width} px, Deshacer bloquea el estado hasta releer la oferta`, async ({ page }) => {
		await page.setViewportSize({ width, height });
		await page.goto('/');
		await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
		const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
		await esperarPanel(detalle);
		await detalle.getByRole('button', { name: 'Postulada', exact: true }).click();
		await expect(detalle.locator('[aria-current="step"]')).toHaveText('Postulada');

		let soltarPost = () => {};
		const esperaPost = new Promise<void>((listo) => (soltarPost = listo));
		let soltarGet = () => {};
		const esperaGet = new Promise<void>((listo) => (soltarGet = listo));
		let avisoGet = () => {};
		const getPedido = new Promise<void>((listo) => (avisoGet = listo));
		await page.route('**/api/listings/*/estado', async (ruta) => {
			await esperaPost;
			await ruta.continue();
		});
		await page.route(/\/api\/listings\/\d+$/, async (ruta) => {
			avisoGet();
			await esperaGet;
			await ruta.continue();
		});

		const entrevista = detalle.getByRole('button', { name: 'Entrevista', exact: true });
		const nueva = detalle.getByRole('button', { name: 'Nueva', exact: true });
		const pie = detalle.locator('.Drawer-pie').getByRole('button');
		await detalle.getByRole('button', { name: 'Deshacer' }).click();

		await expect(entrevista).toBeDisabled();
		await expect(nueva).toBeDisabled();
		if (width === 390) await expect(pie).toBeDisabled();

		soltarPost();
		await getPedido;
		await expect(entrevista).toBeDisabled();
		await expect(nueva).toBeDisabled();
		if (width === 390) await expect(pie).toBeDisabled();

		soltarGet();
		await expect(detalle.locator('[aria-current="step"]')).toHaveText('Nueva');
		await expect(entrevista).toBeEnabled();
	});
}

test('mientras el detalle guarda un estado, Deshacer no manda otro pedido', async ({ page }) => {
	await page.goto('/');
	await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	await esperarPanel(detalle);
	await detalle.getByRole('button', { name: 'Postulada', exact: true }).click();
	await expect(detalle.locator('[aria-current="step"]')).toHaveText('Postulada');

	let pedidos = 0;
	let lecturas = 0;
	let soltar = () => {};
	const espera = new Promise<void>((listo) => (soltar = listo));
	let avisoPost = () => {};
	const postPedido = new Promise<void>((listo) => (avisoPost = listo));
	await page.route('**/api/listings/*/estado', async (ruta) => {
		pedidos += 1;
		avisoPost();
		await espera;
		await ruta.continue();
	});
	await page.route(/\/api\/listings\/\d+$/, async (ruta) => {
		lecturas += 1;
		await ruta.continue();
	});

	await detalle.getByRole('button', { name: 'Entrevista', exact: true }).click();
	await postPedido;
	await detalle.getByRole('button', { name: 'Deshacer' }).click();
	expect(pedidos).toBe(1);

	soltar();
	await expect(detalle.locator('[aria-current="step"]')).toHaveText('Entrevista');
	expect([pedidos, lecturas]).toEqual([1, 0]);
});
