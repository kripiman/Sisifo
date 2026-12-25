import { expect, test } from '@playwright/test';
import { abrirAjustes } from './paneles';

const DESCARTAN = 'Palabras que descartan';

test.afterEach(async ({ page }) => {
	const res = await page.request.post('/api/ajustes', {
		data: { cambios: { EXCLUDE_KEYWORDS: null } }
	});
	expect(res.ok()).toBe(true);
});

test('las palabras del filtro van en óvalos, se guardan y se restauran', async ({ page }) => {
	await page.goto('/');
	const ajustes = await abrirAjustes(page, 'Filtros');
	const campo = ajustes.getByRole('textbox', { name: DESCARTAN });
	const palabras = ajustes.getByRole('list', { name: DESCARTAN }).getByRole('listitem');
	const guardar = ajustes.getByRole('button', { name: 'Guardar', exact: true });

	await expect(ajustes.getByRole('textbox', { name: 'Palabras que busco' })).toBeVisible();
	await campo.pressSequentially('vendedor de calle,bodega');
	await campo.press('Enter');
	await campo.pressSequentially('Vendedor de Calle, reponedor,');
	await expect(palabras).toHaveText(['vendedor de calle', 'bodega', 'reponedor']);

	await ajustes.getByRole('button', { name: 'Quitar bodega' }).click();
	await expect(palabras).toHaveText(['vendedor de calle', 'reponedor']);
	await expect(ajustes.getByRole('button', { name: 'Quitar reponedor' })).toBeFocused();
	await page.keyboard.press('Backspace');
	await expect(palabras).toHaveText(['vendedor de calle']);

	await guardar.click();
	await expect(ajustes.getByText('Ajustes guardados')).toBeVisible();
	const { campos } = await (await page.request.get('/api/ajustes')).json();
	expect(campos.EXCLUDE_KEYWORDS.valor).toBe('vendedor de calle');

	await page.reload();
	await abrirAjustes(page, 'Filtros');
	await expect(palabras).toHaveText(['vendedor de calle']);
	await ajustes.getByRole('button', { name: `Restaurar: ${DESCARTAN}` }).click();
	await expect(campo).toBeDisabled();
	await expect(ajustes.getByRole('button', { name: 'Quitar vendedor de calle' })).toBeDisabled();
	await guardar.click();
	await expect(palabras).toHaveCount(0);
	await expect(campo).toBeEnabled();
});

test('cerrar con Escape no pierde la palabra a medio escribir', async ({ page }) => {
	await page.goto('/');
	const ajustes = await abrirAjustes(page, 'Filtros');
	await ajustes.getByRole('textbox', { name: DESCARTAN }).pressSequentially('bodega');
	await page.keyboard.press('Escape');
	await expect(ajustes).toBeHidden();
	await expect(page.getByText('Quedan cambios sin guardar en Ajustes')).toBeVisible();

	await abrirAjustes(page, 'Filtros');
	await expect(ajustes.getByRole('list', { name: DESCARTAN }).getByRole('listitem')).toHaveText([
		'bodega'
	]);
	await ajustes.getByRole('button', { name: 'Descartar cambios' }).click();
});
