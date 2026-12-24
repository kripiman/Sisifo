import { expect, test, type Locator } from '@playwright/test';
import { abrirPerfil, esperarPanel, reponerOfertas } from './paneles';

test.use({ viewport: { width: 390, height: 844 }, hasTouch: true });
test.afterEach(({ request }) => reponerOfertas(request));

test('la barra inferior lleva a cada parte y no tapa el final de la lista', async ({ page }) => {
	await page.goto('/');
	const barra = page.getByRole('navigation', { name: 'Principal' });
	await expect(barra.getByRole('button')).toHaveCount(5);
	await expect(barra.getByRole('button', { name: /^Ofertas nuevas/ })).toHaveAttribute(
		'aria-current',
		'page'
	);
	for (const boton of await barra.getByRole('button').all()) {
		const caja = await boton.boundingBox();
		expect(Math.min(caja!.width, caja!.height)).toBeGreaterThanOrEqual(44);
	}

	await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
	const ultima = await page.getByRole('article').last().boundingBox();
	const cajaBarra = await barra.boundingBox();
	expect(ultima!.y + ultima!.height).toBeLessThanOrEqual(cajaBarra!.y);
	const sobra = () =>
		page.evaluate(
			() => document.documentElement.scrollWidth - document.documentElement.clientWidth
		);
	expect(await sobra()).toBe(0);
	await page.setViewportSize({ width: 320, height: 640 });
	expect(await sobra()).toBe(0);
	await page.setViewportSize({ width: 390, height: 844 });

	await barra.getByRole('button', { name: /^Pendientes/ }).click();
	await expect(page.getByRole('dialog', { name: 'Pendientes' })).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(page.getByRole('dialog', { name: 'Pendientes' })).toBeHidden();
	await barra.getByRole('button', { name: /^Tu perfil/ }).click();
	await expect(page.getByRole('dialog', { name: 'Tu perfil' })).toBeVisible();
});

test('la barra se esconde mientras el teclado ocupa la pantalla', async ({ page }) => {
	await page.goto('/');
	const barra = page.getByRole('navigation', { name: 'Principal' });
	await barra.getByRole('button', { name: 'Filtrar ofertas' }).click();
	await expect(page.locator('input:focus')).toHaveCount(1);
	await expect(barra).toBeVisible();
	// En el APK la vista encoge cuando sale el teclado.
	await page.setViewportSize({ width: 390, height: 500 });
	await expect(barra).toBeHidden();
	await page.setViewportSize({ width: 390, height: 844 });
	await expect(barra).toBeVisible();
});

test('en escritorio no hay barra inferior', async ({ page }) => {
	await page.setViewportSize({ width: 1280, height: 800 });
	await page.goto('/');
	await expect(page.getByRole('navigation', { name: 'Principal' })).toHaveCount(0);
	await expect(page.getByRole('button', { name: 'Buscar ahora' })).toBeVisible();
});

/** Alto visible del campo, descontando lo que tapan la cabecera y el pie fijos. */
async function altoVisible(campo: Locator): Promise<number> {
	return campo.evaluate((el) => {
		const caja = el.getBoundingClientRect();
		let visibles = 0;
		for (let y = Math.ceil(caja.top) + 2; y < caja.bottom - 2; y += 1) {
			if (document.elementFromPoint(caja.left + caja.width / 2, y) === el) visibles += 1;
		}
		return visibles / (caja.height - 4);
	});
}

