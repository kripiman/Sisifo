import { expect, test } from '@playwright/test';
import { abrirPerfil } from './paneles';

test('los cargos quedan en óvalos y se quitan con el teclado', async ({ page }) => {
	const cambios = { PROFILES: null, PROFILE_NORTE_QUERIES: null, PROFILE_NORTE_LOCATIONS: null };
	await page.request.post('/api/ajustes', { data: { cambios } });
	await page.goto('/');
	const panel = await abrirPerfil(page);
	await panel.getByRole('button', { name: 'Agregar perfil' }).click();
	await panel.getByRole('textbox', { name: 'Nombre' }).last().fill('norte');
	const perfil = panel.getByRole('group', { name: 'Perfil norte' });
	const campo = perfil.getByRole('textbox', { name: 'Cargos' });
	const cargos = perfil.getByRole('listitem');

	await campo.pressSequentially('mesa de ayuda,soporte ti');
	await campo.press('Enter');
	await campo.pressSequentially('NOC, Soporte TI,');
	await expect(cargos).toHaveText(['mesa de ayuda', 'soporte ti', 'NOC']);

	await campo.press('Backspace');
	await expect(cargos).toHaveText(['mesa de ayuda', 'soporte ti']);
	await campo.press('ArrowLeft');
	await page.keyboard.press('Delete');
	await expect(cargos).toHaveText(['mesa de ayuda']);

	await panel.getByRole('button', { name: 'Guardar', exact: true }).click();
	await expect(panel.getByText('Ajustes guardados')).toBeVisible();
	const { campos } = await (await page.request.get('/api/ajustes')).json();
	expect(campos.PROFILE_NORTE_QUERIES.valor).toBe('mesa de ayuda');
	await page.request.post('/api/ajustes', { data: { cambios } });
});

test('la comuna fija la zona y se puede aceptar trabajo fuera', async ({ page }) => {
	const cambios = { MI_COMUNA: null, TRABAJO_FUERA: null };
	await page.request.post('/api/ajustes', { data: { cambios } });
	await page.goto('/');
	const panel = await abrirPerfil(page);
	const comuna = panel.getByLabel('Comuna o ciudad');
	const fuera = panel.getByRole('checkbox', {
		name: 'Disponible para trabajar fuera de mi región'
	});

	await expect(fuera).toHaveCount(0);
	await comuna.fill('Springfield');
	await expect(panel.getByText('«Springfield» no está entre las comunas')).toBeVisible();
	await comuna.fill('calama');
	await expect(panel.getByText('Tu región: Antofagasta')).toBeVisible();
	await expect(fuera).not.toBeChecked();
	await fuera.check();
	await panel.getByRole('button', { name: 'Guardar', exact: true }).click();
	await expect(panel.getByText('Ajustes guardados')).toBeVisible();

	await page.reload();
	await abrirPerfil(page);
	await expect(fuera).toBeChecked();
	await page.request.post('/api/ajustes', { data: { cambios } });
});
