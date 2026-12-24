import { expect, test, type Locator, type Page } from '@playwright/test';
import { agentes, declararNombre, esperarPanel } from './paneles';

const MOVIL = { viewport: { width: 390, height: 844 }, hasTouch: true };
const OFERTA = 'Técnico de prueba uno';
const AVISO = 'Quedan cambios sin guardar en las preguntas de esta oferta';

async function abrir(page: Page): Promise<Locator> {
	await page.getByRole('button', { name: OFERTA }).click();
	const detalle = page.getByRole('dialog', { name: OFERTA });
	await esperarPanel(detalle);
	return detalle;
}

async function abrirPreguntas(page: Page): Promise<Locator> {
	const detalle = await abrir(page);
	await detalle.getByText('Preguntas de postulación').click();
	return detalle;
}

async function cerrar(page: Page, detalle: Locator): Promise<void> {
	await page.goBack();
	await expect(detalle).toBeHidden();
}

test.describe('en el teléfono', () => {
	test.use(MOVIL);

	test('una respuesta guardada que se edita sigue tras Atrás, con aviso', async ({ page }) => {
		const lista = await page.request.get('/api/listings', { params: { text: OFERTA } });
		const [{ id }] = (await lista.json()) as { id: number }[];
		const creada = await page.request.post(`/api/listings/${id}/respuestas`, {
			data: { pregunta: '¿Turnos?', respuesta: 'Sí' }
		});
		expect(creada.ok()).toBe(true);
		await page.goto('/');
		let detalle = await abrirPreguntas(page);
		const respuesta = detalle.getByRole('textbox', { name: '¿Turnos?' });
		const aviso = page.getByText(AVISO);

		await respuesta.fill('Sí, también de noche');
		await cerrar(page, detalle);
		await expect(aviso).toBeVisible();

		// Con un borrador se reabre desplegada.
		detalle = await abrir(page);
		await expect(respuesta).toBeVisible();
		await expect(respuesta).toHaveValue('Sí, también de noche');
		// El aviso breve tapa el botón mientras se ve.
		await expect(aviso).toHaveCount(0);
		await detalle.getByRole('button', { name: 'Guardar', exact: true }).click();
		await expect(detalle.getByRole('button', { name: 'Guardada', exact: true })).toBeVisible();
		await cerrar(page, detalle);
		await expect(aviso).toHaveCount(0);

		// Volver al texto guardado no es un cambio.
		detalle = await abrirPreguntas(page);
		await respuesta.fill('Otra cosa');
		await respuesta.fill('Sí, también de noche');
		await cerrar(page, detalle);
		await expect(aviso).toHaveCount(0);

		detalle = await abrirPreguntas(page);
		await respuesta.fill('Por borrar');
		await detalle.getByRole('button', { name: 'Borrar' }).click();
		await expect(respuesta).toHaveCount(0);
		await cerrar(page, detalle);
		await expect(aviso).toHaveCount(0);
	});

	test('una respuesta de la IA avisa solo si se la editó', async ({ page }) => {
		await declararNombre(page);
		await page.route('**/api/agentes', (r) => r.fulfill({ json: { ...agentes, claude: true } }));
		await page.route('**/api/listings/*/asistente', (r) =>
			r.fulfill({
				json: {
					ia: null,
					texto: '',
					respuestas: [{ pregunta: '¿Renta?', respuesta: 'A convenir', faltan: [], datos: [] }]
				}
			})
		);
		await page.goto('/');
		let detalle = await abrirPreguntas(page);
		await detalle.getByRole('textbox', { name: 'Preguntas del formulario' }).fill('¿Renta?');
		await detalle.getByRole('button', { name: 'Enviar' }).click();
		const respuesta = detalle.getByRole('textbox', { name: '¿Renta?' });
		await expect(respuesta).toHaveValue('A convenir');
		await cerrar(page, detalle);
		await expect(page.getByText(AVISO)).toHaveCount(0);

		detalle = await abrirPreguntas(page);
		await respuesta.fill('Un millón');
		await cerrar(page, detalle);
		await expect(page.getByText(AVISO)).toBeVisible();

		// Si el guardado termina con el detalle cerrado, ya no queda nada pendiente.
		let soltar = (): void => undefined;
		await page.route('**/api/listings/*/respuestas', async (r) => {
			if (r.request().method() === 'POST') await new Promise<void>((listo) => (soltar = listo));
			await r.continue();
		});
		detalle = await abrir(page);
		await expect(page.getByText(AVISO)).toHaveCount(0);
		await detalle.getByRole('button', { name: 'Guardar', exact: true }).click();
		await cerrar(page, detalle);
		const guardada = page.waitForResponse((r) => r.request().method() === 'POST');
		soltar();
		await guardada;
		detalle = await abrirPreguntas(page);
		await expect(detalle.getByRole('button', { name: 'Guardada', exact: true })).toHaveCount(2);
		await expect(page.getByText(AVISO)).toHaveCount(0);
		await cerrar(page, detalle);
		await expect(page.getByText(AVISO)).toHaveCount(0);
	});
});

test.describe('en la app Android', () => {
	test.use({
		...MOVIL,
		userAgent:
			'Mozilla/5.0 (Linux; Android 16; Prueba; wv) AppleWebKit/537.36 Version/4.0 Chrome/159.0.0.0 Mobile'
	});

	test('un mensaje a medio escribir se reabre una vez antes de salir', async ({ page }) => {
		await page.route('**/api/agentes', (r) => r.fulfill({ json: { ...agentes, claude: true } }));
		await page.goto('about:blank');
		await page.goto('/');
		const detalle = await abrirPreguntas(page);
		const cuadro = detalle.getByRole('textbox', { name: 'Preguntas del formulario' });
		await cuadro.fill('¿Disponibilidad inmediata?');
		await cerrar(page, detalle);
		await expect(page.getByText(AVISO)).toBeVisible();

		await page.goBack();
		await esperarPanel(detalle);
		await expect(detalle.getByText('Aquí quedan cambios sin guardar')).toBeVisible();
		await expect(cuadro).toHaveValue('¿Disponibilidad inmediata?');

		await cerrar(page, detalle);
		await page.goBack();
		await expect(page.getByText('Atrás otra vez para salir')).toBeVisible();
		await page.goBack();
		expect(page.url()).toBe('about:blank');
	});
});
