import { expect, test, type Locator, type Page } from '@playwright/test';
import { abrirAjustes } from './paneles';
import type { EstadoProveedor, Proveedor } from '../src/lib/proveedoresApi.ts';

const CLAVE_GROQ = 'clave-ficticia-groq';
const CLAVE_GOOGLE = 'clave-ficticia-google';

interface RespuestaSimulada {
	estado: EstadoProveedor;
	modelos: string[];
}

async function abrirClaves(page: Page): Promise<Locator> {
	const dialogo = await abrirAjustes(page, 'Claves');
	await expect(dialogo.getByRole('region', { name: 'Proveedores de IA' })).toBeVisible();
	return dialogo;
}

async function simularPruebas(
	page: Page,
	resultados: Record<string, RespuestaSimulada>
): Promise<void> {
	await page.route('**/api/ia/proveedores/*/probar', async (ruta) => {
		const id = new URL(ruta.request().url()).pathname.split('/').at(-2) ?? '';
		const simulado = resultados[id];
		if (!simulado) {
			await ruta.abort();
			return;
		}
		const res = await page.request.get('/api/ia/proveedores');
		expect(res.ok()).toBe(true);
		const { proveedores } = (await res.json()) as { proveedores: Proveedor[] };
		const fila = proveedores.find((p) => p.id === id);
		if (!fila) {
			await ruta.abort();
			return;
		}
		await ruta.fulfill({
			json: {
				...fila,
				estado: simulado.estado,
				modelos: simulado.modelos,
				probada: new Date().toISOString()
			}
		});
	});
}

test('agrega claves, prueba estados, reordena, no expone valores y las quita', async ({ page }) => {
	const revisiones: Promise<void>[] = [];
	page.on('response', (res) => {
		const ruta = new URL(res.url()).pathname;
		if (ruta === '/api/ajustes' || ruta === '/api/ia/proveedores') {
			revisiones.push(
				res.text().then((cuerpo) => {
					expect(cuerpo, `${res.request().method()} ${ruta}`).not.toContain(CLAVE_GROQ);
					expect(cuerpo, `${res.request().method()} ${ruta}`).not.toContain(CLAVE_GOOGLE);
				})
			);
		}
	});

	await simularPruebas(page, {
		groq: { estado: 'funciona', modelos: ['modelo-ficticio-groq'] },
		google: { estado: 'clave', modelos: [] }
	});

	try {
		await page.goto('/');
		let dialogo = await abrirClaves(page);
		let lista = dialogo.getByRole('region', { name: 'Proveedores de IA' });
		let agregar = dialogo.getByRole('region', { name: 'Agregar un proveedor' });
		await expect(lista.getByText('Aún no hay claves. Con una basta para empezar.')).toBeVisible();

		await agregar.getByRole('button', { name: 'Agregar: Groq' }).click();
		const campoGroq = dialogo.getByLabel('Groq: clave nueva');
		await expect(campoGroq).toHaveAttribute('type', 'password');
		await campoGroq.fill(CLAVE_GROQ);
		await dialogo.getByRole('button', { name: 'Guardar', exact: true }).click();

		const filaGroq = lista
			.getByRole('listitem')
			.filter({ has: page.getByRole('heading', { name: 'Groq' }) });
		await expect(filaGroq.getByRole('status')).toHaveText('Groq: Funciona');
		await expect(campoGroq).toBeHidden();

		await agregar.getByRole('button', { name: 'Agregar: Google AI Studio' }).click();
		const campoGoogle = dialogo.getByLabel('Google AI Studio: clave nueva');
		await expect(campoGoogle).toHaveAttribute('type', 'password');
		await campoGoogle.fill(CLAVE_GOOGLE);
		await dialogo.getByRole('button', { name: 'Guardar', exact: true }).click();

		const filaGoogle = lista
			.getByRole('listitem')
			.filter({ has: page.getByRole('heading', { name: 'Google AI Studio' }) });
		await expect(filaGoogle.getByRole('status')).toHaveText('Google AI Studio: Clave inválida');

		await filaGoogle.getByRole('button', { name: 'Usar primero: Google AI Studio' }).click();
		// El botón desaparece: el foco queda en la misma fila.
		const probarGoogle = filaGoogle.getByRole('button', { name: 'Probar: Google AI Studio' });
		await expect(probarGoogle).toBeFocused();
		await probarGoogle.press('Enter');
		await expect(probarGoogle).toBeEnabled();
		await expect(probarGoogle).toBeFocused();
		await expect(lista.getByRole('listitem').nth(0).getByRole('heading')).toHaveText(
			/^\s*1\s*Google AI Studio\s*$/
		);
		await expect(lista.getByRole('listitem').nth(1).getByRole('heading')).toHaveText(
			/^\s*2\s*Groq\s*$/
		);

		await filaGroq.getByRole('button', { name: 'Cambiar clave: Groq' }).click();
		await expect(dialogo.getByLabel('Groq: clave nueva')).toHaveValue('');
		await expect(dialogo.getByLabel('Groq: clave nueva')).toHaveAttribute('type', 'password');
		await dialogo.getByRole('button', { name: 'Cancelar', exact: true }).click();

		await page.reload();
		dialogo = await abrirClaves(page);
		lista = dialogo.getByRole('region', { name: 'Proveedores de IA' });
		agregar = dialogo.getByRole('region', { name: 'Agregar un proveedor' });
		await expect(lista.getByRole('listitem').nth(0).getByRole('heading')).toHaveText(
			/^\s*1\s*Google AI Studio\s*$/
		);
		await expect(lista.getByRole('listitem').nth(1).getByRole('heading')).toHaveText(
			/^\s*2\s*Groq\s*$/
		);
		await expect(
			lista
				.getByRole('listitem')
				.filter({ has: page.getByRole('heading', { name: 'Google AI Studio' }) })
				.getByRole('status')
		).toHaveText('Google AI Studio: Clave inválida');
		await expect(
			lista
				.getByRole('listitem')
				.filter({ has: page.getByRole('heading', { name: 'Groq' }) })
				.getByRole('status')
		).toHaveText('Groq: Funciona');

		await lista.getByRole('button', { name: 'Quitar: Google AI Studio' }).click();
		await lista
			.getByRole('group', { name: 'Quitar: Google AI Studio' })
			.getByRole('button', { name: 'Sí, quitar' })
			.click();
		await expect(agregar.getByRole('button', { name: 'Agregar: Google AI Studio' })).toBeVisible();

		await lista.getByRole('button', { name: 'Quitar: Groq' }).click();
		await lista
			.getByRole('group', { name: 'Quitar: Groq' })
			.getByRole('button', { name: 'Sí, quitar' })
			.click();
		await expect(agregar.getByRole('button', { name: 'Agregar: Groq' })).toBeVisible();
		await expect(lista.getByText('Aún no hay claves. Con una basta para empezar.')).toBeVisible();

		expect(revisiones.length).toBeGreaterThan(0);
		await Promise.all(revisiones);
	} finally {
		// Quitar las claves no borra IA_ORDEN; además asegura la base limpia si la prueba falla antes.
		await page.request.post('/api/ajustes', {
			data: { cambios: { IA_KEY_GROQ: null, IA_KEY_GOOGLE: null, IA_ORDEN: null } }
		});
	}
});

