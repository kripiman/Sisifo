import { expect, test, type Page } from '@playwright/test';
import { reponerOfertas } from './paneles.ts';

const APP = 'http://radar.localhost/';
const INICIAL = 'http://tauri.localhost/index.html';

test.use({ viewport: { width: 390, height: 844 }, hasTouch: true });

type Comando = (args: Record<string, string>) => unknown;

/** La app de Android: la página sale de ella y `/api` va por sus comandos, como en `telefono.rs`. */
async function abrirApp(page: Page, comandos: Record<string, Comando> = {}): Promise<string[]> {
	const porRed: string[] = [];
	await page.route(`${APP}**`, async (ruta) => {
		const { pathname } = new URL(ruta.request().url());
		if (pathname.startsWith('/api')) {
			porRed.push(pathname);
			return ruta.abort();
		}
		const res = await page.request.get(pathname);
		await ruta.fulfill({
			status: res.status(),
			contentType: res.headers()['content-type'],
			body: await res.body()
		});
	});
	const api: Comando = async ({ metodo, ruta, cuerpo }) => {
		const res = await page.request.fetch(ruta, {
			method: metodo,
			data: cuerpo ?? undefined,
			headers: cuerpo ? { 'content-type': 'application/json' } : {}
		});
		return { estado: res.status(), cuerpo: await res.text() };
	};
	const todos: Record<string, Comando | undefined> = { api, ...comandos };
	await page.exposeFunction('llamarApp', async (nombre: string, args: Record<string, string>) => {
		try {
			return { valor: await todos[nombre]?.(args) };
		} catch (err: unknown) {
			return { fallo: String(err) };
		}
	});
	await page.addInitScript(() => {
		const w = window as unknown as Record<string, unknown> & {
			llamarApp(c: string, a: unknown): Promise<{ valor?: unknown; fallo?: string }>;
		};
		w.isTauri = true;
		w.__TAURI_INTERNALS__ = {
			invoke: async (comando: string, args: unknown) => {
				const { valor, fallo } = await w.llamarApp(comando, args);
				// Tauri rechaza con el texto, no con un `Error`.
				if (fallo !== undefined) throw fallo;
				return valor;
			}
		};
	});
	return porRed;
}

/**
 * La pantalla de `radar-app/shell`, que en el teléfono sale de la app. La paleta y la marca se sirven
 * del original: `radar-app/build.rs` las copia al compilar, y estas pruebas corren sin compilarla.
 */
