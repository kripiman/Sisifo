import { expect, test, type Page } from '@playwright/test';
import { agentes, esperarPanel } from './paneles';

test('el logotipo conserva el nombre y el grabado sale solo sin ofertas', async ({ page }) => {
	const grabado = page.locator('.sisifo, .lamina');
	await page.goto('/');
	await expect(page.getByRole('heading', { level: 1, name: 'Sísifo' })).toBeVisible();
	await expect(page.getByRole('button', { name: 'Técnico de prueba uno' })).toBeVisible();
	await expect(grabado).toHaveCount(0);

	// Con filtros puestos la persona está trabajando.
	await page.goto('/?text=nadie-publica-esto');
	await expect(page.getByRole('button', { name: 'Limpiar filtros' })).toBeVisible();
	await expect(grabado).toHaveCount(0);

	await page.goto('/?tab=cerradas');
	await expect(grabado).toBeVisible();
	await expect(grabado).toHaveAttribute('aria-hidden', 'true');
});

test('si la carga falla, el cable cortado acompaña al aviso con Reintentar', async ({ page }) => {
	await page.route('**/api/**', (ruta) => ruta.abort());
	await page.goto('/');
	await expect(page.getByRole('button', { name: 'Reintentar' })).toBeVisible();
	await expect(page.locator('.lamina')).toHaveAttribute('data-lamina', 'tijeras');
	await expect(page.locator('.lamina')).toBeVisible();
	await expect(page.locator('.sisifo')).toHaveCount(0);

	// Con el teléfono acostado cabe entero en la pantalla.
	await page.setViewportSize({ width: 844, height: 390 });
	const caja = await page.locator('.lamina').boundingBox();
	expect(caja!.height).toBeLessThan(390);
});

const sinOfertas = (page: Page) =>
	page.route('**/api/listings?*', (ruta) => ruta.fulfill({ json: [] }));

test('cada lista vacía tiene su lámina, sola y con todas sus imágenes', async ({ page }) => {
	await sinOfertas(page);
	for (const [direccion, nombre] of [
		['/', 'lectora'],
		['/?tab=en-viaje', 'reloj'],
		['/?tab=todas', 'lupa'],
		['/?tab=cerradas', 'archivador'],
		['/?tab=filtradas', 'embudo']
	]) {
		await page.goto(direccion);
		const lamina = page.locator('.lamina.lista');
		await expect(lamina).toHaveAttribute('data-lamina', nombre);
		await expect(page.locator('.sisifo')).toHaveCount(0);
		const cargadas = await lamina
			.locator('img')
			.evaluateAll((imgs) => imgs.map((i) => (i as HTMLImageElement).naturalWidth > 0));
		expect(cargadas.length).toBeGreaterThan(1);
		expect(cargadas).not.toContain(false);
	}
});

const animadas = (page: Page) =>
	page
		.locator('.afiche:has(.lamina)')
		.evaluate(
			(a) => a.getAnimations({ subtree: true }).filter((x) => x instanceof CSSAnimation).length
		);

test('la lámina se anima una vez, termina quieta y no se repite en la sesión', async ({ page }) => {
	await sinOfertas(page);
	await page.goto('/?tab=todas');
	const lamina = page.locator('.lamina');
	await expect(lamina).toHaveClass(/estreno/);
	await expect(lamina.locator('.tira')).toHaveCount(1);
	await expect.poll(() => animadas(page)).toBe(0);

	await page.getByRole('tab', { name: /^Cerradas/ }).click();
	const archivador = page.locator('[data-lamina="archivador"]');
	await expect(archivador).toHaveClass(/estreno/);
	// La que sale se desliza un momento junto a la que entra, sin volver a animarse.
	await expect(page.locator('.estreno')).toHaveCount(1);
	await expect(lamina).toHaveCount(1);
	await page.getByRole('tab', { name: /^Todas/ }).click();
	await expect(archivador).toHaveCount(0);
	await expect(lamina).toHaveAttribute('data-lamina', 'lupa');
	await expect(lamina).not.toHaveClass(/estreno/);
	await expect(lamina.locator('.tira')).toHaveCount(0);
	expect(await animadas(page)).toBe(0);
});

/** Estado de las animaciones de cada grabado en pantalla. */
const movimiento = (page: Page) =>
	page
		.locator('.sisifo')
		.evaluateAll((grabados) =>
			grabados.map((g) => [...new Set(g.getAnimations({ subtree: true }).map((a) => a.playState))])
		);

