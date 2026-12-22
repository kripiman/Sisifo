import { expect, test, type Locator, type Page } from '@playwright/test';

async function abrirOpcion(page: Page, opcion: string): Promise<void> {
	await page.getByRole('button', { name: 'Más opciones' }).first().click();
	await page.getByRole('menuitem', { name: opcion }).click();
}

// Si la hoja aún se mueve, Playwright reintenta el clic con otra alineación de scroll y la cierra.
async function esperarPanel(panel: Locator): Promise<void> {
	await expect(panel.locator('.Drawer-sheet')).toBeInViewport({ ratio: 1 });
}

async function abrirAjustes(page: Page): Promise<void> {
	await abrirOpcion(page, 'Ajustes');
	await esperarPanel(page.getByRole('dialog', { name: 'Ajustes' }));
}

test('abre el detalle de una oferta y lo cierra con Escape', async ({ page }) => {
	await page.goto('/');
	const titulo = page.getByRole('button', { name: 'Técnico de prueba uno' });
	await titulo.click();

	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	await expect(detalle.getByText('Aviso ficticio para las pruebas.')).toBeInViewport();
	await page.keyboard.press('Escape');
	await expect(detalle).toBeHidden();
	await expect(titulo).toBeFocused();
});

test('marcar postulada mueve la oferta a Seguimiento y persiste', async ({ page }) => {
	await page.goto('/');
	await page.getByRole('button', { name: 'Técnico de prueba dos' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba dos' });
	await esperarPanel(detalle);
	const paso = detalle.getByRole('button', { name: 'Postulada', exact: true });
	await paso.click();
	await expect(paso).toHaveAttribute('aria-current', 'step');

	await page.goto('/?tab=en-viaje');
	const fila = page.getByRole('article', { name: 'Técnico de prueba dos' });
	await expect(fila).toHaveAttribute('data-status', 'postulada');
	await page.goto('/');
	await expect(page.getByRole('article', { name: 'Técnico de prueba uno' })).toBeVisible();
	await expect(fila).toHaveCount(0);
});

test('los ajustes guardados siguen al recargar', async ({ page }) => {
	await page.goto('/');
	await abrirAjustes(page);
	const campo = page.getByRole('textbox', { name: 'Máximo de años de experiencia' });
	await campo.fill('4');
	await page.getByRole('button', { name: 'Guardar', exact: true }).click();
	await expect(page.getByRole('button', { name: 'Descartar cambios' })).toBeHidden();

	await page.reload();
	await abrirAjustes(page);
	await expect(campo).toHaveValue('4');
});

test('el cambio de tema termina y se recuerda', async ({ page }) => {
	const fondo = () => page.evaluate(() => getComputedStyle(document.body).backgroundColor);
	await page.goto('/');
	const claro = await fondo();
	await abrirOpcion(page, 'Tema oscuro');
	await expect(page.locator('html.cambiando-tema')).toHaveCount(1);
	await expect(page.locator('html.cambiando-tema')).toHaveCount(0);
	const oscuro = await fondo();
	expect(oscuro).not.toBe(claro);

	await page.reload();
	expect(await fondo()).toBe(oscuro);
});

test('ocultar la barra no corta el aviso del agente', async ({ page }) => {
	const trabajo = (estado: string) => ({
		tipo: 'buscar',
		agente: 'claude',
		inicio: new Date().toISOString(),
		fin: null,
		estado,
		log: '',
		resumen: null,
		nuevas: null
	});
	let estado = 'corriendo';
	await page.route('**/api/agentes', (r) =>
		r.fulfill({ json: { claude: true, agy: false, trabajo: trabajo(estado) } })
	);
	await page.route('**/api/agentes/trabajo', (r) => r.fulfill({ json: trabajo(estado) }));
	await page.goto('/');
	await expect(page.getByRole('button', { name: /^Agente/ })).toBeVisible();
	await abrirOpcion(page, 'Ocultar barra');
	await expect(page.getByRole('button', { name: /^Agente/ })).toBeHidden();

	const recarga = page.waitForRequest(/\/api\/listings/);
	estado = 'ok';
	await recarga;
});
