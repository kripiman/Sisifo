import { expect, test, type Page } from '@playwright/test';
import { abrirAjustes, abrirPerfil, esperarPanel, reponerOfertas } from './paneles';

test.afterEach(({ request }) => reponerOfertas(request));

const TITULO = 'Técnico de prueba uno';
const afiche = (page: Page) => page.locator('.undo-strip.afiche');
const deshacer = (page: Page) => page.getByRole('button', { name: 'Deshacer' });
const marcarPostulada = (page: Page, titulo: string) =>
	page
		.getByRole('article')
		.filter({ hasText: titulo })
		.getByRole('button', { name: 'Marcar postulada' })
		.click();

test('cada avance se celebra con su lámina y vuelve al aviso de siempre', async ({ page }) => {
	await page.clock.install();
	await page.goto('/');
	await page.getByRole('button', { name: TITULO }).click();
	const detalle = page.getByRole('dialog', { name: TITULO });
	await esperarPanel(detalle);
	for (const [estado, lamina] of [
		['Postulada', 'mensajero'],
		['Entrevista', 'llamada'],
		['Oferta', 'paloma'],
		['Aceptada', 'credencial']
	]) {
		await detalle.getByRole('button', { name: estado, exact: true }).click();
		await expect(afiche(page).locator('.lamina')).toHaveAttribute('data-lamina', lamina);
		await expect(afiche(page)).toContainText(`Marcada como ${estado.toLowerCase()}`);
		await expect(deshacer(page)).toBeVisible();
		await page.clock.runFor(2_600);
		await expect(afiche(page)).toHaveCount(0);
		await expect(page.locator('.undo-strip .lamina')).toHaveCount(0);
		await page.clock.runFor(6_500);
		await expect(deshacer(page)).toBeVisible();
		await page.clock.runFor(2_000);
		await expect(deshacer(page)).toHaveCount(0);
	}
});

test('al avanzar y volver sin pausa, cada estado muestra su lámina', async ({ page }) => {
	await page.goto('/');
	await page.getByRole('button', { name: TITULO }).click();
	const detalle = page.getByRole('dialog', { name: TITULO });
	await esperarPanel(detalle);
	const lamina = afiche(page).locator('.lamina');
	for (const [estado, nombre] of [
		['Postulada', 'mensajero'],
		['Aceptada', 'credencial'],
		['Entrevista', 'llamada'],
		['Aceptada', 'credencial'],
		['Marcar cerrada', 'archivador'],
		['Oferta', 'paloma'],
		['Marcar rechazada', 'puerta'],
		['Vista', 'anteojos'],
		['Descartar', 'papelero'],
		['Nueva', 'voceador']
	]) {
		await detalle.getByRole('button', { name: estado, exact: true }).click();
		await expect(lamina).toHaveAttribute('data-lamina', nombre);
		// Montada de nuevo: sus imágenes son las suyas y se mueve.
		await expect(lamina).toHaveClass(/estreno/);
		await expect(lamina.locator('img').first()).toHaveAttribute('src', new RegExp(nombre));
	}
});

test('en Seguimiento, marcar desde la fila también muestra su lámina', async ({ page }) => {
	const [{ id }] = await (
		await page.request.get('/api/listings', { params: { text: TITULO } })
	).json();
	await page.request.post(`/api/listings/${id}/estado`, { data: { estado: 'postulada' } });
	await page.goto('/?tab=en-viaje');
	const fila = page.getByRole('article').filter({ hasText: TITULO });
	await fila.getByRole('button', { name: 'Marcar entrevista' }).click();
	await expect(afiche(page).locator('.lamina')).toHaveAttribute('data-lamina', 'llamada');
	await deshacer(page).click();
	await expect(fila.getByRole('button', { name: 'Marcar entrevista' })).toBeVisible();
});

test('al marcar dos seguidas solo la primera crece, y la lista sigue a mano', async ({ page }) => {
	await page.clock.install();
	await page.goto('/');
	await marcarPostulada(page, TITULO);
	await expect(afiche(page)).toBeVisible();
	await expect(page.locator('.undo-strip :focus')).toHaveCount(0);
	await marcarPostulada(page, 'Técnico de prueba dos');
	await expect(deshacer(page)).toBeVisible();
	await expect(afiche(page)).toHaveCount(0);
});

test('el afiche espera mientras se lo mira y Deshacer funciona ahí mismo', async ({ page }) => {
	await page.clock.install();
	await page.goto('/');
	await marcarPostulada(page, TITULO);
	await deshacer(page).hover();
	await page.clock.runFor(20_000);
	await expect(afiche(page)).toBeVisible();
	await deshacer(page).click();
	await expect(page.getByRole('button', { name: TITULO })).toBeVisible();
	await expect(afiche(page)).toHaveCount(0);
});

test('un ratón quieto donde aparece el afiche no lo deja fijo', async ({ page }) => {
	await page.clock.install();
	await page.goto('/');
	const { width, height } = page.viewportSize()!;
	await page.mouse.move(width / 2, height - 100);
	await page.getByRole('button', { name: TITULO }).focus();
	await page.keyboard.press('p');
	await expect(afiche(page)).toBeVisible();
	await expect.poll(() => afiche(page).evaluate((a) => a.matches(':hover'))).toBe(true);
	await page.clock.runFor(2_600);
	await expect(afiche(page)).toHaveCount(0);
	await page.clock.runFor(8_000);
	await expect(deshacer(page)).toHaveCount(0);
});

