import { expect, test } from '@playwright/test';

test('el logotipo conserva el nombre y el grabado sale solo sin ofertas', async ({ page }) => {
	const grabado = page.locator('.sisifo');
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

test('si la carga falla, el grabado acompaña al aviso con Reintentar', async ({ page }) => {
	await page.route('**/api/**', (ruta) => ruta.abort());
	await page.goto('/');
	await expect(page.getByRole('button', { name: 'Reintentar' })).toBeVisible();
	await expect(page.locator('.sisifo')).toBeVisible();
});