test('Escape cierra la ventana y devuelve el foco', async ({ page }) => {
	await simularPruebas(page, {});
	await page.goto('/');
	const dialogo = await abrirClaves(page);

	await page.keyboard.press('Escape');
	await expect(dialogo).toBeHidden();
	await expect(page.getByRole('button', { name: 'Ajustes', exact: true })).toBeFocused();
});

test('una clave a medio escribir no queda al cambiar de pestaña', async ({ page }) => {
	await simularPruebas(page, {});
	await page.goto('/');
	const dialogo = await abrirClaves(page);
	const agregar = dialogo.getByRole('button', { name: 'Agregar: Groq' });
	await agregar.click();
	await dialogo.getByLabel('Groq: clave nueva').fill(CLAVE_GROQ);
	await dialogo.getByRole('tab', { name: 'Filtros' }).click();
	await dialogo.getByRole('tab', { name: 'Claves' }).click();
	await agregar.click();
	await expect(dialogo.getByLabel('Groq: clave nueva')).toHaveValue('');
});

test('una clave que ya no se puede leer se ve sin abrir las opciones avanzadas', async ({
	page
}) => {
	await page.route('**/api/ajustes', async (ruta) => {
		const res = await ruta.fetch();
		const cuerpo = await res.json();
		Object.assign(cuerpo.campos.APIFY_TOKEN, { configurado: false, ilegible: true });
		await ruta.fulfill({ response: res, json: cuerpo });
	});
	await page.goto('/');
	const dialogo = await abrirClaves(page);
	await expect(dialogo.getByRole('button', { name: /Clave de Apify/ }).first()).toBeVisible();
	await expect(dialogo.getByText(/No se puede leer/)).toBeVisible();
});
