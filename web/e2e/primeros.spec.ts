import { expect, test, type Page } from '@playwright/test';
import { abrirAjustes, abrirPerfil, CARGOS_DE_PRUEBA, SIN_CARGOS } from './paneles';

const guardar = async (page: Page, cambios: Record<string, string | null>) => {
	const res = await page.request.post('/api/ajustes', { data: { cambios } });
	expect(res.ok()).toBe(true);
};

const tarjeta = (page: Page) => page.getByRole('region', { name: 'Empieza por aquí' });
const siguiente = (page: Page) =>
	tarjeta(page).getByRole('button', { name: 'Siguiente', exact: true }).click();
const campoCargos = (page: Page) =>
	tarjeta(page).getByRole('combobox', { name: 'Cargos a los que postulas' });

/** Responde las búsquedas sin salir a los portales y cuenta cuántas se pidieron. */
async function contarBusquedas(page: Page): Promise<() => number> {
	let veces = 0;
	await page.route('**/api/run', (ruta) => {
		veces += 1;
		return ruta.fulfill({ json: { por_fuente: [], nuevas: 0 } });
	});
	return () => veces;
}

test.describe('sin cargos', () => {
	test.beforeEach(({ page }) => guardar(page, SIN_CARGOS));
	test.afterEach(({ page }) =>
		guardar(page, { ...CARGOS_DE_PRUEBA, MI_COMUNA: null, MIS_ANIOS: null, SOURCES: null })
	);

	test('la guía pregunta de a un paso, guarda y busca antes de ofrecer una IA', async ({
		page
	}) => {
		const busquedas = await contarBusquedas(page);
		await page.goto('/');
		const guia = tarjeta(page);

		await expect(guia.getByText('Paso 1 de 5')).toBeVisible();
		await expect(guia.getByLabel('RUT')).toHaveCount(0);
		await guia.getByLabel('Comuna o ciudad').fill('Calma');
		await expect(guia.getByText('«Calma» no está entre las comunas de Chile')).toBeVisible();
		await guia.getByLabel('Comuna o ciudad').fill('Calama');
		await expect(guia.getByText('Tu región: Antofagasta')).toBeVisible();
		await siguiente(page);

		await expect(guia.getByRole('heading', { name: '¿Qué trabajo buscas?' })).toBeFocused();
		await siguiente(page);
		await expect(guia.getByRole('alert')).toHaveText('Escribe al menos un cargo para buscar.');
		const cargo = campoCargos(page);
		await expect(cargo).toBeFocused();
		await cargo.pressSequentially('supervisor / administrador de bodega');
		await cargo.press('Enter');
		await expect(guia.getByRole('alert')).toHaveCount(0);
		await expect(guia.getByRole('listitem')).toHaveText([
			'supervisor de bodega',
			'administrador de bodega',
			'encargado de bodega',
			'jefe de bodega',
			'supervisor de logística',
			'supervisor de centro de distribución'
		]);
		await expect(guia.getByText('Sísifo agregó otros nombres con que se publica')).toBeVisible();
		await guia.getByRole('button', { name: 'Quitar supervisor de logística' }).click();
		await guia.getByRole('button', { name: 'Quitar administrador de bodega' }).click();
		await siguiente(page);

		await guia.getByLabel('Años de experiencia').fill('3');
		await siguiente(page);

		await expect(
			guia.getByText('Vamos a buscar: supervisor de bodega, encargado de bodega, jefe de bodega')
		).toBeVisible();
		for (const portal of ['ChileTrabajos', 'BNE', 'Get on Board']) {
			await expect(guia.getByRole('checkbox', { name: portal })).toBeChecked();
		}
		for (const portal of ['Computrabajo', 'Trabajando.cl', 'Firstjob', 'Bolsa UCN']) {
			await expect(guia.getByRole('checkbox', { name: portal })).not.toBeChecked();
		}
		await guia.getByRole('checkbox', { name: 'Get on Board' }).uncheck();
		await guia.getByRole('checkbox', { name: 'Firstjob' }).check();
		expect(busquedas()).toBe(0);
		await guia.getByRole('button', { name: 'Guardar y buscar' }).click();

		await expect(guia.getByRole('heading', { name: '¿Quieres sumar una IA?' })).toBeFocused();
		await expect.poll(busquedas).toBe(1);
		const { campos } = await (await page.request.get('/api/ajustes')).json();
		expect(campos.PROFILE_BUSQUEDA_QUERIES.valor).toBe(
			'supervisor de bodega,encargado de bodega,jefe de bodega,supervisor de centro de distribución'
		);
		expect(campos.MI_COMUNA.valor).toBe('Calama');
		expect(campos.MIS_ANIOS.valor).toBe('3');
		expect(campos.SOURCES.valor).toBe('chiletrabajos,bne,firstjob');

		await expect(guia.getByRole('link', { name: 'Obtener clave de Groq' })).toBeVisible();
		await expect(
			guia.getByRole('link', { name: 'Obtener clave de Google AI Studio' })
		).toBeVisible();
		await expect(guia.getByRole('link', { name: 'Obtener clave de Mistral' })).toBeHidden();
		await guia.getByText('Ver otros servicios').click();
		await expect(guia.getByRole('link', { name: 'Obtener clave de Mistral' })).toBeVisible();
		await guia.getByRole('button', { name: 'Terminar sin IA' }).click();
		await expect(guia).toHaveCount(0);
		await expect(page.getByRole('tab', { name: /^Nuevas/ })).toBeFocused();
		expect(busquedas()).toBe(1);
	});

	test('sin ofertas todavía, bajo el paso de la IA se ve que está buscando', async ({ page }) => {
		await page.route('**/api/listings?*', (ruta) => ruta.fulfill({ json: [] }));
		let responder = (): void => undefined;
		const pausa = new Promise<void>((listo) => (responder = listo));
		await page.route('**/api/run', async (ruta) => {
			await pausa;
			await ruta.fulfill({ json: { por_fuente: [], nuevas: 0 } });
		});
		await page.goto('/');
		const nota = page.getByText('Puede tardar unos minutos.');
		await siguiente(page);
		await campoCargos(page).fill('chofer');
		await siguiente(page);
		await siguiente(page);
		await expect(nota).toHaveCount(0);
		await tarjeta(page).getByRole('button', { name: 'Guardar y buscar' }).click();
		await expect(tarjeta(page).getByText('Paso 5 de 5')).toBeVisible();
		await expect(nota).toBeVisible();
		responder();
		await expect(nota).toHaveCount(0);
	});

	test('volver atrás conserva lo escrito, con el botón y con el navegador', async ({ page }) => {
		await page.goto('/');
		const guia = tarjeta(page);
		await guia.getByLabel('Tu nombre').fill('Ana Prueba');
		await siguiente(page);
		await campoCargos(page).pressSequentially('chofer');
		await campoCargos(page).press('Enter');
		await siguiente(page);
		await expect(guia.getByText('Paso 3 de 5')).toBeVisible();
		await page.goBack();
		await expect(guia.getByText('Paso 2 de 5')).toBeVisible();
		await expect(guia.getByRole('listitem')).toHaveText(['chofer', 'conductor']);
		await page.goBack();
		await expect(guia.getByText('Paso 1 de 5')).toBeVisible();
		await expect(guia.getByLabel('Tu nombre')).toHaveValue('Ana Prueba');
		await siguiente(page);
		await guia.getByRole('button', { name: 'Atrás' }).click();
		await expect(guia.getByRole('heading', { name: 'Empieza por aquí' })).toBeFocused();
		// Cambiar de pestaña no devuelve la guía al principio.
		await siguiente(page);
		await page.getByRole('tab', { name: /^Todas/ }).click();
		await expect(guia).toHaveCount(0);
		await page.getByRole('tab', { name: /^Nuevas/ }).click();
		await expect(guia.getByText('Paso 2 de 5')).toBeVisible();
	});

	test('un dato que la API rechaza devuelve a su paso', async ({ page }) => {
		await contarBusquedas(page);
		await page.goto('/');
		const guia = tarjeta(page);
		await guia.getByLabel('Teléfono').fill('no es un teléfono');
		await siguiente(page);
		await campoCargos(page).pressSequentially('chofer');
		await siguiente(page);
		await siguiente(page);
		await guia.getByRole('button', { name: 'Guardar y buscar' }).click();
		await expect(guia.getByText('Paso 1 de 5')).toBeVisible();
		await expect(guia.getByRole('alert')).toContainText('Teléfono');
	});

	test('un cargo escrito sin Enter se guarda con el primer clic', async ({ page }) => {
		await contarBusquedas(page);
		await page.goto('/');
		await siguiente(page);
		const cargo = campoCargos(page);
		await cargo.pressSequentially('chofer');
		const boton = tarjeta(page).getByRole('button', { name: 'Siguiente' });
		await boton.scrollIntoViewIfNeeded();
		await expect(cargo).toBeFocused();
		const { x, y, width, height } = (await boton.boundingBox())!;
		await page.mouse.move(x + width / 2, y + height / 2);
		await page.mouse.down();
		await page.waitForTimeout(100);
		await page.mouse.up();
		await expect(tarjeta(page).getByText('Paso 3 de 5')).toBeVisible();
		await siguiente(page);
		await tarjeta(page).getByRole('button', { name: 'Guardar y buscar' }).click();
		await expect(tarjeta(page).getByText('Paso 5 de 5')).toBeVisible();
		const { campos } = await (await page.request.get('/api/ajustes')).json();
		expect(campos.PROFILE_BUSQUEDA_QUERIES.valor).toBe('chofer,conductor');
	});

	test('guardar los cargos desde Ajustes también termina las preguntas', async ({ page }) => {
		await page.goto('/');
		await siguiente(page);
		const cargo = campoCargos(page);
		await cargo.pressSequentially('chofer');
		await cargo.press('Enter');
		const ajustes = await abrirAjustes(page, 'Filtros');
		await ajustes.getByRole('button', { name: 'Guardar', exact: true }).click();
		await expect(ajustes.getByText('Ajustes guardados')).toBeVisible();
		await page.keyboard.press('Escape');
		await expect(tarjeta(page)).toHaveCount(0);
	});

	test('volver a los cargos originales se puede guardar', async ({ page }) => {
		await contarBusquedas(page);
		await page.goto('/');
		await siguiente(page);
		await tarjeta(page).getByRole('button', { name: 'Volver a los originales' }).click();
		await siguiente(page);
		await siguiente(page);
		await tarjeta(page).getByRole('button', { name: 'Guardar y buscar' }).click();
		await tarjeta(page).getByRole('button', { name: 'Terminar sin IA' }).click();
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
		await expect(campoCargos(page)).toBeFocused();
		await expect(tarjeta(page).getByRole('alert')).toHaveText(
			'Escribe al menos un cargo para buscar.'
		);
	});

	test('«Usar mi CV» abre Tu perfil, y guardar allí no corta la guía', async ({ page }) => {
		await page.goto('/');
		await siguiente(page);
		await campoCargos(page).pressSequentially('chofer');
		await campoCargos(page).press('Enter');
		await tarjeta(page).getByRole('button', { name: 'Usar mi CV' }).click();
		const perfil = page.getByRole('dialog', { name: 'Tu perfil' });
		await expect(perfil).toBeVisible();
		await perfil.getByRole('button', { name: 'Guardar', exact: true }).click();
		await expect(perfil.getByText('Ajustes guardados')).toBeVisible();
		await page.keyboard.press('Escape');
		await expect(tarjeta(page).getByText('Paso 2 de 5')).toBeVisible();
		await expect(tarjeta(page).getByRole('listitem')).toHaveText(['chofer', 'conductor']);
	});

	test('en el teléfono, cada paso empieza con su número a la vista', async ({ page }) => {
		await contarBusquedas(page);
		await page.setViewportSize({ width: 390, height: 700 });
		await page.goto('/');
		const guia = tarjeta(page);
		for (let paso = 1; paso < 5; paso += 1) {
			if (paso === 2) await campoCargos(page).fill('supervisor / administrador de bodega');
			await guia.locator('button[type="submit"]').click();
			const avance = guia.getByText(`Paso ${paso + 1} de 5`);
			await expect(avance).toBeVisible();
			const tapado = () =>
				avance.evaluate((el) => {
					const { left, top, height } = el.getBoundingClientRect();
					return !el.contains(document.elementFromPoint(left + 5, top + height / 2));
				});
			await expect.poll(tapado, `paso ${paso + 1}`).toBe(false);
		}
	});

	test('en 320 px ningún paso se sale de la pantalla', async ({ page }) => {
		await contarBusquedas(page);
		await page.setViewportSize({ width: 320, height: 640 });
		await page.goto('/');
		const guia = tarjeta(page);
		for (let paso = 1; paso <= 5; paso += 1) {
			await expect(guia.getByText(`Paso ${paso} de 5`)).toBeVisible();
			if (paso === 2) await campoCargos(page).fill('supervisor / administrador de bodega');
			if (paso === 5) await guia.getByText('Ver otros servicios').click();
			const sobra = await page.evaluate(
				() => document.documentElement.scrollWidth - document.documentElement.clientWidth
			);
			expect(sobra, `paso ${paso}`).toBeLessThanOrEqual(0);
			if (paso < 5) await guia.locator('button[type="submit"]').click();
		}
	});
});