test('al buscar sale el sabueso, solo, y después Sísifo camina en la barra', async ({ page }) => {
	let terminar = () => {};
	const fin = new Promise<void>((listo) => (terminar = listo));
	await page.route('**/api/run', async (ruta) => {
		await fin;
		await ruta.fulfill({ json: { nuevas: 0, por_fuente: [] } });
	});
	await page.goto('/');
	const oferta = page.getByRole('button', { name: 'Técnico de prueba uno' });
	const antes = await oferta.boundingBox();
	await page.getByRole('button', { name: 'Buscar ahora' }).click();
	const lamina = page.locator('.lamina');
	await expect(lamina).toHaveAttribute('data-lamina', 'sabueso');
	await expect(lamina).toHaveClass(/estreno/);
	await expect(page.getByRole('status').filter({ hasText: 'Buscando ofertas' })).toBeVisible();
	await expect(page.locator('.sisifo')).toHaveCount(0);
	expect(await oferta.boundingBox()).toEqual(antes);
	await expect(lamina).toHaveCount(0);
	await expect(page.locator('.vineta .sisifo')).toBeVisible();
	expect(await movimiento(page)).toEqual([['running']]);
	expect(await oferta.boundingBox()).toEqual(antes);
	terminar();
	await expect(page.locator('.sisifo')).toHaveCount(0);
});

test('el sabueso no tapa los clics y se va si llega un error o se abre una oferta', async ({
	page
}) => {
	let falla = true;
	await page.route('**/api/run', async (ruta) => {
		if (falla) await ruta.fulfill({ status: 500, json: { error: 'sin red' } });
	});
	await page.goto('/');
	const sabueso = page.locator('[data-lamina="sabueso"]');
	const buscar = page.getByRole('button', { name: 'Buscar ahora' });
	await buscar.click();
	await expect(page.getByRole('alert').filter({ hasText: 'sin red' })).toBeVisible();
	await expect(sabueso).toHaveCount(0);

	falla = false;
	await buscar.click();
	await expect(sabueso).toBeVisible();
	const detras = await sabueso.evaluate((s) => {
		const { x, y, width, height } = s.getBoundingClientRect();
		return s.contains(document.elementFromPoint(x + width / 2, y + height / 2));
	});
	expect(detras).toBe(false);
	await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	await esperarPanel(detalle);
	expect(await sabueso.count()).toBe(0);
});

test('en el teléfono el sabueso cabe entero sobre la barra', async ({ page }) => {
	await page.route('**/api/run', () => {});
	for (const [width, height] of [
		[320, 640],
		[390, 844],
		[844, 390]
	]) {
		await page.setViewportSize({ width, height });
		await page.goto('/');
		await expect(page.getByRole('button', { name: 'Técnico de prueba uno' })).toBeVisible();
		await page.getByRole('button', { name: /^Buscar/ }).click();
		const hoja = page.locator('.busqueda');
		await expect(hoja.locator('.lamina')).toBeVisible();
		await expect(hoja).toBeInViewport({ ratio: 1 });
	}
});

test('en la lista vacía camina solo durante la búsqueda, y uno a la vez', async ({ page }) => {
	await page.route('**/api/run', () => {});
	await page.goto('/?tab=cerradas');
	await expect(page.locator('.lamina')).toBeVisible();
	expect(await movimiento(page)).toEqual([]);
	await page.getByRole('button', { name: 'Buscar ahora' }).click();
	await expect.poll(() => movimiento(page)).toEqual([['running']]);
	await expect(page.locator('.lamina')).toHaveCount(0);
});

test('una carga lenta muestra a Sísifo; una corta, no', async ({ page }) => {
	await page.route('**/api/listings*', () => {});
	await page.goto('/');
	const hoja = page.locator('.lenta');
	await expect(hoja).toBeAttached();
	const aparicion = await hoja.evaluate((e) => {
		const [a] = e.getAnimations();
		a.pause();
		a.currentTime = 399;
		const antes = getComputedStyle(e).visibility;
		a.finish();
		return [antes, getComputedStyle(e).visibility];
	});
	expect(aparicion).toEqual(['hidden', 'visible']);
});

test('con movimiento reducido queda en la pose del grabado', async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await page.route('**/api/run', () => {});
	await page.goto('/');
	await page.getByRole('button', { name: 'Buscar ahora' }).click();
	await expect(page.locator('.vineta .sisifo')).toBeVisible();
	expect(await movimiento(page)).toEqual([[]]);
});

test('tras una carga fallida, buscar mueve el grabado y no suma otro', async ({ page }) => {
	await page.route('**/api/listings*', (ruta) => ruta.abort());
	await page.route('**/api/run', () => {});
	for (const direccion of ['/', '/?text=soporte']) {
		await page.goto(direccion);
		await expect(page.getByRole('button', { name: 'Reintentar' })).toBeVisible();
		await page.getByRole('button', { name: 'Buscar ahora' }).click();
		await expect.poll(() => movimiento(page)).toEqual([['running']]);
	}
});