test('con el teclado abierto, el campo que se escribe queda a la vista', async ({ page }) => {
	await page.goto('/');
	const perfil = await abrirPerfil(page);
	const guardar = perfil.getByRole('button', { name: 'Guardar', exact: true });
	await perfil.locator('summary', { hasText: 'Carta base' }).click();
	for (const campo of [
		perfil.getByLabel('Comuna'),
		perfil.getByRole('textbox', { name: 'Texto de la carta' })
	]) {
		await campo.focus();
		await expect(guardar).toBeInViewport();
		// En el APK la vista encoge cuando sale el teclado.
		await page.setViewportSize({ width: 390, height: 500 });
		await expect.poll(() => altoVisible(campo)).toBeGreaterThan(0.95);
		await page.setViewportSize({ width: 390, height: 844 });
	}
	await expect(guardar).toBeInViewport();
	const sobra = await perfil.evaluate((el) => el.scrollHeight - el.clientHeight);
	expect(sobra, 'la ventana entera no se desplaza').toBe(0);
});

test('los requisitos se leen completos y toda la fila abre la oferta', async ({ page }) => {
	await page.route('**/api/listings?*', async (ruta) => {
		const respuesta = await ruta.fetch();
		const ofertas = await respuesta.json();
		Object.assign(ofertas[0], {
			company: 'Servicios Tecnológicos y Mantención Integral del Norte Grande Limitada',
			city: 'San Pedro de Atacama',
			shift: '14x14',
			requirements: {
				driver_license: 'excluyente',
				years_experience: 3,
				english: true,
				degree_required: false,
				high_altitude: true
			}
		});
		await ruta.fulfill({ response: respuesta, json: ofertas });
	});
	await page.setViewportSize({ width: 320, height: 640 });
	await page.goto('/');
	const fila = page.getByRole('article').first();
	for (const texto of ['Turno 14x14', 'Licencia excluyente', '3+ años', 'Altura geográfica']) {
		const dato = fila.getByText(texto);
		await expect(dato).toBeInViewport({ ratio: 1 });
		const recortado = await dato.evaluate((el) => {
			const p = el.closest('p')!;
			return p.scrollHeight > p.clientHeight || p.scrollWidth > p.clientWidth;
		});
		expect(recortado).toBe(false);
	}

	// El sueldo no es un control: se toca su punto en la pantalla.
	const sueldo = (await fila.locator('.sueldo').boundingBox())!;
	await page.touchscreen.tap(sueldo.x + sueldo.width / 2, sueldo.y + sueldo.height / 2);
	await expect(page.getByRole('dialog')).toBeVisible();
});

test('el menú de la fila cabe entero y tocar fuera solo lo cierra', async ({ page }) => {
	await page.setViewportSize({ width: 320, height: 640 });
	await page.goto('/');
	const disparador = page.getByRole('button', { name: 'Más acciones' }).last();
	await disparador.click();
	const menu = page.getByRole('menu');
	await expect(menu).toBeVisible();
	for (const item of await menu.getByRole('menuitem').all()) {
		await expect(item).toBeInViewport({ ratio: 1 });
		const alcanzable = await item.evaluate((el) => {
			const c = el.getBoundingClientRect();
			return el.contains(document.elementFromPoint(c.left + c.width / 2, c.top + c.height / 2));
		});
		expect(alcanzable).toBe(true);
	}
	await page.touchscreen.tap(160, 40);
	await expect(menu).toHaveCount(0);
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect(disparador).toBeFocused();
});

test('desde el detalle se marca postulada, se deshace y el foco no se pierde', async ({ page }) => {
	await page.goto('/');
	const titulo = 'Técnico de prueba uno';
	const fila = page.getByRole('button', { name: titulo });
	const detalle = page.getByRole('dialog', { name: titulo });
	const actual = detalle.locator('[aria-current="step"]');
	await fila.click();
	await esperarPanel(detalle);
	await expect(actual).toHaveText('Nueva');

	await detalle.getByRole('button', { name: 'Marcar postulada' }).click();
	await expect(actual).toHaveText('Postulada');
	await expect(detalle.getByRole('heading', { name: 'Estado' })).toBeFocused();
	await detalle.getByRole('button', { name: 'Deshacer' }).click();
	await expect(actual).toHaveText('Nueva');
	await expect(detalle.getByRole('button', { name: 'Marcar postulada' })).toBeEnabled();

	await detalle.getByRole('button', { name: 'Marcar postulada' }).click();
	await expect(actual).toHaveText('Postulada');
	await detalle.getByRole('button', { name: 'Volver', exact: true }).click();
	await expect(detalle).toBeHidden();
	await expect(fila).toHaveCount(0);
	// La oferta vecina o, si no queda ninguna, la pestaña.
	await expect(page.locator('article button:focus, [role=tab]:focus')).toHaveCount(1);
	await page.getByRole('button', { name: 'Deshacer' }).click();
	await expect(fila).toBeFocused();
});

