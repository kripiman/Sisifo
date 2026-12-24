import { expect, test, type Locator, type Page } from '@playwright/test';
import { esperarPanel } from './paneles';

// Se ven aunque el sistema pida menos movimiento.
test.beforeEach(({ page }) => page.emulateMedia({ reducedMotion: 'reduce' }));

async function abrirOferta(page: Page): Promise<{ detalle: Locator; borde: Locator }> {
	await page.goto('/');
	await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	await esperarPanel(detalle);
	return { detalle, borde: page.locator('li[aria-current="true"] > svg') };
}

const animaciones = (borde: Locator) =>
	borde.evaluate((el) => el.getAnimations({ subtree: true }).map((a) => a.playState));

test('la perilla del tema se desliza de un lado al otro', async ({ page }) => {
	await page.goto('/');
	const interruptor = page.getByRole('switch', { name: 'Tema oscuro' });
	const posiciones = await interruptor.evaluate(async (boton: HTMLElement) => {
		const perilla = boton.querySelector('.perilla')!;
		const vistas = [perilla.getBoundingClientRect().x];
		boton.click();
		const limite = performance.now() + 1500;
		while (performance.now() < limite) {
			await new Promise(requestAnimationFrame);
			vistas.push(perilla.getBoundingClientRect().x);
		}
		return vistas;
	});
	const [desde, hasta] = [posiciones[0], posiciones.at(-1)!];
	expect(Math.abs(hasta - desde)).toBeGreaterThan(10);
	const intermedias = posiciones.filter(
		(x) => Math.min(Math.abs(x - desde), Math.abs(x - hasta)) > 2
	);
	expect(new Set(intermedias).size).toBeGreaterThan(2);
});

test('en el PC la línea gira mientras la oferta está abierta y para al cerrar', async ({
	page
}) => {
	const { detalle, borde } = await abrirOferta(page);
	const avance = () =>
		borde.locator('.luz').evaluate((el) => parseFloat(getComputedStyle(el).strokeDashoffset));
	expect(await animaciones(borde)).toEqual(['running']);
	const antes = await avance();
	await expect.poll(avance).not.toBe(antes);

	await detalle.getByRole('button', { name: 'Volver' }).click();
	await expect(detalle).toBeHidden();
	await expect(borde).toBeVisible();
	expect(await animaciones(borde)).toEqual([]);
	await page.setViewportSize({ width: 390, height: 844 });
	await expect(borde).toHaveClass(/fijo/);
});

test('en el teléfono la línea da una vuelta al volver y queda', async ({ page }) => {
	await page.setViewportSize({ width: 390, height: 844 });
	const { detalle, borde } = await abrirOferta(page);
	await expect(borde).toHaveCount(0);

	await detalle.getByRole('button', { name: 'Volver' }).click();
	await expect(borde).toHaveCount(1);
	expect(await animaciones(borde)).toEqual(['running']);
	await expect.poll(() => animaciones(borde)).toEqual([]);
	await expect(borde).toBeVisible();

	// La vuelta señala de dónde se viene: sin cerrar una oferta no se repite.
	await page.getByRole('tab', { name: /^Todas/ }).click();
	await page.getByRole('tab', { name: /^Nuevas/ }).click();
	await expect(borde).toHaveCount(1);
	await expect(borde).toHaveClass(/fijo/);
	await page.setViewportSize({ width: 1280, height: 844 });
	await page.setViewportSize({ width: 390, height: 844 });
	await expect(borde).toHaveClass(/fijo/);
});

test('en el teléfono, cerrar una oferta de fuera de la lista no anima otra fila', async ({
	page
}) => {
	const [ajena] = await (await page.request.get('/api/listings?filtered=true')).json();
	const previa = { ...ajena, status: 'postulada', applied_at: ajena.first_seen };
	await page.route(/\/api\/listings\/\d+$/, async (ruta) => {
		const respuesta = await ruta.fetch();
		const json = { ...(await respuesta.json()), postulaciones_empresa: [previa] };
		await ruta.fulfill({ response: respuesta, json });
	});
	await page.setViewportSize({ width: 390, height: 844 });
	const { borde } = await abrirOferta(page);
	const detalle = page.locator('dialog[open]');
	await detalle.getByRole('button', { name: ajena.title }).click();
	await expect(detalle.locator('#drawer-title')).toHaveText(ajena.title);
	await detalle.getByRole('button', { name: 'Volver' }).click();
	await expect(borde).toHaveClass(/fijo/);
});

for (const colorScheme of ['light', 'dark'] as const) {
	test(`la oferta marcada se lee y su borde destaca en tema ${colorScheme}`, async ({ page }) => {
		await page.emulateMedia({ colorScheme });
		const { detalle, borde } = await abrirOferta(page);
		await detalle.getByRole('button', { name: 'Volver' }).click();
		await expect(detalle).toBeHidden();
		const { linea, texto } = await borde.evaluate((svg) => {
			const lienzo = document.createElement('canvas').getContext('2d')!;
			const luminancia = (color: string) => {
				lienzo.fillStyle = color;
				lienzo.fillRect(0, 0, 1, 1);
				const [r, g, b] = [...lienzo.getImageData(0, 0, 1, 1).data]
					.map((c) => c / 255)
					.map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
				return 0.2126 * r + 0.7152 * g + 0.0722 * b;
			};
			const contraste = (a: string, b: string) => {
				const [oscuro, claro] = [luminancia(a), luminancia(b)].sort((x, y) => x - y);
				return (claro + 0.05) / (oscuro + 0.05);
			};
			const fila = svg.parentElement!.querySelector('.fila')!;
			const fondo = getComputedStyle(fila).backgroundColor;
			const textos = [...fila.querySelectorAll('.row-inner *')].filter(
				(el) =>
					!el.closest('button.btn') &&
					[...el.childNodes].some((n) => n.nodeType === Node.TEXT_NODE && n.nodeValue!.trim())
			);
			return {
				linea: contraste(getComputedStyle(svg.querySelector('.contorno')!).stroke, fondo),
				texto: Math.min(...textos.map((el) => contraste(getComputedStyle(el).color, fondo)))
			};
		});
		expect(linea).toBeGreaterThan(7);
		expect(texto).toBeGreaterThanOrEqual(4.5);
	});
}
