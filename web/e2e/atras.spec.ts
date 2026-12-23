import { expect, test, type Page } from '@playwright/test';
import { abrirPerfil, esperarPanel } from './paneles';

const MOVIL = { viewport: { width: 390, height: 844 }, hasTouch: true };
/** Capas de la entrada actual. SvelteKit guarda el estado como `[{"capa":1},valor]`. */
const capa = (page: Page) =>
	page.evaluate((): number => {
		const guardado: string | undefined = history.state?.['sveltekit:metadata']?.state;
		return guardado ? (JSON.parse(guardado)[1] ?? 0) : 0;
	});

test.describe('en el teléfono', () => {
	test.use(MOVIL);

	test('Atrás cierra lo de encima y no sale de la página', async ({ page }) => {
		await page.goto('/');
		const url = page.url();
		const oferta = page.getByRole('button', { name: 'Técnico de prueba uno' });
		const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
		const perfil = page.getByRole('dialog', { name: 'Tu perfil' });
		const ajustes = page.getByRole('dialog', { name: 'Ajustes' });

		await oferta.click();
		await esperarPanel(detalle);
		await page.goBack();
		await expect(detalle).toBeHidden();
		await expect(oferta).toBeFocused();

		await page.getByRole('button', { name: 'Más opciones' }).click();
		await page.getByRole('menuitem', { name: 'Ajustes' }).click();
		await esperarPanel(ajustes);
		await ajustes.getByRole('button', { name: 'Abrir tu perfil' }).click();
		await esperarPanel(perfil);
		await page.goBack();
		await expect(perfil).toBeHidden();
		await expect(ajustes).toBeVisible();
		await ajustes.getByRole('button', { name: 'Abrir claves' }).click();
		await expect(page.getByRole('dialog', { name: 'Claves' })).toBeVisible();
		await page.goBack();
		await expect(page.getByRole('dialog', { name: 'Claves' })).toBeHidden();
		await page.goBack();
		await expect(ajustes).toBeHidden();

		for (const nombre of ['Más opciones', 'Más acciones']) {
			await page.getByRole('button', { name: nombre }).first().click();
			await expect(page.getByRole('menu')).toBeVisible();
			await page.goBack();
			await expect(page.getByRole('menu')).toHaveCount(0);
		}
		expect(page.url()).toBe(url);
		await expect.poll(() => capa(page)).toBe(0);
	});

	test('Atrás pliega los filtros y vuelve a Nuevas', async ({ page }) => {
		await page.goto('/');
		const buscar = page.getByRole('searchbox', { name: /^Buscar por título/ });
		await page.getByRole('tab', { name: /^Todas/ }).click();
		await expect(page).toHaveURL(/tab=todas/);
		await page.getByRole('button', { name: 'Filtrar ofertas' }).click();
		await buscar.fill('prueba uno');
		await expect(page.getByRole('article')).toHaveCount(1);

		await page.goBack();
		await expect(buscar).toBeHidden();
		await expect(page).toHaveURL(/tab=todas.*prueba/);
		await page.goBack();
		await expect(page.getByRole('tab', { name: /^Nuevas/ })).toHaveAttribute(
			'aria-selected',
			'true'
		);
		await expect(page).toHaveURL(/\/\?text=prueba/);
	});

	test('cambiar el ancho no pone la pestaña sobre el panel', async ({ page }) => {
		await page.goto('/?tab=todas');
		await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
		const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
		await esperarPanel(detalle);
		await expect.poll(() => capa(page)).toBe(2);
		// Acostado sigue siendo un teléfono: la pestaña conserva su capa.
		await page.setViewportSize({ width: 844, height: 390 });
		await expect(
			page.getByRole('navigation', { name: 'Principal', includeHidden: true })
		).toHaveCount(1);
		expect(await capa(page)).toBe(2);
		await page.setViewportSize({ width: 1024, height: 700 });
		await expect.poll(() => capa(page)).toBe(1);
		await page.setViewportSize(MOVIL.viewport);
		await expect.poll(() => capa(page)).toBe(2);
		await page.goBack();
		await expect(detalle).toBeHidden();
		await expect(page).toHaveURL(/tab=todas/);
	});

	test('cerrar con el botón no deja entradas de más, ni al recargar', async ({ page }) => {
		await page.goto('about:blank');
		await page.goto('/');
		const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
		for (let i = 0; i < 2; i += 1) {
			await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
			await esperarPanel(detalle);
			await detalle.getByRole('button', { name: 'Cerrar' }).click();
			await expect(detalle).toBeHidden();
			await expect.poll(() => capa(page)).toBe(0);
		}
		await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
		await esperarPanel(detalle);
		await page.reload();
		await expect(page.getByRole('article').first()).toBeVisible();
		await expect.poll(() => capa(page)).toBe(0);
		await page.goBack();
		expect(page.url()).toBe('about:blank');
	});

	test('lo escrito sin guardar sigue tras Atrás, con aviso', async ({ page }) => {
		await page.goto('/');
		const perfil = await abrirPerfil(page);
		await perfil.getByLabel('Tu nombre').fill('Ana Borrador');
		await page.goBack();
		await expect(perfil).toBeHidden();
		await expect(page.getByText('Quedan cambios sin guardar en Tu perfil')).toBeVisible();
		await abrirPerfil(page);
		await expect(perfil.getByLabel('Tu nombre')).toHaveValue('Ana Borrador');
	});
});

