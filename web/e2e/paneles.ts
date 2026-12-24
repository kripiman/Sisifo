import { expect, type APIRequestContext, type Locator, type Page } from '@playwright/test';

/** Lo que responde `/api/agentes` sin ninguna IA. */
export const agentes = {
	claude: false,
	agy: false,
	codex: false,
	kimi: false,
	api: [],
	trabajo: null
};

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

export async function abrirOpcion(page: Page, opcion: string): Promise<void> {
	await page.getByRole('button', { name: 'Más opciones' }).first().click();
	await page.getByRole('menuitem', { name: opcion }).click();
}

// Si la hoja aún se mueve, Playwright reintenta el clic con otra alineación de scroll y la cierra.
export async function esperarPanel(panel: Locator): Promise<void> {
	await expect(panel.locator('.Drawer-sheet, .hoja')).toBeInViewport({ ratio: 1 });
}

/** Abre en «Claves», o en la pestaña pedida. */
export async function abrirAjustes(page: Page, pestana?: string): Promise<Locator> {
	await abrirOpcion(page, 'Ajustes');
	const ventana = page.getByRole('dialog', { name: 'Ajustes' });
	await esperarPanel(ventana);
	if (pestana) await ventana.getByRole('tab', { name: pestana }).click();
	return ventana;
}

export async function abrirPerfil(page: Page): Promise<Locator> {
	await abrirOpcion(page, 'Tu perfil');
	const panel = page.getByRole('dialog', { name: 'Tu perfil' });
	await esperarPanel(panel);
	return panel;
}