test('con cargos no hay primeras preguntas', async ({ page }) => {
	await page.goto('/');
	await expect(page.getByText('Técnico de prueba uno')).toBeVisible();
	await expect(tarjeta(page)).toHaveCount(0);
	await abrirPerfil(page);
});

test('la guía se puede repetir desde «Tu perfil» y dejar sin perder lo escrito', async ({
	page
}) => {
	await page.goto('/?tab=todas');
	const perfil = await abrirPerfil(page);
	await perfil.getByRole('button', { name: 'Repetir la guía de inicio' }).click();
	await expect(perfil).toBeHidden();
	const guia = tarjeta(page);
	await expect(guia.getByRole('heading', { name: 'Empieza por aquí' })).toBeFocused();
	await expect(guia.getByRole('button', { name: 'Salir', exact: true })).toBeVisible();
	await siguiente(page);
	await expect(guia.getByRole('listitem')).toHaveText(['Técnico de prueba']);
	await campoCargos(page).fill('chofer');
	await campoCargos(page).press('Enter');
	await guia.getByRole('button', { name: 'Salir', exact: true }).click();
	await expect(guia).toHaveCount(0);
	await expect(page.getByText('Quedan cambios sin guardar en Tu perfil')).toBeVisible();
	const { campos } = await (await page.request.get('/api/ajustes')).json();
	expect(campos.PROFILE_BUSQUEDA_QUERIES.valor).toBe('Técnico de prueba');
});

test('la página y los paneles se desplazan sin barra', async ({ page }) => {
	await page.goto('/');
	const barra = (selector: string) =>
		page
			.locator(selector)
			.first()
			.evaluate((el) => getComputedStyle(el).scrollbarWidth);
	expect(await barra('html')).toBe('none');
	await abrirPerfil(page);
	expect(await barra('dialog[open] .Ventana-contenido')).toBe('none');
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
