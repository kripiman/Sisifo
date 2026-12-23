import { expect, test, type Page } from '@playwright/test';
import { abrirPerfil, esperarPanel } from './paneles';

const datos = {
	MI_NOMBRE: 'Ana Prueba',
	MI_CORREO: 'ana.prueba@example.com',
	MI_TELEFONO: '+56 9 1234 5678',
	MI_COMUNA: 'Calama',
	MI_RUT: '12345678-5'
};

async function fijar(page: Page, cambios: Record<string, string | null>): Promise<void> {
	const res = await page.request.post('/api/ajustes', { data: { cambios } });
	expect(res.ok()).toBe(true);
}

test.afterEach(async ({ page }) => {
	await fijar(page, Object.fromEntries(Object.keys(datos).map((clave) => [clave, null])));
	await page.request.post('/api/carta', { data: { cuerpo: '' } });
});

test('los datos se guardan en Tu perfil y el RUT no vuelve a mostrarse', async ({ page }) => {
	await page.goto('/');
	const panel = await abrirPerfil(page);
	const guardar = panel.getByRole('button', { name: 'Guardar', exact: true });
	await panel.getByLabel('Tu nombre').fill('Ana Prueba');
	await panel.getByLabel('Teléfono').fill('123');
	await guardar.click();
	await expect(panel.getByRole('alert')).toContainText('Teléfono: no es un teléfono chileno');
	await panel.getByLabel('Teléfono').fill('+56 9 1234 5678');
	await panel.getByLabel('RUT', { exact: true }).fill('12.345.678-5');
	await guardar.click();
	await expect(panel.getByRole('button', { name: 'Descartar cambios' })).toBeHidden();

	await page.reload();
	await abrirPerfil(page);
	await expect(panel.getByLabel('Teléfono')).toHaveValue('+56 9 1234 5678');
	await expect(panel.getByLabel('RUT', { exact: true })).toHaveValue('');
	const ajustes = await (await page.request.get('/api/ajustes')).text();
	expect(ajustes).not.toContain('12345678');
});

test('la carta de una oferta se redacta, se guarda y se descarga con los datos', async ({
	page
}) => {
	await fijar(page, datos);
	const api = [{ id: 'groq', nombre: 'Groq', modelo: 'm', host: 'api.groq.com', local: false }];
	await page.route('**/api/agentes', (r) =>
		r.fulfill({
			json: { claude: false, agy: false, codex: false, kimi: false, api, trabajo: null }
		})
	);
	await page.route('**/carta/proponer', (r) =>
		r.fulfill({
			json: {
				cuerpo: 'Trabajo en soporte.\n\nMe interesa el cargo.',
				// Repetido a propósito: una clave repetida dejaba la app en «500».
				avisos: Array(2).fill('Dice «9 años» y tu CV no lo respalda.'),
				ia: 'Groq'
			}
		})
	);
	await page.goto('/');
	await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	await esperarPanel(detalle);
	await detalle.getByText('Carta de presentación', { exact: true }).click();
	await detalle.getByRole('button', { name: 'Redactar con IA por API' }).click();
	const texto = detalle.getByRole('textbox', { name: 'Texto de la carta' });
	await expect(texto).toHaveValue(/^Trabajo en soporte/);
	await expect(detalle.getByText('Dice «9 años»')).toHaveCount(2);
	const word = detalle.getByRole('link', { name: 'Descargar Word' });
	await expect(word).toHaveCount(0);

	await detalle.getByRole('button', { name: 'Guardar carta' }).click();
	const completa = detalle.getByRole('region', { name: 'Así queda' });
	await expect(completa).toContainText('ana.prueba@example.com · +56 9 1234 5678 · Calama');
	await expect(completa).toContainText('Atentamente,\nAna Prueba');
	await expect(completa).not.toContainText('12.345.678-5');
	await detalle.getByRole('checkbox', { name: 'Incluir RUT' }).check();
	await expect(completa).toContainText('RUT 12.345.678-5');

	const [descarga] = await Promise.all([page.waitForEvent('download'), word.click()]);
	expect(descarga.suggestedFilename()).toMatch(/^carta-[a-z0-9-]+\.docx$/);

	await texto.fill('');
	await detalle.getByRole('button', { name: 'Guardar carta' }).click();
	await expect(completa).toHaveCount(0);
});

test('el borrador de una oferta sigue editable al volver a abrirla', async ({ page }) => {
	await fijar(page, datos);
	await page.goto('/');
	const oferta = page.getByRole('button', { name: 'Técnico de prueba uno' });
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	const seccion = detalle.locator('summary', { hasText: 'Carta de presentación' });
	const texto = detalle.getByRole('textbox', { name: 'Texto de la carta' });
	const guardar = detalle.getByRole('button', { name: 'Guardar carta' });
	await oferta.click();
	await esperarPanel(detalle);
	await page.keyboard.press('Escape');
	await expect(detalle).toBeHidden();

	await oferta.click();
	await esperarPanel(detalle);
	await seccion.click();
	await texto.fill('Borrador.');
	await expect(guardar).toBeEnabled();
	await page.keyboard.press('Escape');
	await expect(detalle).toBeHidden();

	await oferta.click();
	await esperarPanel(detalle);
	await expect(seccion).toContainText('Sin guardar');
	await seccion.click();
	await expect(texto).toHaveValue('Borrador.');
	await guardar.click();
	const completa = detalle.getByRole('region', { name: 'Así queda' });
	await expect(completa).toContainText('Borrador.');
	await texto.fill('');
	await guardar.click();
	await expect(completa).toHaveCount(0);
});

test('Tu perfil avisa que la carta base se guarda aparte', async ({ page }) => {
	await fijar(page, datos);
	await page.goto('/');
	const panel = await abrirPerfil(page);
	const nota = panel.getByText('La carta base se guarda aparte');
	const texto = panel.getByRole('textbox', { name: 'Texto de la carta' });
	const guardar = panel.getByRole('button', { name: 'Guardar carta' });
	await panel.locator('summary', { hasText: 'Carta base' }).click();
	await texto.fill('Mi carta.');
	await expect(nota).toBeVisible();
	await guardar.click();
	await expect(nota).toBeHidden();
	await texto.fill('');
	await guardar.click();
	await expect(nota).toBeHidden();
});
