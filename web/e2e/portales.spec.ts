import { expect, test } from '@playwright/test';
import { agentes } from './paneles.ts';

const api = [{ id: 'groq', nombre: 'Groq', modelo: 'm', host: 'api.groq.com', local: false }];

test('sin el complemento, la IA lo ofrece y al agregarlo se puede buscar', async ({ page }) => {
	await page.route('**/api/agentes', (r) =>
		r.fulfill({ json: { ...agentes, api, complemento: 'falta' } })
	);
	let terminar = (): void => undefined;
	const descarga = new Promise<void>((listo) => (terminar = listo));
	await page.route('**/api/complemento', async (r) => {
		expect(r.request().postData()).toBeNull();
		await descarga;
		await r.fulfill({ json: { ok: true } });
	});
	await page.goto('/');
	await page.getByRole('button', { name: 'IA', exact: true }).click();
	const panel = page.getByRole('region', { name: 'Búsqueda con IA' });
	const buscar = panel.getByRole('button', { name: 'Buscar con IA' });
	await expect(buscar).toBeDisabled();

	await panel.getByRole('button', { name: 'Agregar más portales' }).click();
	await expect(panel.getByRole('button', { name: 'Descargando…' })).toBeDisabled();
	terminar();
	await expect(panel.getByText('Listo: Sísifo ya puede leer LinkedIn')).toBeFocused();
	await expect(buscar).toBeEnabled();
});

test('en Ajustes muestra por qué no se pudo agregar, y al reintentar no pierde el foco', async ({
	page
}) => {
	await page.route('**/api/agentes', (r) =>
		r.fulfill({ json: { ...agentes, complemento: 'falta' } })
	);
	const error = 'el complemento descargado no es el esperado; no se instaló';
	let falla = true;
	await page.route('**/api/complemento', (r) =>
		r.fulfill(falla ? { status: 500, json: { error } } : { json: { ok: true } })
	);
	await page.goto('/');
	await page.getByRole('button', { name: 'Ajustes' }).click();
	await page.getByRole('tab', { name: 'Fuentes' }).click();
	const agregar = page.getByRole('button', { name: 'Agregar más portales' });
	await agregar.click();
	await expect(page.getByRole('alert').filter({ hasText: error })).toBeVisible();
	await expect(agregar).toBeFocused();
	falla = false;
	await agregar.click();
	await expect(page.getByRole('dialog').getByText('Listo: Sísifo ya puede leer')).toBeFocused();
});

test('donde no hay complemento lo dice y no ofrece el botón', async ({ page }) => {
	await page.route('**/api/agentes', (r) =>
		r.fulfill({ json: { ...agentes, complemento: 'sin_version' } })
	);
	await page.goto('/');
	await page.getByRole('button', { name: 'Ajustes' }).click();
	await page.getByRole('tab', { name: 'Fuentes' }).click();
	await expect(page.getByText('no hay un complemento para su sistema')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Agregar más portales' })).toHaveCount(0);
});

test('la app de escritorio ofrece buscar con radar cerrado y muestra lo que quedó', async ({
	page
}) => {
	await page.addInitScript(() => {
		let activo = false;
		let falla = false;
		Object.assign(window, {
			__RADAR_ESCRITORIO__: true,
			__RADAR_INICIO__: true,
			fallar: () => (falla = true),
			__TAURI_INTERNALS__: {
				metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main' } },
				transformCallback: () => 1,
				invoke: async (comando: string) => {
					if (comando === 'plugin:autostart|is_enabled') return activo;
					if (!comando.startsWith('plugin:autostart|')) return null;
					if (falla) throw new Error('acceso denegado');
					activo = comando === 'plugin:autostart|enable';
					return null;
				}
			}
		});
	});
	await page.goto('/');
	await page.getByRole('button', { name: 'Ajustes' }).click();
	await page.getByRole('tab', { name: 'Fuentes' }).click();
	const casilla = page.getByRole('checkbox', { name: /aunque Sísifo esté cerrado/ });
	await expect(casilla).not.toBeChecked();
	await casilla.click();
	await expect(casilla).toBeChecked();

	await page.evaluate(() => (window as unknown as { fallar: () => void }).fallar());
	await casilla.click();
	await expect(page.getByRole('alert').filter({ hasText: 'No se pudo cambiar' })).toBeVisible();
	await expect(casilla).toBeChecked();
});

test('Fuentes no ofrece buscar con radar cerrado en el navegador ni la fuente en pausa', async ({
	page
}) => {
	await page.goto('/');
	await page.getByRole('button', { name: 'Ajustes' }).click();
	await page.getByRole('tab', { name: 'Fuentes' }).click();
	await expect(page.getByRole('checkbox', { name: /al abrir Sísifo/ })).toBeVisible();
	await expect(page.getByRole('checkbox', { name: 'BNE' })).toBeVisible();
	await expect(page.getByRole('checkbox', { name: 'Empleos Públicos' })).toHaveCount(0);
	await expect(page.getByRole('checkbox', { name: /aunque Sísifo esté cerrado/ })).toHaveCount(0);
});
