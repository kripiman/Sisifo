import { expect, test, type Page } from '@playwright/test';
import { esperarPanel } from './paneles';

interface Fila {
	id: number;
	title: string;
	group_key: string;
}

/** Reemplaza las ofertas por `total` inventadas, paginadas como el servidor; `estado` las saca. */
async function simularOfertas(page: Page, total: number): Promise<Fila[]> {
	const [base] = (await (await page.request.get('/api/listings?limit=1')).json()) as Fila[];
	const filas = Array.from({ length: total }, (_, i) => ({
		...base,
		id: 9000 + i,
		title: `Oferta simulada ${i + 1}`,
		group_key: `simulada-${i}`,
		status: 'nueva',
		filtered: false
	}));
	await page.route('**/api/listings?*', async (ruta) => {
		const q = new URL(ruta.request().url()).searchParams;
		const desde = Number(q.get('offset'));
		await ruta.fulfill({ json: filas.slice(desde, desde + Number(q.get('limit'))) });
	});
	await page.route('**/api/listings/*/estado', async (ruta) => {
		const id = Number(ruta.request().url().split('/').at(-2));
		filas.splice(
			filas.findIndex((f) => f.id === id),
			1
		);
		await ruta.fulfill({ json: { ok: true } });
	});
	return filas;
}

async function marcarPrimeras(page: Page, cuantas: number): Promise<void> {
	for (let i = 0; i < cuantas; i += 1) {
		const pedido = page.waitForResponse('**/estado');
		await page.getByRole('button', { name: 'Marcar postulada' }).first().click();
		await pedido;
	}
}

test.describe('con más ofertas que una página', () => {
	test.use({ contextOptions: { reducedMotion: 'reduce' } });

	test('después de marcar varias, «Cargar más» no se salta ninguna', async ({ page }) => {
		const filas = await simularOfertas(page, 60);
		await page.goto('/');
		const ofertas = page.getByRole('article');
		await expect(ofertas).toHaveCount(50);
		await marcarPrimeras(page, 5);
		await expect(ofertas).toHaveCount(45);

		await page.getByRole('button', { name: 'Cargar más' }).click();
		await expect(ofertas).toHaveCount(55);
		const titulos = await ofertas.getByRole('button', { name: /^Oferta simulada/ }).allInnerTexts();
		expect(titulos).toEqual(filas.map((f) => f.title));
		await expect(page.getByRole('button', { name: 'Cargar más' })).toHaveCount(0);
	});

	test('al marcar todas las cargadas llegan las que quedan', async ({ page }) => {
		await simularOfertas(page, 53);
		await page.goto('/');
		const ofertas = page.getByRole('article');
		await expect(ofertas).toHaveCount(50);
		await marcarPrimeras(page, 50);
		await expect(ofertas).toHaveCount(3);
		await expect(page.getByText('Sin ofertas nuevas')).toHaveCount(0);

		await marcarPrimeras(page, 3);
		await expect(page.getByText('Sin ofertas nuevas')).toBeVisible();
	});
});

test('una empresa con «ç» se agrega a la lista blanca y se quita', async ({ page }) => {
	// Otra prueba puede haberla dejado en Seguimiento.
	await page.goto('/?tab=todas');
	await page.getByRole('button', { name: 'Técnico de prueba dos' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba dos' });
	await esperarPanel(detalle);
	const quitar = detalle.getByRole('button', { name: 'Quitar de la lista' });
	await expect(detalle.getByText('Conceição Serviços no está en ninguna lista.')).toBeVisible();

	await detalle.getByRole('button', { name: 'Agregar a lista blanca' }).click();
	await expect(detalle.getByText('Conceição Serviços está en tu lista blanca.')).toBeVisible();
	await quitar.click();
	await expect(detalle.getByText('Conceição Serviços no está en ninguna lista.')).toBeVisible();
	await expect(quitar).toHaveCount(0);
});
