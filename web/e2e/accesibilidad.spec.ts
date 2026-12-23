import { expect, test } from '@playwright/test';
import { esperarPanel } from './paneles';

test('las flechas recorren las pestañas y Tab pasa de largo', async ({ page }) => {
	await page.goto('/');
	const pestana = (nombre: RegExp) => page.getByRole('tab', { name: nombre });
	await pestana(/^Nuevas/).focus();
	await page.keyboard.press('ArrowRight');
	await expect(pestana(/^Seguimiento/)).toBeFocused();
	await page.keyboard.press('End');
	await expect(page.getByRole('tab').last()).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(page.locator('[role="tab"]:focus')).toHaveCount(0);
	await page.keyboard.press('Shift+Tab');
	await expect(page.locator('[role="tab"]:focus')).toHaveCount(1);
});

test('el aviso de Deshacer espera mientras se lo mira', async ({ page }) => {
	await page.clock.install();
	await page.goto('/');
	const fila = page.getByRole('article').filter({ hasText: 'Técnico de prueba uno' });
	await fila.getByRole('button', { name: 'Marcar postulada' }).click();
	const deshacer = page.getByRole('button', { name: 'Deshacer' });
	await page.clock.runFor(8_000);
	await deshacer.hover();
	await page.clock.runFor(30_000);
	await expect(deshacer).toBeVisible();
	await deshacer.focus();
	await page.mouse.move(0, 0);
	await page.clock.runFor(30_000);
	await expect(deshacer).toBeVisible();
	await deshacer.click();
	await expect(fila).toBeVisible();
});

test('cerrar el detalle con el ratón sobre Deshacer no deja el aviso fijo', async ({
	page,
	request
}) => {
	await page.clock.install();
	await page.goto('/');
	const fila = page.getByRole('article').filter({ hasText: 'Técnico de prueba uno' });
	const id = (await fila.getAttribute('aria-labelledby'))!.replace('fila-titulo-', '');
	await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	await esperarPanel(detalle);
	await detalle.getByRole('button', { name: 'Postulada', exact: true }).click();
	const deshacer = page.getByRole('button', { name: 'Deshacer' });
	await deshacer.hover();
	await page.clock.runFor(20_000);
	await expect(deshacer).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(detalle).toBeHidden();
	await expect(deshacer).toBeVisible();
	await page.clock.runFor(12_000);
	await expect(deshacer).toHaveCount(0);
	await request.post(`/api/listings/${id}/estado`, { data: { estado: 'nueva' } });
});

test('los campos se distinguen del fondo en los dos temas', async ({ page }) => {
	for (const colorScheme of ['light', 'dark'] as const) {
		await page.emulateMedia({ colorScheme });
		await page.goto('/');
		const contraste = await page
			.getByRole('searchbox')
			.first()
			.evaluate((campo) => {
				const luz = (color: string): number => {
					const lienzo = document.createElement('canvas').getContext('2d')!;
					lienzo.fillStyle = color;
					lienzo.fillRect(0, 0, 1, 1);
					const [r, g, b] = [...lienzo.getImageData(0, 0, 1, 1).data].map((v) => {
						const c = v / 255;
						return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
					});
					return 0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05;
				};
				const raiz = getComputedStyle(document.documentElement);
				const borde = luz(getComputedStyle(campo).borderTopColor);
				return ['--surface', '--bg', '--surface-subtle'].map((fondo) => {
					const f = luz(raiz.getPropertyValue(fondo));
					return Math.max(borde, f) / Math.min(borde, f);
				});
			});
		expect(Math.min(...contraste), colorScheme).toBeGreaterThanOrEqual(3);
	}
});
