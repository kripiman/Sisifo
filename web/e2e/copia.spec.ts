import { expect, test } from '@playwright/test';
import { abrirAjustes } from './paneles';

test('guarda una copia de los datos y la recupera', async ({ page }) => {
	await page.goto('/');
	const ofertas = page.getByRole('button', { name: /^Técnico de prueba/ });
	await expect(ofertas.first()).toBeVisible();
	const antes = await ofertas.allTextContents();

	const ajustes = await abrirAjustes(page, 'Copia de datos');
	const [descarga] = await Promise.all([
		page.waitForEvent('download'),
		ajustes.getByRole('link', { name: 'Guardar copia' }).click()
	]);
	expect(descarga.suggestedFilename()).toMatch(/^radar-copia-\d{8}\.zip$/);

	const archivo = ajustes.getByLabel('Archivo de la copia (.zip)');
	const recuperar = ajustes.getByRole('button', { name: 'Recuperar', exact: true });
	const si = ajustes.getByRole('button', { name: 'Sí, cambiar' });
	await expect(recuperar).toBeDisabled();

	await archivo.setInputFiles('e2e/correr.sh');
	await recuperar.click();
	await si.click();
	await expect(ajustes.getByRole('alert')).toHaveText('el archivo no es una copia de radar');

	await archivo.setInputFiles(await descarga.path());
	await expect(ajustes.getByRole('alert')).toHaveCount(0);
	await recuperar.click();
	await expect(ajustes.getByRole('button', { name: 'Cancelar' })).toBeFocused();
	await Promise.all([page.waitForEvent('load'), si.click()]);
	await expect(ofertas.first()).toBeVisible();
	expect(await ofertas.allTextContents()).toEqual(antes);
});
