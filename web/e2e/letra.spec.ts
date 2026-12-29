import { expect, test, type Locator } from '@playwright/test';
import { abrirAjustes, abrirPerfil, agentes, esperarPanel } from './paneles';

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
		await page.route('**/api/agentes', (r) =>
			r.fulfill({ json: { ...agentes, claude: true, agy: true, codex: true, kimi: true } })
		);
		await page.goto('/');
		await expect(page.getByRole('article').first()).toBeVisible();
		await expect(page.locator('html')).toHaveCSS('font-size', '30px');
		await page.getByRole('button', { name: 'Filtrar ofertas' }).click();
		expect(await desbordes(page.locator('body'))).toEqual([]);

		await page.getByRole('button', { name: 'Más acciones' }).first().click();
		expect(await desbordes(page.getByRole('menu'))).toEqual([]);
		await page.keyboard.press('Escape');

		await page.getByRole('button', { name: 'IA', exact: true }).click();
		const ia = page.getByRole('region', { name: 'Búsqueda con IA' });
		await expect(ia).toBeInViewport({ ratio: 1 });
		expect(await desbordes(ia)).toEqual([]);
		const buscar = ia.getByRole('button', { name: 'Buscar con IA' });
		await buscar.scrollIntoViewIfNeeded();
		await expect(buscar).toBeInViewport({ ratio: 1 });
		await page.keyboard.press('Escape');

		await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
		const abierto = page.getByRole('dialog');
		await esperarPanel(abierto);
		expect(await desbordes(abierto)).toEqual([]);
		const hoja = abierto.locator('.Drawer-sheet');
		const titulo = abierto.getByRole('heading', { name: 'Técnico de prueba uno' });
		const libre = (await hoja.boundingBox())!.width;
		expect((await titulo.boundingBox())!.width).toBeGreaterThan(libre * 0.75);
		await hoja.evaluate((el) => el.scrollTo(0, 800));
		await expect(abierto.getByRole('link', { name: 'Ver aviso original' })).toBeInViewport();
		await abierto.getByRole('button', { name: 'Volver', exact: true }).click();
		await expect(abierto).toHaveCount(0);

		const perfil = await abrirPerfil(page);
		expect(await desbordes(perfil)).toEqual([]);
		await perfil.getByRole('button', { name: 'Volver', exact: true }).click();
		await expect(abierto).toHaveCount(0);

		const ajustes = await abrirAjustes(page);
		for (const pestana of await ajustes.getByRole('tab').all()) {
			await pestana.click();
			await expect(pestana).toBeInViewport({ ratio: 1 });
			// «Claves» se monta y carga recién al entrar.
			if ((await pestana.textContent())?.trim() === 'Claves') {
				await expect(ajustes.getByRole('region', { name: 'Proveedores de IA' })).toBeVisible();
			}
			expect(await desbordes(ajustes)).toEqual([]);
		}
	});
}