test.describe('en la app Android', () => {
	test.use({
		...MOVIL,
		userAgent:
			'Mozilla/5.0 (Linux; Android 16; Prueba; wv) AppleWebKit/537.36 Version/4.0 Chrome/159.0.0.0 Mobile'
	});

	test('Atrás avisa antes de salir y el segundo sale', async ({ page }) => {
		await page.goto('about:blank');
		await page.goto('/');
		await page.getByRole('tab', { name: /^Nuevas/ }).click();
		await expect.poll(() => capa(page)).toBe(1);
		await page.goBack();
		await expect(page.getByText('Atrás otra vez para salir')).toBeVisible();
		await page.goBack();
		expect(page.url()).toBe('about:blank');
	});

	test('la carta base sin guardar también se avisa tras un primer Atrás', async ({ page }) => {
		await page.goto('/');
		await page.getByRole('tab', { name: /^Nuevas/ }).click();
		await expect.poll(() => capa(page)).toBe(1);
		await page.goBack();
		await expect(page.getByText('Atrás otra vez para salir')).toBeVisible();
		const perfil = await abrirPerfil(page);
		await perfil.locator('summary', { hasText: 'Carta base' }).click();
		await perfil.getByRole('textbox', { name: 'Texto de la carta' }).fill('Borrador');
		await page.goBack();
		await expect(perfil).toBeHidden();
		await expect(page.getByText('Quedan cambios sin guardar en Tu perfil')).toBeVisible();
	});

	test('con algo sin guardar, Atrás lo reabre una vez y luego deja salir', async ({ page }) => {
		await page.goto('about:blank');
		await page.goto('/');
		const perfil = await abrirPerfil(page);
		await perfil.getByLabel('Tu nombre').fill('Ana Borrador');
		await page.goBack();
		await expect(perfil).toBeHidden();
		await page.goBack();
		await esperarPanel(perfil);
		await expect(perfil.getByLabel('Tu nombre')).toHaveValue('Ana Borrador');
		await expect(perfil.getByText('Aquí quedan cambios sin guardar')).toBeVisible();

		await page.goBack();
		await expect(perfil).toBeHidden();
		await page.goBack();
		await expect(page.getByText('Atrás otra vez para salir')).toBeVisible();
		await page.goBack();
		expect(page.url()).toBe('about:blank');
	});
});