async function servirInicial(page: Page): Promise<void> {
	await page.route('http://tauri.localhost/**', async (ruta) => {
		const { pathname } = new URL(ruta.request().url());
		const copiado = pathname.replace(/^\/marca\//, '/lib/assets/');
		const esCopia = copiado !== pathname || pathname === '/tokens.css';
		await ruta.fulfill({
			path: esCopia ? `src${copiado}` : `../crates/radar-app/shell${pathname}`
		});
	});
}

async function abrirCopia(page: Page): Promise<void> {
	await page.getByRole('button', { name: 'Ajustes' }).click();
	await page.getByRole('tab', { name: 'Copia de datos' }).click();
}

test.afterEach(async ({ page, request }) => {
	// Una prueba puede terminar con archivos de la página todavía en camino.
	await page.unrouteAll({ behavior: 'ignoreErrors' });
	await reponerOfertas(request);
});

test('con el motor en el teléfono, nada sale por la red de la página', async ({ page }) => {
	const porRed = await abrirApp(page);
	await page.goto(APP);
	const fila = page.getByRole('article').filter({ hasText: 'Técnico de prueba uno' });
	await fila.getByRole('button', { name: 'Marcar postulada' }).click();
	await expect(page.getByText('Marcada como postulada')).toBeVisible();
	await page.reload();
	await page.getByRole('tab', { name: 'Seguimiento' }).click();
	await expect(fila).toBeVisible();
	expect(porRed).toEqual([]);
});

test('en el teléfono no se ofrece lo que ahí no existe', async ({ page }) => {
	await abrirApp(page);
	await page.goto(APP);
	await expect(page.getByRole('article').first()).toBeVisible();
	await expect(page.locator('.agente')).toHaveCount(0);
	await page.getByRole('button', { name: 'Ajustes' }).click();
	await page.getByRole('tab', { name: 'Fuentes' }).click();
	await expect(page.getByRole('checkbox', { name: 'Get on Board' })).toBeVisible();
	await expect(page.getByRole('checkbox', { name: 'Página de empresa' })).toHaveCount(0);
	await expect(page.getByRole('button', { name: 'Agregar más portales' })).toHaveCount(0);
	await page.getByRole('tab', { name: 'Avisos y límites' }).click();
	await expect(page.getByLabel(/sin respuesta/i).first()).toBeVisible();
	await expect(page.getByRole('checkbox', { name: /escritorio/i })).toHaveCount(0);
	await page.getByRole('tab', { name: 'Claves' }).click();
	await page.getByText('Opciones avanzadas: Apify').click();
	await expect(page.getByText('Telegram')).toHaveCount(0);
});

test('guardar la copia la pide a la app y dice si quedó guardada', async ({ page }) => {
	const rutas: string[] = [];
	await abrirApp(page, {
		guardar: ({ ruta }) => {
			rutas.push(ruta);
			if (rutas.length > 2) throw 'no se pudo guardar el archivo';
			return rutas.length === 1;
		}
	});
	await page.goto(APP);
	await abrirCopia(page);
	const guardar = page.getByRole('link', { name: 'Guardar copia' });
	await guardar.click();
	await expect(page.getByText('Archivo guardado')).toBeVisible();
	expect(rutas).toEqual(['/api/copia']);
	await guardar.click();
	await expect(page.getByText('No se guardó el archivo')).toBeVisible();
	await expect(page.getByRole('alert')).toHaveCount(0);
	await guardar.click();
	await expect(page.getByRole('alert')).toHaveText('no se pudo guardar el archivo');
	expect(page.url()).toBe(APP);
});

test('recuperar una copia confirma antes de elegir el archivo, y arrepentirse no cambia nada', async ({
	page
}) => {
	let veces = 0;
	await abrirApp(page, { recuperar: () => ++veces > 1 });
	await page.goto(APP);
	await abrirCopia(page);
	await expect(page.locator('#copia-archivo')).toHaveCount(0);
	const recuperar = page.getByRole('button', { name: 'Recuperar', exact: true });
	await recuperar.click();
	expect(veces).toBe(0);
	await page.getByRole('button', { name: 'Sí, elegir el archivo' }).click();
	await expect(recuperar).toBeFocused();
	await expect(page.getByText('tus datos siguen igual')).toBeVisible();
	await expect(page.getByRole('alert')).toHaveCount(0);

	await recuperar.click();
	const recarga = page.waitForEvent('load');
	await page.getByRole('button', { name: 'Sí, elegir el archivo' }).click();
	await recarga;
	expect(veces).toBe(2);
});

test('la primera vez pregunta dónde usar radar y recuerda el teléfono', async ({ page }) => {
	await abrirApp(page);
	await servirInicial(page);
	await page.goto(INICIAL);
	await page.getByRole('button', { name: 'En este teléfono' }).click();
	await expect(page).toHaveURL(APP);

	await page.goto(INICIAL);
	await expect(page).toHaveURL(APP);

	await abrirCopia(page);
	await page.getByRole('link', { name: 'Cambiar' }).click();
	await page.getByRole('button', { name: 'Conectar con mi computador' }).click();
	await expect(page.getByLabel('Dirección de Sísifo en tu PC')).toBeFocused();
	await page.getByRole('button', { name: 'Usar Sísifo en este teléfono' }).click();
	await expect(page).toHaveURL(APP);
});

test('quien ya tenía un computador guardado sigue igual', async ({ page }) => {
	await servirInicial(page);
	await page.route('https://pc.prueba.ts.net/**', (ruta) => {
		const salud = new URL(ruta.request().url()).pathname === '/api/salud';
		return ruta.fulfill({
			headers: { 'access-control-allow-origin': '*' },
			contentType: salud ? 'application/json' : 'text/html',
			body: salud ? '{"app":"radar-empleo"}' : '<h1>Radar del PC</h1>'
		});
	});
	await page.goto(INICIAL);
	await page.evaluate(() => localStorage.setItem('radarServer', 'https://pc.prueba.ts.net'));
	await page.goto(INICIAL);
	await expect(page.getByRole('heading', { name: 'Radar del PC' })).toBeVisible();
});

test.describe('en Android', () => {
	test.use({ userAgent: 'Mozilla/5.0 (Linux; Android 16) Mobile' });

	test('si el motor no parte, la app dice por qué y deja usar un computador', async ({ page }) => {
		await servirInicial(page);
		await page.goto(`${INICIAL}?error=configuracion&dato=ajustes+dañados`);
		await expect(page.getByRole('alert')).toHaveText('ajustes dañados');
		await page.getByRole('button', { name: 'Conectar con mi computador' }).click();
		await expect(page.getByLabel('Dirección de Sísifo en tu PC')).toBeFocused();
	});
});
