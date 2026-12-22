import { defineConfig, devices } from '@playwright/test';

// La levanta e2e/correr.sh con una base de prueba; nunca apunta a un `radar serve` del equipo.
const baseURL = process.env.E2E_URL;
if (!baseURL) throw new Error('Falta E2E_URL: corre `make e2e` desde la raíz del repositorio.');

export default defineConfig({
	testDir: 'e2e',
	// Las pruebas comparten la misma base.
	workers: 1,
	forbidOnly: Boolean(process.env.CI),
	reporter: process.env.CI ? [['github'], ['html', { open: 'never' }]] : 'list',
	use: {
		baseURL,
		locale: 'es-CL',
		colorScheme: 'light',
		trace: 'retain-on-failure'
	},
	projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }]
});