test('con movimiento reducido la lámina muestra su último cuadro', async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await sinOfertas(page);
	await page.goto('/?tab=todas');
	await expect(page.locator('.lamina.lista')).toBeVisible();
	expect(await animadas(page)).toBe(0);
	// Las piezas fijas ya son el último cuadro: las tiras sobran.
	await expect(page.locator('.lamina .tira')).toHaveCount(0);
	await expect(page.locator('.lamina .pieza')).not.toHaveCount(0);
});

test('en la bienvenida Sísifo da unos pasos y se detiene', async ({ page }) => {
	await page.route('**/api/ajustes', async (ruta) => {
		const respuesta = await ruta.fetch();
		const ajustes = await respuesta.json();
		for (const [clave, campo] of Object.entries<{ valor: string | null }>(ajustes.campos))
			if (/PROFILE|QUERIES/.test(clave)) campo.valor = null;
		await ruta.fulfill({ response: respuesta, json: ajustes });
	});
	await page.goto('/');
	const grabado = page.locator('.portada .sisifo');
	await expect(grabado).toHaveClass(/llega/);
	expect(await movimiento(page)).toEqual([['running']]);
	await expect.poll(() => movimiento(page)).not.toEqual([['running']]);
});

test('en el teléfono, Pendientes vacío tiene su campana y solo suena la primera vez', async ({
	page
}) => {
	await page.setViewportSize({ width: 390, height: 844 });
	await page.route('**/api/pendientes', (ruta) =>
		ruta.fulfill({ json: { sin_respuesta: [], entrevistas: [], por_cerrar: [], sin_ver: [] } })
	);
	await page.goto('/');
	const campana = page.locator('[data-lamina="campana"]');
	const cajon = page.getByRole('dialog', { name: 'Pendientes' });
	await expect(page.getByRole('button', { name: 'Técnico de prueba uno' })).toBeVisible();
	await expect(campana).toHaveCount(0);
	for (const primera of [true, false]) {
		await page.getByRole('button', { name: /^Pendientes/ }).click();
		await expect(cajon.getByText('Sin pendientes.')).toBeVisible();
		await expect(campana).toBeVisible();
		expect(/estreno/.test((await campana.getAttribute('class')) ?? '')).toBe(primera);
		await cajon.getByRole('button', { name: 'Cerrar' }).click();
		await expect(campana).toHaveCount(0);
	}
});

test('cada IA tiene su lámina, que se mueve al abrir el panel y al elegirla', async ({ page }) => {
	const api = [{ id: 'groq', nombre: 'Groq', modelo: 'm', host: 'api.groq.com', local: false }];
	const trabajo = {
		tipo: 'buscar',
		agente: 'agy',
		inicio: new Date().toISOString(),
		fin: null,
		estado: 'corriendo',
		log: '',
		resumen: null,
		nuevas: null
	};
	let enCurso = false;
	await page.route('**/api/agentes', (r) =>
		r.fulfill({
			json: {
				...agentes,
				claude: true,
				agy: true,
				codex: true,
				kimi: true,
				api,
				trabajo: enCurso ? trabajo : null
			}
		})
	);
	await page.route('**/api/agentes/trabajo', (r) => r.fulfill({ json: trabajo }));
	await page.route('**/api/run', () => {});
	await page.goto('/');
	const lamina = page.locator('.lamina');
	const abrir = page.getByRole('button', { name: /^IA\b/ });
	const panel = page.getByRole('region', { name: 'Búsqueda con IA' });
	await expect(abrir).toBeVisible();
	await expect(lamina).toHaveCount(0);
	await abrir.click();
	await expect(lamina).toHaveAttribute('data-lamina', 'pintor');
	// Dentro del panel: no cambia mientras se desliza al abrirse.
	const altura = () =>
		panel.getByRole('button', { name: 'Buscar con IA' }).evaluate((b: HTMLElement) => b.offsetTop);
	const antes = await altura();
	for (const [nombre, dibujo, texto] of [
		['agy', 'aerostato', 'Busca en LinkedIn e Indeed.'],
		['Codex', 'codice', 'Busca en LinkedIn.'],
		['Kimi Code', 'proyectil', 'Busca en LinkedIn.'],
		['IA por API', 'llave', 'Busca solo en LinkedIn, con Groq.'],
		['Claude', 'pintor', 'BNE.']
	]) {
		await panel.getByText(nombre, { exact: true }).last().click();
		await expect(lamina).toHaveAttribute('data-lamina', dibujo);
		await expect(lamina).toHaveClass(/estreno/);
		await expect(panel.getByRole('heading', { name: nombre })).toBeVisible();
		await expect(panel.getByText(texto)).toBeVisible();
		expect(await altura()).toBe(antes);
	}
	await expect(lamina).not.toHaveClass(/estreno/);
	await panel.getByRole('button', { name: 'Cerrar' }).click();
	await expect(panel).toBeHidden();
	await abrir.click();
	await expect(lamina).toHaveClass(/estreno/);
	await panel.getByRole('button', { name: 'Cerrar' }).click();

	// Con Sísifo en la barra, el panel abierto lo esconde: un grabado a la vez.
	await page.getByRole('button', { name: 'Buscar ahora' }).click();
	const vineta = page.locator('.vineta .sisifo');
	await expect(vineta).toBeVisible();
	await abrir.click();
	await expect(vineta).toBeHidden();

	// Al recargar con una búsqueda en curso, queda elegida la IA que está buscando.
	enCurso = true;
	await page.reload();
	await abrir.click();
	await expect(lamina).toHaveAttribute('data-lamina', 'aerostato');
	await expect(panel.getByRole('radio', { name: 'agy' })).toBeChecked();
});

