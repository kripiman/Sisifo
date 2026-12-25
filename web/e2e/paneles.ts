import { expect, type APIRequestContext, type Locator, type Page } from '@playwright/test';

/** Lo que responde `/api/agentes` sin ninguna IA. */
export const agentes = {
	claude: false,
	agy: false,
	codex: false,
	kimi: false,
	api: [],
	complemento: 'listo',
	trabajo: null
};

/** Vuelve a los de `correr.sh`. Los que guarde una prueba ocultan las ofertas de las siguientes. */
export const CARGOS_DE_PRUEBA = {
	PROFILES: null,
	PROFILE_NORTE_QUERIES: null,
	PROFILE_NORTE_LOCATIONS: null,
	PROFILE_SUR_QUERIES: null,
	PROFILE_SUR_LOCATIONS: null,
	PROFILE_BUSQUEDA_QUERIES: null,
	PROFILE_BUSQUEDA_LOCATIONS: null
};

export const SIN_CARGOS = { ...CARGOS_DE_PRUEBA, PROFILE_BUSQUEDA_QUERIES: '' };

export async function declararNombre(page: Page): Promise<void> {
	const res = await page.request.post('/api/ajustes', {
		data: { cambios: { MI_NOMBRE: 'Ana Prueba' } }
	});
	expect(res.ok()).toBe(true);
}

/** La base se comparte: una prueba que falla a medias no debe dejar la oferta en otro estado. */
export async function reponerOfertas(request: APIRequestContext): Promise<void> {
	const res = await request.get('/api/listings', { params: { text: 'Técnico de prueba' } });
	expect(res.ok()).toBe(true);
	for (const { id, status } of (await res.json()) as { id: number; status: string }[]) {
		if (status === 'nueva') continue;
		const cambio = await request.post(`/api/listings/${id}/estado`, { data: { estado: 'nueva' } });
		expect(cambio.ok()).toBe(true);
	}
}

// Si la hoja aún se mueve, Playwright reintenta el clic con otra alineación de scroll y la cierra.
export async function esperarPanel(panel: Locator): Promise<void> {
	await expect(panel.locator('.Drawer-sheet, .hoja')).toBeInViewport({ ratio: 1 });
}

/** Abre en «Filtros», o en la pestaña pedida. */
export async function abrirAjustes(page: Page, pestana?: string): Promise<Locator> {
	await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
	const ventana = page.getByRole('dialog', { name: 'Ajustes' });
	await esperarPanel(ventana);
	if (pestana) await ventana.getByRole('tab', { name: pestana }).click();
	return ventana;
}

export async function abrirAvanzadas(panel: Locator): Promise<void> {
	const resumen = panel.locator('details > summary', { hasText: 'Opciones avanzadas' });
	const abierto = await resumen.evaluate((el) => el.closest('details')?.open ?? false);
	if (!abierto) await resumen.click();
}

export async function abrirPerfil(page: Page): Promise<Locator> {
	await page.getByRole('button', { name: /^Tu perfil/ }).click();
	const panel = page.getByRole('dialog', { name: 'Tu perfil' });
	await esperarPanel(panel);
	return panel;
}
