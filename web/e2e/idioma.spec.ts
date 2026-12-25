import { expect, test, type Locator, type Page } from '@playwright/test';
import { agentes, esperarPanel } from './paneles';

const fijar = (page: Page, IDIOMA: string | null) =>
	page.request.post('/api/ajustes', { data: { cambios: { IDIOMA } } });

test.afterEach(({ page }) => fijar(page, null));

/** Datos de las ofertas de prueba, nombres propios y el nombre de cada idioma, que va en el suyo. */
const DATOS =
	/(Técnico|Soporte|Geomensor) de prueba( uno| dos| filtrado)?|Aviso ficticio para las pruebas|Empresa Ficticia|Conceição Serviços|Empleos Públicos|Español|Idioma/g;
const ESPANOL =
	/[áéíóúñ¿¡«»]|\b(el|los|las|del|para|con|sin|tu|tus|una|que|por|oferta|ofertas|cargo|buscar|guardar|ajustes)\b/i;

/** Lo que se lee y lo que anuncia un lector de pantalla. */
async function enEspanol(raiz: Locator): Promise<string[]> {
	const textos = await raiz.evaluate((nodo) => {
		const hallados: string[] = [];
		const recorrido = document.createTreeWalker(
			nodo,
			NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT
		);
		for (let n: Node | null = nodo; n; n = recorrido.nextNode()) {
			if (n instanceof Element) {
				for (const a of ['aria-label', 'title', 'placeholder', 'alt', 'aria-valuetext']) {
					hallados.push(n.getAttribute(a) ?? '');
				}
			} else if (!n.parentElement?.closest('script, style, datalist, noscript')) {
				hallados.push(n.textContent ?? '');
			}
		}
		return hallados;
	});
	return [...new Set(textos.map((t) => t.trim()))].filter((t) =>
		ESPANOL.test(t.replace(DATOS, ''))
	);
}

async function abrir(page: Page, boton: string | RegExp, dialogo: string): Promise<Locator> {
	await page.getByRole('button', { name: boton }).first().click();
	const panel = page.getByRole('dialog', { name: dialogo });
	await esperarPanel(panel);
	return panel;
}

const elegir = (ajustes: Locator, idioma: string) =>
	ajustes.getByRole('combobox', { name: /^(Radar language|Idioma de radar)/ }).selectOption(idioma);

test.describe('con el navegador en inglés', () => {
	test.use({ locale: 'en-US' });

	test('abre en inglés, y elegir español se mantiene al recargar', async ({ page }) => {
		await page.goto('/');
		await expect(page.locator('html')).toHaveAttribute('lang', 'en-US');
		const ajustes = await abrir(page, 'Settings', 'Settings');
		await ajustes.getByRole('tab', { name: 'Language (Idioma)' }).click();
		await elegir(ajustes, 'es');
		await ajustes.getByRole('button', { name: 'Save', exact: true }).click();

		const enEspanolYa = page.getByRole('dialog', { name: 'Ajustes' });
		await expect(enEspanolYa.getByText('Ajustes guardados')).toBeVisible();
		await page.reload();
		await expect(page.locator('html')).toHaveAttribute('lang', 'es-CL');
		await expect(page.getByRole('button', { name: 'Ajustes', exact: true })).toBeVisible();
	});

	for (const [equipo, viewport] of Object.entries({
		computador: { width: 1280, height: 800 },
		teléfono: { width: 390, height: 844 }
	})) {
		test(`ningún panel queda en español en el ${equipo}`, async ({ page }) => {
			await page.setViewportSize(viewport);
			await page.route('**/api/agentes', (ruta) =>
				ruta.fulfill({ json: { ...agentes, claude: true, codex: true, agy: true } })
			);
			for (const tab of ['', 'en-viaje', 'cerradas', 'filtradas', 'todas']) {
				await page.goto(`/?tab=${tab}`);
				await expect(page.getByRole('main')).toBeVisible();
				await expect(page.locator('[aria-busy="true"]')).toHaveCount(0);
				expect(await enEspanol(page.locator('body')), `pestaña «${tab}»`).toEqual([]);
			}

			await page.goto('/?tab=filtradas');
			const detalle = await abrir(page, 'Soporte de prueba filtrado', 'Soporte de prueba filtrado');
			await expect(detalle.getByText('outside your area').first()).toBeVisible();
			expect(await enEspanol(detalle), 'detalle').toEqual([]);

			await page.goto('/');
			const ajustes = await abrir(page, 'Settings', 'Settings');
			for (const pestana of await ajustes.getByRole('tab').all()) {
				await pestana.click();
				expect(await enEspanol(ajustes), `Ajustes, ${await pestana.textContent()}`).toEqual([]);
			}
			await page.goto('/');
			const perfil = await abrir(page, /^Your profile/, 'Your profile');
			for (const grupo of await perfil.locator('summary').all()) await grupo.click();
			expect(await enEspanol(perfil), 'Tu perfil').toEqual([]);
		});
	}
});

test('cambiar de idioma no pierde un borrador ni vuelve atrás', async ({ page }) => {
	await page.goto('/');
	const perfil = await abrir(page, /^Tu perfil/, 'Tu perfil');
	await perfil.getByRole('textbox', { name: 'Tu nombre' }).fill('Ana Borrador');
	await page.keyboard.press('Escape');
	await expect(perfil).toBeHidden();

	const ajustes = await abrir(page, 'Ajustes', 'Ajustes');
	await ajustes.getByRole('tab', { name: 'Idioma (Language)' }).click();
	await elegir(ajustes, 'en');
	await ajustes.getByRole('button', { name: 'Guardar', exact: true }).click();
	const enIngles = page.getByRole('dialog', { name: 'Settings' });
	await expect(enIngles.getByText('Settings saved')).toBeVisible();
	await expect(page.locator('html')).toHaveAttribute('lang', 'en-US');
	await page.keyboard.press('Escape');
	await expect(enIngles).toBeHidden();

	const profile = await abrir(page, /^Your profile/, 'Your profile');
	await expect(profile.getByRole('textbox', { name: 'Your name' })).toHaveValue('Ana Borrador');
});
