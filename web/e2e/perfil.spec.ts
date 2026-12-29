import { expect, test, type Page } from '@playwright/test';
import { abrirPerfil, CARGOS_DE_PRUEBA, SIN_CARGOS } from './paneles';

const guardarCambios = (page: Page, cambios: Record<string, string | null>) =>
	page.request.post('/api/ajustes', { data: { cambios } });

test('los cargos quedan en óvalos y se quitan con el teclado', async ({ page }) => {
	await guardarCambios(page, SIN_CARGOS);
	await page.goto('/');
	const panel = await abrirPerfil(page);
	const campo = panel.getByRole('combobox', { name: 'Cargos a los que postulas' });
	const cargos = panel
		.getByRole('list', { name: 'Cargos a los que postulas' })
		.getByRole('listitem');

	// Oficios que Sísifo no conoce: no agrega otros nombres.
	await campo.pressSequentially('cargo uno,cargo dos');
	await campo.press('Enter');
	await campo.pressSequentially('NOC, Cargo Dos,');
	await expect(cargos).toHaveText(['cargo uno', 'cargo dos', 'NOC']);

	await campo.press('Backspace');
	await expect(cargos).toHaveText(['cargo uno', 'cargo dos']);
	await campo.press('ArrowLeft');
	await page.keyboard.press('Delete');
	await expect(cargos).toHaveText(['cargo uno']);

	await panel.getByRole('button', { name: 'Guardar', exact: true }).click();
	await expect(panel.getByText('Ajustes guardados')).toBeVisible();
	const { campos } = await (await page.request.get('/api/ajustes')).json();
	expect(campos.PROFILE_BUSQUEDA_QUERIES.valor).toBe('cargo uno');
	await guardarCambios(page, CARGOS_DE_PRUEBA);
});

test('los perfiles guardados se ven como una lista y quedan en uno al editarla', async ({
	page
}) => {
	await guardarCambios(page, SIN_CARGOS);
	await guardarCambios(page, {
		PROFILES: 'norte,sur',
		PROFILE_NORTE_QUERIES: 'mesa de ayuda,soporte ti',
		PROFILE_NORTE_LOCATIONS: 'Calama',
		PROFILE_SUR_QUERIES: 'Soporte TI,noc',
		PROFILE_SUR_LOCATIONS: 'remoto'
	});
	await page.goto('/');
	const panel = await abrirPerfil(page);
	const campo = panel.getByRole('combobox', { name: 'Cargos a los que postulas' });
	const cargos = panel
		.getByRole('list', { name: 'Cargos a los que postulas' })
		.getByRole('listitem');
	const guardar = panel.getByRole('button', { name: 'Guardar', exact: true });
	await expect(cargos).toHaveText(['mesa de ayuda', 'soporte ti', 'noc']);
	await expect(panel.getByRole('button', { name: 'Descartar cambios' })).toHaveCount(0);

	await campo.fill(Array.from({ length: 18 }, (_, i) => `cargo ${i}`).join(',') + ',');
	await expect(panel.getByText('Son 21 cargos')).toBeVisible();
	await expect(guardar).toHaveAttribute('aria-disabled', 'true');
	await campo.press('Backspace');
	await expect(panel.getByText('Son 21 cargos')).toHaveCount(0);
	await guardar.click();
	await expect(panel.getByText('Ajustes guardados')).toBeVisible();

	const { campos } = await (await page.request.get('/api/ajustes')).json();
	expect(campos.PROFILES.valor).toBe('norte');
	expect(campos.PROFILE_NORTE_QUERIES.valor.split(',')).toHaveLength(20);
	expect(campos.PROFILE_NORTE_LOCATIONS.valor).toBe('Calama,remoto');
	expect(campos.PROFILE_SUR_QUERIES).toBeUndefined();
	await guardarCambios(page, CARGOS_DE_PRUEBA);
});

test('la comuna fija la zona y se puede aceptar trabajo fuera', async ({ page }) => {
	const cambios = { MI_COMUNA: null, TRABAJO_FUERA: null };
	await page.request.post('/api/ajustes', { data: { cambios } });
	await page.goto('/');
	const panel = await abrirPerfil(page);
	const comuna = panel.getByLabel('Comuna o ciudad');
	const fuera = panel.getByRole('checkbox', {
		name: 'Disponible para trabajar de forma presencial fuera de mi región'
	});

	await expect(fuera).toHaveCount(0);
	await comuna.fill('Springfield');
	await expect(panel.getByText('«Springfield» no está entre las comunas')).toBeVisible();
	await comuna.fill('calama');
	await expect(panel.getByText('Tu región: Antofagasta')).toBeVisible();
	await expect(fuera).not.toBeChecked();
	await expect(panel.getByText('Lo remoto de todo Chile se ve siempre.')).toBeVisible();
	await fuera.check();
	await expect(panel.getByText('Ves lo presencial de todo Chile')).toBeVisible();
	await panel.getByRole('button', { name: 'Guardar', exact: true }).click();
	await expect(panel.getByText('Ajustes guardados')).toBeVisible();

	await page.reload();
	await abrirPerfil(page);
	await expect(fuera).toBeChecked();
	await page.request.post('/api/ajustes', { data: { cambios } });
});

test('los años y la licencia parten sin responder y se guardan', async ({ page }) => {
	const cambios = { MIS_ANIOS: null, EXCLUDE_DRIVER_LICENSE: null, MAX_YEARS_EXPERIENCE: null };
	await guardarCambios(page, cambios);
	await page.goto('/');
	const panel = await abrirPerfil(page);
	const anios = panel.getByRole('textbox', { name: 'Años de experiencia en lo que buscas' });
	const licencia = panel.getByRole('group', { name: '¿Tienes licencia de conducir?' });

	await expect(anios).toHaveValue('');
	await expect(licencia.getByRole('radio', { checked: true })).toHaveCount(0);
	await anios.fill('3');
	await expect(panel.getByText('Se ocultan las ofertas que piden más de 4 años.')).toBeVisible();
	await licencia.getByRole('radio', { name: 'No' }).check();
	await panel.getByRole('button', { name: 'Guardar', exact: true }).click();
	await expect(panel.getByText('Ajustes guardados')).toBeVisible();

	await page.reload();
	await abrirPerfil(page);
	await expect(anios).toHaveValue('3');
	await expect(licencia.getByRole('radio', { name: 'No' })).toBeChecked();
	await guardarCambios(page, cambios);
});