test('al abrir o cerrar un panel el aviso sigue, pero el afiche no se repite', async ({ page }) => {
	const vistos = () => page.evaluate(() => (window as unknown as { afiches: number }).afiches);
	await page.addInitScript(() => {
		const w = window as unknown as { afiches: number };
		w.afiches = 0;
		new MutationObserver((cambios) => {
			for (const nodo of cambios.flatMap((c) => [...c.addedNodes]))
				if (nodo instanceof Element)
					w.afiches += [nodo, ...nodo.querySelectorAll('*')].filter((e) =>
						e.matches('.undo-strip.afiche')
					).length;
		}).observe(document, { childList: true, subtree: true });
	});
	const detalle = (titulo: string) => page.getByRole('dialog', { name: titulo });

	await page.goto('/');
	await marcarPostulada(page, TITULO);
	await expect(afiche(page)).toBeVisible();
	await page.getByRole('button', { name: 'Técnico de prueba dos' }).click();
	await expect(
		detalle('Técnico de prueba dos').getByRole('button', { name: 'Deshacer' })
	).toBeVisible();
	expect(await vistos()).toBe(1);

	// De vuelta en la lista antes de sus 2,5 s, con el panel a medio abrir y ya abierto.
	for (const abierto of [false, true]) {
		await reponerOfertas(page.request);
		await page.goto('/');
		await marcarPostulada(page, TITULO);
		await expect(afiche(page)).toBeVisible();
		await page.getByRole('button', { name: 'Técnico de prueba dos' }).click();
		if (abierto) await esperarPanel(detalle('Técnico de prueba dos'));
		await page.keyboard.press('Escape');
		await expect(detalle('Técnico de prueba dos')).toBeHidden();
		await expect(deshacer(page)).toBeVisible();
		// Sin reintentos: el afiche se iría solo y la prueba pasaría igual.
		expect(await afiche(page).count()).toBe(0);
	}

	await reponerOfertas(page.request);
	await page.goto('/');
	await page.getByRole('button', { name: TITULO }).click();
	await esperarPanel(detalle(TITULO));
	await detalle(TITULO).getByRole('button', { name: 'Postulada', exact: true }).click();
	await expect(afiche(page)).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(detalle(TITULO)).toBeHidden();
	await expect(deshacer(page)).toBeVisible();
	expect(await vistos()).toBe(1);
});

test('con movimiento reducido el afiche y su pliegue no se mueven', async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await page.clock.install();
	await page.goto('/');
	await marcarPostulada(page, TITULO);
	await page.mouse.move(0, 0);
	await expect(afiche(page).locator('.lamina.lista')).toBeVisible();
	const moviendose = () =>
		page.locator('.undo-strip').evaluate((a) => a.getAnimations({ subtree: true }).length);
	expect(await moviendose()).toBe(0);
	await page.clock.runFor(2_600);
	await expect(afiche(page)).toHaveCount(0);
	expect(await moviendose()).toBe(0);
});

test('en el teléfono el afiche cabe entero sobre la barra', async ({ page }) => {
	for (const [width, height] of [
		[320, 640],
		[390, 844],
		[844, 390]
	]) {
		await page.setViewportSize({ width, height });
		await page.goto('/');
		await marcarPostulada(page, TITULO);
		await expect(afiche(page).locator('.lamina')).toBeInViewport({ ratio: 1 });
		await expect(afiche(page)).toBeInViewport({ ratio: 1 });
		const boton = await deshacer(page).boundingBox();
		expect(boton!.height).toBeGreaterThanOrEqual(44);
		await deshacer(page).click();
		await expect(page.getByRole('button', { name: TITULO })).toBeVisible();
	}
});

test('Tu perfil y la copia de datos llevan su lámina, y se mueve al llegar a ella', async ({
	page
}) => {
	await page.goto('/');
	await expect(page.getByRole('button', { name: TITULO })).toBeVisible();
	await expect(page.locator('.lamina')).toHaveCount(0);
	const perfil = await abrirPerfil(page);
	await expect(perfil.getByRole('heading', { name: 'Tus datos' })).toBeVisible();
	await expect(perfil.locator('[data-lamina="candado"]')).toHaveClass(/lista/);
	const maquina = perfil.locator('[data-lamina="maquina"]');
	await expect(maquina).not.toHaveClass(/lista/);
	await maquina.scrollIntoViewIfNeeded();
	await expect(maquina).toHaveClass(/lista/);

	// Al cerrar y volver, no se mueve otra vez.
	const candado = perfil.locator('[data-lamina="candado"]');
	await expect(candado).not.toHaveClass(/estreno/);
	await perfil.getByRole('button', { name: 'Volver', exact: true }).click();
	await expect(perfil).toBeHidden();
	await abrirPerfil(page);
	await expect(candado).toBeVisible();
	const enMarcha = await perfil
		.locator('.afiche')
		.first()
		.evaluate((a) => a.getAnimations({ subtree: true }).length);
	expect(enMarcha).toBe(0);

	// La ayuda de la carta quedó en el afiche y sigue unida a su campo.
	await perfil.locator('summary', { hasText: 'Carta base' }).click();
	await expect(
		perfil.getByRole('textbox', { name: 'Texto de la carta' })
	).toHaveAccessibleDescription(/^Escribe solo el texto/);

	await page.goto('/');
	const ajustes = await abrirAjustes(page, 'Copia de datos');
	await expect(ajustes.getByRole('region', { name: 'Guardar una copia' })).toBeVisible();
	await expect(ajustes.locator('[data-lamina="elefante"]')).toHaveClass(/lista/);
});
