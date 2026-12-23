import { expect, type Locator, type Page } from '@playwright/test';

export async function abrirOpcion(page: Page, opcion: string): Promise<void> {
	await page.getByRole('button', { name: 'Más opciones' }).first().click();
	await page.getByRole('menuitem', { name: opcion }).click();
}

// Si la hoja aún se mueve, Playwright reintenta el clic con otra alineación de scroll y la cierra.
export async function esperarPanel(panel: Locator): Promise<void> {
	await expect(panel.locator('.Drawer-sheet')).toBeInViewport({ ratio: 1 });
}

export async function abrirPerfil(page: Page): Promise<Locator> {
	await abrirOpcion(page, 'Tu perfil');
	const panel = page.getByRole('dialog', { name: 'Tu perfil' });
	await esperarPanel(panel);
	return panel;
}
