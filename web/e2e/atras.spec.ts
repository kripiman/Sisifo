import { expect, test, type Locator, type Page } from '@playwright/test';
import { abrirPerfil, esperarPanel } from './paneles';

const MOVIL = { viewport: { width: 390, height: 844 }, hasTouch: true };
/** Capas de la entrada actual. SvelteKit guarda el estado como `[{"capa":1},valor]`. */
const capa = (page: Page) =>
	page.evaluate((): number => {
		const guardado: string | undefined = history.state?.['sveltekit:metadata']?.state;
		return guardado ? (JSON.parse(guardado)[1] ?? 0) : 0;
	});

/** Sin mover el panel: el clic de Playwright, si algo lo tapa un instante, lo desplaza y lo cierra. */
const pulsar = (control: Locator) => control.dispatchEvent('click');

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
		await expect.poll(() => capa(page)).toBe(2);
		await page.goBack();
		await expect(page.getByRole('dialog', { name: 'Claves' })).toBeHidden();
		await page.goBack();
		await expect(ajustes).toBeHidden();

		for (const nombre of ['Más opciones', 'Más acciones']) {
			await page.getByRole('button', { name: nombre }).first().click();
			await expect(page.getByRole('menu')).toBeVisible();
			await expect.poll(() => capa(page)).toBe(1);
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

	test('la nota y la postulación sin guardar siguen tras Atrás, con aviso', async ({ page }) => {
		await page.goto('/');
		const fila = page.getByRole('button', { name: 'Técnico de prueba uno' });
		const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
		const nota = detalle.getByLabel('Nota personal');
		const contacto = detalle.getByLabel('Contacto');
		const carta = detalle.getByLabel('Envié carta de presentación');
		await fila.click();
		await esperarPanel(detalle);
		await detalle.getByText('Bitácora y notas').click();
		await nota.fill('Llamar el lunes');
		await contacto.fill('Ana Ficticia');
		await pulsar(carta);
		await page.goBack();
		await expect(detalle).toBeHidden();
		await expect(
			page.getByText('Quedan cambios sin guardar en la bitácora de esta oferta')
		).toBeVisible();

		await fila.click();
		await esperarPanel(detalle);
		await expect(nota).toBeVisible();
		await expect(nota).toHaveValue('Llamar el lunes');
		await expect(contacto).toHaveValue('Ana Ficticia');
		await expect(carta).toBeChecked();

		await pulsar(detalle.getByRole('button', { name: 'Guardar nota' }));
		await pulsar(detalle.getByRole('button', { name: 'Guardar postulación' }));
		await expect(detalle.getByText('Guardado', { exact: true })).toHaveCount(2);
		await nota.fill('');
		await pulsar(detalle.getByRole('button', { name: 'Guardar nota' }));
		await contacto.fill('');
		await pulsar(carta);
		await pulsar(detalle.getByRole('button', { name: 'Guardar postulación' }));
		await expect(detalle.getByText('Guardado', { exact: true })).toHaveCount(2);
		await page.goBack();
		await expect(detalle).toBeHidden();
		await fila.click();
		await esperarPanel(detalle);
		// Con un borrador se reabre desplegada.
		await expect(detalle.locator('.bitacora')).not.toHaveAttribute('open');
	});

	test('lo escrito mientras se guarda queda como borrador solo si es distinto', async ({
		page
	}) => {
		let soltar = (): void => undefined;
		await page.route(/\/api\/listings\/\d+\/(nota|postulacion)$/, async (ruta) => {
			await new Promise<void>((listo) => (soltar = listo));
			await ruta.fulfill({ status: 204 });
		});
		const cambios = page.getByText('Quedan cambios sin guardar en la bitácora de esta oferta');
		await page.goto('/');
		const fila = page.getByRole('button', { name: 'Técnico de prueba uno' });
		const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
		const nota = detalle.getByLabel('Nota personal');
		const carta = detalle.getByLabel('Envié carta de presentación');
		await fila.click();
		await esperarPanel(detalle);
		await detalle.getByText('Bitácora y notas').click();

		await nota.fill('Llamar');
		await nota.press('Control+Enter');
		await nota.fill('Llamar ');
		soltar();
		await expect(detalle.getByText('Guardado', { exact: true })).toBeVisible();
		await page.goBack();
		await expect(detalle).toBeHidden();

		await fila.click();
		await esperarPanel(detalle);
		// Con un borrador se reabre desplegada.
		await expect(detalle.locator('.bitacora')).not.toHaveAttribute('open');
		await detalle.getByText('Bitácora y notas').click();
		await pulsar(carta);
		await pulsar(detalle.getByRole('button', { name: 'Guardar postulación' }));
		await pulsar(carta);
		await detalle.getByLabel('Contacto').fill('Ana Ficticia');
		// Escribir no permite un segundo guardado que se cruce con el primero.
		await expect(detalle.getByRole('button', { name: 'Guardando…' })).toBeDisabled();
		soltar();
		await expect(detalle.getByRole('button', { name: 'Guardar postulación' })).toBeEnabled();
		await page.goBack();
		await expect(detalle).toBeHidden();
		await expect(cambios).toBeVisible();
	});

	test('volver al valor anterior durante un guardado también es un cambio', async ({ page }) => {
		let soltar = (): void => undefined;
		await page.route(/\/api\/listings\/\d+\/postulacion$/, async (ruta) => {
			await new Promise<void>((listo) => (soltar = listo));
			await ruta.fulfill({ status: 204 });
		});
		await page.goto('/');
		const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
		const carta = detalle.getByLabel('Envié carta de presentación');
		await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
		await esperarPanel(detalle);
		await detalle.getByText('Bitácora y notas').click();
		await pulsar(carta);
		await pulsar(detalle.getByRole('button', { name: 'Guardar postulación' }));
		await pulsar(carta);
		await page.goBack();
		await expect(detalle).toBeHidden();
		await expect(
			page.getByText('Quedan cambios sin guardar en la bitácora de esta oferta')
		).toBeVisible();
		soltar();
	});

	test('un estado que no se guardó se avisa aunque el detalle esté cerrado', async ({ page }) => {
		let soltar = (): void => undefined;
		await page.route(/\/api\/listings\/\d+\/estado$/, async (ruta) => {
			await new Promise<void>((listo) => (soltar = listo));
			await ruta.fulfill({ status: 500, json: { error: 'Falla de prueba' } });
		});
		await page.goto('/');
		const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
		await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
		await esperarPanel(detalle);
		await detalle.getByRole('button', { name: 'Marcar postulada' }).click();
		await page.goBack();
		await expect(detalle).toBeHidden();
		soltar();
		await expect(page.getByRole('alert')).toContainText('Técnico de prueba uno: ');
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

	test('un borrador nuevo también se reabre después de guardar el anterior', async ({ page }) => {
		await page.goto('/');
		const perfil = await abrirPerfil(page);
		const nombre = perfil.getByLabel('Tu nombre');
		const original = await nombre.inputValue();
		await nombre.fill('Ana Borrador');
		await page.goBack();
		await expect(perfil).toBeHidden();
		await page.goBack();
		await esperarPanel(perfil);
		await nombre.fill(original);
		await page.goBack();
		await expect(perfil).toBeHidden();

		const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
		await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
		await esperarPanel(detalle);
		await detalle.getByText('Bitácora y notas').click();
		await detalle.getByLabel('Nota personal').fill('Otro borrador');
		await page.goBack();
		await expect(detalle).toBeHidden();
		await page.goBack();
		await esperarPanel(detalle);
		await expect(detalle.getByLabel('Nota personal')).toHaveValue('Otro borrador');
	});
});
