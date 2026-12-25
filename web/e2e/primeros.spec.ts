import { expect, test, type Page } from '@playwright/test';
import { abrirAjustes, abrirPerfil, CARGOS_DE_PRUEBA, SIN_CARGOS } from './paneles';

const guardar = async (page: Page, cambios: Record<string, string | null>) => {
	const res = await page.request.post('/api/ajustes', { data: { cambios } });
	expect(res.ok()).toBe(true);
};

const tarjeta = (page: Page) => page.getByRole('region', { name: 'Empieza por aquí' });

test.describe('sin cargos', () => {
	test.beforeEach(({ page }) => guardar(page, SIN_CARGOS));
	test.afterEach(({ page }) =>
		guardar(page, { ...CARGOS_DE_PRUEBA, MI_COMUNA: null, MIS_ANIOS: null })
	);

	test('las primeras preguntas guardan los datos y buscan', async ({ page }) => {
		let busquedas = 0;
		await page.route('**/api/run', (ruta) => {
			busquedas += 1;
			return ruta.fulfill({ json: { por_fuente: [], nuevas: 0 } });
		});
		await page.goto('/');
		const primeros = tarjeta(page);
		const cargo = primeros.getByRole('textbox', { name: 'Cargos a los que postulas' });
		await expect(cargo).toBeVisible();

		await primeros.getByRole('button', { name: 'Guardar y buscar' }).click();
		await expect(primeros.getByText('Escribe al menos un cargo para buscar.')).toBeVisible();
		await expect(cargo).toBeFocused();

		await cargo.pressSequentially('chofer');
		await cargo.press('Enter');
		await expect(primeros.getByText('Escribe al menos un cargo para buscar.')).toHaveCount(0);
		await primeros.getByRole('button', { name: 'Agregar conductor' }).click();
		await expect(primeros.getByRole('listitem')).toHaveText(['chofer', 'conductor']);
		await expect(primeros.getByText('También se publica como')).toHaveCount(0);
		await primeros.getByLabel('Comuna o ciudad').fill('Calma');
		await expect(primeros.getByText('«Calma» no está entre las comunas de Chile')).toBeVisible();
		await primeros.getByLabel('Comuna o ciudad').fill('Calama');
		await expect(primeros.getByText('Tu región: Antofagasta')).toBeVisible();
		await primeros.getByLabel('Años de experiencia').fill('3');
		expect(busquedas).toBe(0);

		await primeros.getByRole('button', { name: 'Guardar y buscar' }).click();
		await expect(primeros).toHaveCount(0);
		await expect.poll(() => busquedas).toBe(1);
		const { campos } = await (await page.request.get('/api/ajustes')).json();
		expect(campos.PROFILE_BUSQUEDA_QUERIES.valor).toBe('chofer,conductor');
		expect(campos.MI_COMUNA.valor).toBe('Calama');
		expect(campos.MIS_ANIOS.valor).toBe('3');
	});

	test('un cargo escrito sin Enter se guarda con el primer clic', async ({ page }) => {
		await page.route('**/api/run', (ruta) => ruta.fulfill({ json: { por_fuente: [], nuevas: 0 } }));
		await page.goto('/');
		const cargo = tarjeta(page).getByRole('textbox', { name: 'Cargos a los que postulas' });
		await cargo.pressSequentially('chofer');
		const boton = tarjeta(page).getByRole('button', { name: 'Guardar y buscar' });
		await boton.scrollIntoViewIfNeeded();
		await expect(cargo).toBeFocused();
		const { x, y, width, height } = (await boton.boundingBox())!;
		await page.mouse.move(x + width / 2, y + height / 2);
		await page.mouse.down();
		await page.waitForTimeout(100);
		await page.mouse.up();
		await expect(tarjeta(page)).toHaveCount(0);
		const { campos } = await (await page.request.get('/api/ajustes')).json();
		expect(campos.PROFILE_BUSQUEDA_QUERIES.valor).toBe('chofer');
	});

	test('guardar los cargos desde Ajustes también termina las preguntas', async ({ page }) => {
		await page.goto('/');
		const cargo = tarjeta(page).getByRole('textbox', { name: 'Cargos a los que postulas' });
		await cargo.pressSequentially('chofer');
		await cargo.press('Enter');
		const ajustes = await abrirAjustes(page, 'Filtros');
		await ajustes.getByRole('button', { name: 'Guardar', exact: true }).click();
		await expect(ajustes.getByText('Ajustes guardados')).toBeVisible();
		await page.keyboard.press('Escape');
		await expect(tarjeta(page)).toHaveCount(0);
	});

	test('volver a los cargos originales se puede guardar', async ({ page }) => {
		await page.route('**/api/run', (ruta) => ruta.fulfill({ json: { por_fuente: [], nuevas: 0 } }));
		await page.goto('/');
		await tarjeta(page).getByRole('button', { name: 'Volver a los originales' }).click();
		await tarjeta(page).getByRole('button', { name: 'Guardar y buscar' }).click();
		await expect(tarjeta(page)).toHaveCount(0);
		await expect(page.getByText('Técnico de prueba uno')).toBeVisible();
	});

	test('«Buscar ahora» lleva a la pregunta en vez de fallar', async ({ page }) => {
		await page.goto('/?tab=todas');
		await page.getByRole('button', { name: 'Buscar ahora' }).click();
		await expect(page.getByRole('tab', { name: /^Nuevas/ })).toHaveAttribute(
			'aria-selected',
			'true'
		);
		await expect(
			tarjeta(page).getByRole('textbox', { name: 'Cargos a los que postulas' })
		).toBeFocused();
		await expect(tarjeta(page).getByRole('alert')).toHaveText(
			'Escribe al menos un cargo para buscar.'
		);
	});

	test('«Usar mi CV» abre Tu perfil, y en 320 px nada se sale', async ({ page }) => {
		await page.setViewportSize({ width: 320, height: 640 });
		await page.goto('/');
		await expect(tarjeta(page).getByLabel('Comuna o ciudad')).toBeVisible();
		const sobra = await page.evaluate(
			() => document.documentElement.scrollWidth - document.documentElement.clientWidth
		);
		expect(sobra).toBeLessThanOrEqual(0);
		await tarjeta(page).getByRole('button', { name: 'Usar mi CV' }).click();
		await expect(page.getByRole('dialog', { name: 'Tu perfil' })).toBeVisible();
	});
});