test('en la app, «Ver aviso» se abre con el navegador del teléfono', async ({ page }) => {
	const pedidos: unknown[] = [];
	await page.exposeFunction('anotar', (comando: string, args: unknown) => {
		pedidos.push([comando, args]);
	});
	await page.addInitScript(() => {
		const w = window as unknown as Record<string, unknown>;
		w.isTauri = true;
		w.__TAURI_INTERNALS__ = { invoke: w.anotar };
	});
	await page.goto('/');
	await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	await esperarPanel(detalle);
	const enlace = detalle.getByRole('link', { name: 'Ver aviso' });
	const url = await enlace.getAttribute('href');
	await enlace.click();
	await expect.poll(() => pedidos).toEqual([['plugin:opener|open_url', { url }]]);
});

test('tocar el aviso de Deshacer no lo deja fijo', async ({ page }) => {
	await page.clock.install();
	await page.goto('/');
	const fila = page.getByRole('article').filter({ hasText: 'Técnico de prueba uno' });
	await fila.getByRole('button', { name: 'Marcar postulada' }).tap();
	await page.clock.runFor(1_000);
	await page.getByText('Marcada como postulada').tap();
	await page.clock.runFor(12_000);
	await expect(page.getByRole('button', { name: 'Deshacer' })).toHaveCount(0);
});

test('la franja del sistema sigue el tema que se ve', async ({ page }) => {
	const temas: boolean[] = [];
	await page.exposeFunction('anotarTema', (oscuro: boolean) => temas.push(oscuro));
	await page.addInitScript(() => {
		const w = window as unknown as { anotarTema(oscuro: boolean): void };
		window.RadarBarra = { fijarTema: (oscuro) => w.anotarTema(oscuro) };
	});
	await page.emulateMedia({ colorScheme: 'light' });
	await page.goto('/');
	await expect.poll(() => temas.at(-1)).toBe(false);
	await page.emulateMedia({ colorScheme: 'dark' });
	await expect.poll(() => temas.at(-1)).toBe(true);

	const interruptor = page.getByRole('switch', { name: 'Tema oscuro' });
	await expect(interruptor).toBeChecked();
	await interruptor.click();
	await expect(interruptor).not.toBeChecked();
	await expect.poll(() => temas.at(-1)).toBe(false);
	await page.reload();
	await expect(page.getByRole('article').first()).toBeVisible();
	expect(temas.at(-1)).toBe(false);
});

test('la primera pestaña se lee entera hasta que se desplaza la franja', async ({ page }) => {
	await page.goto('/');
	const franja = page.getByRole('tablist', { name: 'Secciones de ofertas' });
	await expect(page.locator('.tab-count').first()).toBeVisible();
	const degradado = () =>
		franja.evaluate((el) => parseFloat(getComputedStyle(el).getPropertyValue('--fade-start')));
	expect(await franja.evaluate((el) => el.scrollWidth - el.clientWidth)).toBeGreaterThan(40);
	await expect.poll(degradado).toBe(0);
	await franja.evaluate((el) => (el.scrollLeft = 40));
	await expect.poll(degradado).toBeGreaterThan(0);
	await franja.evaluate((el) => (el.scrollLeft = 0));
	await expect.poll(degradado).toBe(0);
});