/** Otra ventana buscó con una IA que aquí no estaba al cargar; `estado` es el suyo al pedir otra. */
async function conBusquedaAjena(page: Page, estado: string) {
	const api = [{ id: 'groq', nombre: 'Groq', modelo: 'm', host: 'api.groq.com', local: false }];
	const trabajo = {
		tipo: 'buscar',
		agente: 'api',
		inicio: new Date().toISOString(),
		fin: null,
		estado,
		log: '',
		resumen: null,
		nuevas: null
	};
	let pedida = false;
	await page.route('**/api/agentes', (r) =>
		r.fulfill({ json: { ...agentes, claude: true, ...(pedida && { api, trabajo }) } })
	);
	await page.route('**/api/agentes/buscar', (r) => {
		pedida = true;
		return r.fulfill({ status: 409, json: { error: 'ya hay un trabajo corriendo' } });
	});
	await page.route('**/api/agentes/trabajo', (r) => r.fulfill({ json: trabajo }));
	await page.route('**/api/agentes/cancelar', (r) => {
		trabajo.estado = 'cancelado';
		return r.fulfill({ json: { ok: true } });
	});
	await page.goto('/');
	await page.getByRole('button', { name: /^IA\b/ }).click();
	const panel = page.getByRole('region', { name: 'Búsqueda con IA' });
	const buscar = panel.getByRole('button', { name: 'Buscar con IA' });
	await buscar.click();
	return { panel, buscar, aviso: panel.getByText('ya hay un trabajo corriendo') };
}

test('una búsqueda que ya corre en otra ventana se muestra con Cancelar', async ({ page }) => {
	const { panel, buscar, aviso } = await conBusquedaAjena(page, 'corriendo');
	await expect(panel.getByText('Buscando ofertas con IA por API')).toBeVisible();
	await expect(aviso).toHaveCount(0);
	await expect(panel.getByRole('radio', { name: 'IA por API' })).toBeChecked();
	await expect(panel.locator('.lamina')).toHaveAttribute('data-lamina', 'llave');
	await expect(buscar).toBeDisabled();
	await panel.getByRole('button', { name: 'Cancelar' }).click();
	await expect(panel.getByText('Búsqueda cancelada.')).toBeVisible();
	await expect(buscar).toBeEnabled();
});

test('si la otra búsqueda terminó justo ahí, queda solo el aviso', async ({ page }) => {
	const { panel, buscar, aviso } = await conBusquedaAjena(page, 'ok');
	await expect(aviso).toBeVisible();
	await expect(panel.locator('.result-line')).toHaveCount(0);
	await expect(buscar).toBeEnabled();
});

test('en una ventana baja, el panel de IA se desplaza hasta el botón de buscar', async ({
	page
}) => {
	await page.route('**/api/agentes', (r) =>
		r.fulfill({ json: { ...agentes, claude: true, agy: true, codex: true, kimi: true } })
	);
	for (const [width, height] of [
		[1280, 420],
		[320, 480]
	]) {
		await page.setViewportSize({ width, height });
		await page.goto('/');
		await page.getByRole('button', { name: 'IA', exact: true }).click();
		const panel = page.getByRole('region', { name: 'Búsqueda con IA' });
		await expect(panel).toBeInViewport({ ratio: 1 });
		expect(await panel.evaluate((p) => p.scrollWidth <= p.clientWidth)).toBe(true);
		const buscar = panel.getByRole('button', { name: 'Buscar con IA' });
		await buscar.scrollIntoViewIfNeeded();
		await expect(buscar).toBeInViewport({ ratio: 1 });
	}
});