test('con cargos no hay primeras preguntas', async ({ page }) => {
	await page.goto('/');
	await expect(page.getByText('Técnico de prueba uno')).toBeVisible();
	await expect(tarjeta(page)).toHaveCount(0);
	await abrirPerfil(page);
});

test('«Nuevas» dice cuántas ofertas se ocultaron y las muestra', async ({ page }) => {
	await page.route('**/api/stats', async (ruta) => {
		const res = await ruta.fetch();
		const stats = {
			...(await res.json()),
			filtradas: 40,
			filtradas_rubro: 32,
			filtradas_motivos: [
				['zona', 20],
				['experiencia', 12]
			]
		};
		await ruta.fulfill({ response: res, json: stats });
	});
	await page.goto('/');
	await expect(
		page.getByText(
			'32 ofertas de lo tuyo están ocultas: 20 fuera de tu zona, 12 piden más experiencia. Hay 8 más de otros trabajos.'
		)
	).toBeVisible();
	await page.getByRole('button', { name: 'Ver ocultas' }).click();
	await expect(page.getByRole('tab', { name: /^Filtradas/ })).toHaveAttribute(
		'aria-selected',
		'true'
	);
});

test('si solo hay ocultas de otros trabajos, «Ver ocultas» abre esas', async ({ page }) => {
	await page.route('**/api/stats', async (ruta) => {
		const res = await ruta.fetch();
		const stats = {
			...(await res.json()),
			filtradas: 40,
			filtradas_rubro: 0,
			filtradas_motivos: []
		};
		await ruta.fulfill({ response: res, json: stats });
	});
	await page.goto('/');
	await expect(
		page.getByText('40 ofertas están ocultas porque son de otros trabajos.')
	).toBeVisible();
	await page.getByRole('button', { name: 'Ver ocultas' }).click();
	await expect(page).toHaveURL(/tab=filtradas&estacion=otros/);
});
