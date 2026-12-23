import { expect, test, type Locator } from '@playwright/test';
import { abrirPerfil, esperarPanel } from './paneles';

test.use({ viewport: { width: 390, height: 844 }, hasTouch: true });

/** Lo que se sale de la pantalla o queda cortado dentro de `raiz`, con todo desplegado. */
async function desbordes(raiz: Locator): Promise<string[]> {
	return raiz.evaluate((base) => {
		const ancho = document.documentElement.clientWidth;
		if (base !== document.body) for (const d of base.querySelectorAll('details')) d.open = true;
		const malos = [...base.querySelectorAll<HTMLElement>('*')].filter((el) => {
			const caja = el.getBoundingClientRect();
			// Con 1 px, es texto solo para el lector de pantalla.
			if (caja.width <= 1 || !el.checkVisibility()) return false;
			// Se deslizan de lado a propósito.
			if (el.closest('.tablist-scroll, .pasos-caja')) return false;
			if (caja.right > ancho + 1 || caja.left < -1) return true;
			// Un campo desplaza su propio texto.
			if (el instanceof HTMLInputElement) return false;
			const { overflowX, textOverflow } = getComputedStyle(el);
			const recorta = overflowX === 'hidden' || overflowX === 'clip';
			return recorta && textOverflow !== 'ellipsis' && el.scrollWidth > el.clientWidth + 1;
		});
		return malos.map(
			(el) => `${el.tagName}.${el.className}: ${el.textContent?.trim().slice(0, 30)}`
		);
	});
}

for (const ancho of [390, 320]) {
	test(`con la letra al 200 % nada se sale a ${ancho} px`, async ({ page }) => {
		const cdp = await page.context().newCDPSession(page);
		await cdp.send('Page.setFontSizes', { fontSizes: { standard: 32 } });
		await page.setViewportSize({ width: ancho, height: 844 });
		await page.goto('/');
		await expect(page.getByRole('article').first()).toBeVisible();
		await expect(page.locator('html')).toHaveCSS('font-size', '30px');
		await page.getByRole('button', { name: 'Filtrar ofertas' }).click();
		expect(await desbordes(page.locator('body'))).toEqual([]);

		await page.getByRole('button', { name: 'Más acciones' }).first().click();
		expect(await desbordes(page.getByRole('menu'))).toEqual([]);
		await page.keyboard.press('Escape');

		await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
		const abierto = page.getByRole('dialog');
		await esperarPanel(abierto);
		expect(await desbordes(abierto)).toEqual([]);
		await abierto.getByRole('button', { name: 'Cerrar', exact: true }).click();
		await expect(abierto).toHaveCount(0);

		const perfil = await abrirPerfil(page);
		expect(await desbordes(perfil)).toEqual([]);
		await perfil.getByRole('button', { name: 'Cerrar', exact: true }).click();
		await expect(abierto).toHaveCount(0);

		await page.getByRole('button', { name: 'Más opciones' }).click();
		await page.getByRole('menuitem', { name: 'Ajustes' }).click();
		const ajustes = page.getByRole('dialog', { name: 'Ajustes' });
		await esperarPanel(ajustes);
		expect(await desbordes(ajustes)).toEqual([]);
		await page.getByRole('button', { name: 'Abrir claves' }).click();
		const claves = page.getByRole('dialog', { name: 'Claves' });
		await expect(claves).toBeVisible();
		expect(await desbordes(claves)).toEqual([]);
	});
}
