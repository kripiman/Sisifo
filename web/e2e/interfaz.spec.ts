import { expect, test, type Locator, type Page } from '@playwright/test';
import { abrirOpcion, abrirPerfil, esperarPanel } from './paneles';

const agentes = {
	claude: false,
	agy: false,
	codex: false,
	kimi: false,
	api: [],
	trabajo: null
};

async function abrirAjustes(page: Page): Promise<void> {
	await abrirOpcion(page, 'Ajustes');
	await esperarPanel(page.getByRole('dialog', { name: 'Ajustes' }));
}

test('abre el detalle de una oferta y lo cierra con Escape', async ({ page }) => {
	await page.goto('/');
	const titulo = page.getByRole('button', { name: 'Técnico de prueba uno' });
	await titulo.click();

	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	await expect(detalle.getByText('Aviso ficticio para las pruebas.')).toBeInViewport();
	await page.keyboard.press('Escape');
	await expect(detalle).toBeHidden();
	await expect(titulo).toBeFocused();
});

test('marcar postulada mueve la oferta a Seguimiento y persiste', async ({ page }) => {
	await page.goto('/');
	await page.getByRole('button', { name: 'Técnico de prueba dos' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba dos' });
	await esperarPanel(detalle);
	const paso = detalle.getByRole('button', { name: 'Postulada', exact: true });
	await paso.click();
	await expect(paso).toHaveAttribute('aria-current', 'step');

	await page.goto('/?tab=en-viaje');
	const fila = page.getByRole('article', { name: 'Técnico de prueba dos' });
	await expect(fila).toHaveAttribute('data-status', 'postulada');
	await page.goto('/');
	await expect(page.getByRole('article', { name: 'Técnico de prueba uno' })).toBeVisible();
	await expect(fila).toHaveCount(0);
});

test('Filtradas separa los otros rubros y permite rescatar', async ({ page }) => {
	await page.goto('/?tab=filtradas');
	const soporte = page.getByRole('article', { name: 'Soporte de prueba filtrado' });
	const geomensor = page.getByRole('article', { name: 'Geomensor de prueba filtrado' });
	const rubros = page.getByRole('group', { name: 'Filtrar por rubro' });
	await expect(soporte).toBeVisible();
	await expect(geomensor).toHaveCount(0);

	await rubros.getByRole('button', { name: 'Otros rubros 1' }).click();
	await expect(geomensor).toBeVisible();
	await expect(soporte).toHaveCount(0);
	await page.reload();
	await expect(geomensor).toBeVisible();

	await geomensor.getByRole('button', { name: 'Rescatar' }).click();
	await expect(geomensor).toHaveCount(0);
	await expect(rubros.getByRole('button', { name: 'Otros rubros 0' })).toBeVisible();
	await rubros.getByRole('button', { name: 'De tu rubro 1' }).click();
	await expect(soporte).toBeVisible();
	await expect(geomensor).toHaveCount(0);

	await page.getByRole('button', { name: 'Soporte de prueba filtrado' }).click();
	const detalle = page.getByRole('dialog', { name: 'Soporte de prueba filtrado' });
	await esperarPanel(detalle);
	await detalle.getByLabel('Descartar por motivo').selectOption('no-aplica');
	await page.keyboard.press('Escape');
	await expect(detalle).toBeHidden();
	await expect(soporte).toHaveCount(0);

	// Si la otra parte no carga, no quedan las filas de la anterior.
	await rubros.getByRole('button', { name: 'Otros rubros 1' }).click();
	await expect(soporte).toBeVisible();
	await page.route('**/api/listings?*rubro=true*', (ruta) => ruta.abort());
	await rubros.getByRole('button', { name: 'De tu rubro 0' }).click();
	await expect(page.getByText('No se pudo conectar con radar')).toBeVisible();
	await expect(soporte).toHaveCount(0);
});

test('los ajustes guardados siguen al recargar', async ({ page }) => {
	await page.goto('/');
	await abrirAjustes(page);
	const campo = page.getByRole('textbox', { name: 'Máximo de años de experiencia' });
	await campo.fill('4');
	await page.getByRole('button', { name: 'Guardar', exact: true }).click();
	await expect(page.getByRole('button', { name: 'Descartar cambios' })).toBeHidden();

	await page.reload();
	await abrirAjustes(page);
	await expect(campo).toHaveValue('4');
});

async function abrirCv(page: Page): Promise<Locator> {
	await abrirPerfil(page);
	await page.getByText(/^(Agregar|Ver o editar) tu CV/).click();
	return page.getByRole('textbox', { name: 'Texto del CV' });
}

test('un CV guardado una vez sirve para proponer el perfil al volver', async ({ page }) => {
	await page.goto('/');
	const texto = await abrirCv(page);
	await texto.fill('Ana Prueba, RUT 12.345.678-5\nMesa de Ayuda\nAntofagasta, Chile');
	await page.getByRole('button', { name: 'Guardar CV' }).click();
	await expect(page.getByText('CV guardado', { exact: true })).toBeVisible();

	await page.reload();
	await abrirCv(page);
	await expect(texto).toHaveValue('Ana Prueba, RUT [RUT]\nMesa de Ayuda\nAntofagasta, Chile');
	await page.getByRole('button', { name: 'Proponer perfil en este equipo' }).click();
	const perfil = page.getByRole('group', { name: 'Perfil cv' });
	const cargos = perfil.getByRole('textbox', { name: 'Cargos, uno por línea' });
	await expect(cargos).toHaveValue('mesa de ayuda');
	await page.getByRole('button', { name: 'Guardar', exact: true }).click();
	await expect(page.getByRole('button', { name: 'Descartar cambios' })).toBeHidden();

	await page.reload();
	await abrirCv(page);
	await expect(cargos).toHaveValue('mesa de ayuda');
	await texto.fill('');
	await page.getByRole('button', { name: 'Guardar CV' }).click();
	await expect(page.getByText('CV borrado', { exact: true })).toBeVisible();
	await page.reload();
	await abrirCv(page);
	await expect(texto).toHaveValue('');
});

test('la IA recibe el CV anonimizado, y sin nombre no recibe nada', async ({ page }) => {
	await page.request.post('/api/ajustes', {
		data: { cambios: { MI_NOMBRE: null, OCULTAR_DATOS: null } }
	});
	const api = [{ id: 'groq', nombre: 'Groq', modelo: 'm', host: 'api.groq.com', local: false }];
	await page.route('**/api/agentes', (r) => r.fulfill({ json: { ...agentes, api } }));
	await page.goto('/');
	const texto = await abrirCv(page);
	await texto.fill('Ana Prueba\nSoporte TI en Empresa Ficticia');
	const ver = page.getByRole('button', { name: 'Ver qué se envía' });
	await expect(ver).toBeDisabled();
	await expect(page.getByRole('button', { name: 'Proponer perfil con IA por API' })).toBeDisabled();

	await page.getByRole('textbox', { name: 'Tu nombre' }).fill('Ana Prueba');
	await page.getByRole('textbox', { name: 'Otros datos por ocultar' }).fill('Empresa Ficticia');
	await ver.click();
	const envio = page.getByRole('region', { name: 'Esto es lo que recibe la IA' });
	await expect(envio).toHaveText('[nombre]\nSoporte TI en [dato 1]');
	await texto.fill('Otro texto');
	await expect(envio).toHaveCount(0);

	await page.reload();
	await abrirCv(page);
	await expect(page.getByRole('textbox', { name: 'Otros datos por ocultar' })).toHaveValue(
		'Empresa Ficticia'
	);
});

for (const tipo of ['pdf', 'docx']) {
	test(`lee un CV en ${tipo}, oculta los datos y no lo guarda sin pedirlo`, async ({ page }) => {
		await page.goto('/');
		const texto = await abrirCv(page);
		await texto.fill('Renta conversable');
		await page.getByLabel('Agregar desde un PDF o DOCX').setInputFiles(`e2e/cv-inventado.${tipo}`);
		await expect(texto).toHaveValue(/^Renta conversable\n\n[^]*Técnico de Soporte TI/);
		await expect(texto).toHaveValue(/\[RUT\] \| \[correo\] \| \[teléfono\]/);
		await expect(page.getByText('Sin guardar')).toBeVisible();

		await page.keyboard.press('Escape');
		await expect(page.getByRole('dialog', { name: 'Tu perfil' })).toBeHidden();
		await abrirPerfil(page);
		await expect(texto).toHaveValue(/Técnico de Soporte TI/);
		await page.reload();
		await abrirCv(page);
		await expect(texto).toHaveValue('');
	});
}

test('el cambio de tema termina y se recuerda', async ({ page }) => {
	const fondo = () => page.evaluate(() => getComputedStyle(document.body).backgroundColor);
	await page.goto('/');
	const claro = await fondo();
	await abrirOpcion(page, 'Tema oscuro');
	await expect(page.locator('html.cambiando-tema')).toHaveCount(1);
	await expect(page.locator('html.cambiando-tema')).toHaveCount(0);
	const oscuro = await fondo();
	expect(oscuro).not.toBe(claro);

	await page.reload();
	expect(await fondo()).toBe(oscuro);
});

async function declararNombre(page: Page): Promise<void> {
	const res = await page.request.post('/api/ajustes', {
		data: { cambios: { MI_NOMBRE: 'Ana Prueba' } }
	});
	expect(res.ok()).toBe(true);
}

test('ocultar la barra no corta el aviso del agente', async ({ page }) => {
	const trabajo = (estado: string) => ({
		tipo: 'buscar',
		agente: 'claude',
		inicio: new Date().toISOString(),
		fin: null,
		estado,
		log: '',
		resumen: null,
		nuevas: null
	});
	let estado = 'corriendo';
	await page.route('**/api/agentes', (r) =>
		r.fulfill({ json: { ...agentes, claude: true, trabajo: trabajo(estado) } })
	);
	await page.route('**/api/agentes/trabajo', (r) => r.fulfill({ json: trabajo(estado) }));
	await page.goto('/');
	await expect(page.getByRole('button', { name: /^Agente/ })).toBeVisible();
	await abrirOpcion(page, 'Ocultar barra');
	await expect(page.getByRole('button', { name: /^Agente/ })).toBeHidden();

	const recarga = page.waitForRequest(/\/api\/listings/);
	estado = 'ok';
	await recarga;
});

test('sin Claude, el asistente ofrece las otras IA y dice a dónde va el texto', async ({
	page
}) => {
	await declararNombre(page);
	const api = [
		{ id: 'groq', nombre: 'Groq', modelo: 'm', host: 'api.groq.com', local: false },
		{ id: 'propio', nombre: 'Servicio propio', modelo: 'auto', host: 'localhost', local: true }
	];
	await page.route('**/api/agentes', (r) => r.fulfill({ json: { ...agentes, codex: true, api } }));
	await page.route('**/api/listings/*/asistente', (r) =>
		r.fulfill({ json: { texto: 'Listo.', respuestas: [], ia: 'Groq' } })
	);
	await page.goto('/');
	await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	await esperarPanel(detalle);
	await detalle.getByText('Preguntas de postulación').click();

	const selector = detalle.getByRole('combobox', { name: 'IA' });
	const envio = detalle.locator('#asistente-envio');
	await expect(selector).toHaveValue('codex');
	await expect(envio).toContainText('se envían a OpenAI.');
	await selector.selectOption('IA por API');
	await expect(envio).toContainText('se envían a Groq; si falla, Servicio propio (localhost).');
	await expect(envio).toContainText('puede reenviar el texto a otros proveedores');

	await detalle.getByRole('textbox', { name: 'Preguntas del formulario' }).fill('¿Renta?');
	const pedido = page.waitForRequest('**/api/listings/*/asistente');
	await detalle.getByRole('button', { name: 'Enviar' }).click();
	expect((await pedido).postDataJSON().agente).toBe('api');
	await expect(detalle.getByText('Asistente · Groq')).toBeVisible();
});

test('redacta, edita y guarda una respuesta de postulación', async ({ page }) => {
	await declararNombre(page);
	await page.route('**/api/agentes', (r) => r.fulfill({ json: { ...agentes, claude: true } }));
	const enviados: { mensajes: { rol: string; texto: string }[] }[] = [];
	await page.route('**/api/listings/*/asistente', (r) => {
		enviados.push(r.request().postDataJSON());
		return r.fulfill({
			json: {
				ia: null,
				texto: 'Revisa la renta.',
				respuestas: [{ pregunta: '¿Renta?', respuesta: 'A convenir', faltan: ['monto'] }]
			}
		});
	});
	await page.goto('/');
	const abrir = async () => {
		await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
		const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
		await esperarPanel(detalle);
		await detalle.getByText('Preguntas de postulación').click();
		return detalle;
	};
	const detalle = await abrir();
	const cuadro = detalle.getByRole('textbox', { name: 'Preguntas del formulario' });
	await cuadro.fill('¿Renta? Escribe a ana@example.com');
	await detalle.getByRole('button', { name: 'Enviar' }).click();
	const respuesta = detalle.getByRole('textbox', { name: '¿Renta?' });
	await expect(respuesta.first()).toHaveValue('A convenir');
	await expect(detalle.getByText('Falta: monto')).toBeVisible();
	expect(enviados[0].mensajes[0].texto).toBe('¿Renta? Escribe a [correo]');

	await respuesta.first().fill('Conversable, escribe a ana@example.com');
	await detalle.getByRole('button', { name: 'Guardar', exact: true }).click();
	await expect(detalle.getByText('1 guardada')).toBeVisible();
	await expect(detalle.getByRole('button', { name: 'Guardada', exact: true })).toHaveCount(2);

	// Volver al primer mensaje: el envío siguiente no arrastra lo anterior.
	const cambio = detalle.getByRole('textbox', { name: 'Pide un cambio o pega otra' });
	await cambio.fill('Más corta');
	await detalle.getByRole('button', { name: 'Enviar' }).click();
	await expect(detalle.getByText('Revisa la renta.')).toHaveCount(2);
	expect(enviados[1].mensajes).toHaveLength(3);
	await respuesta.last().fill('Edición sin guardar');
	await cambio.fill('Pendiente');
	const turnos = detalle.getByRole('list', { name: 'Conversación' });
	await detalle.getByRole('button', { name: /^Volver aquí: ¿Renta/ }).click();
	await expect(turnos).toHaveCount(0);
	await expect(cuadro).toHaveValue('¿Renta? Escribe a [correo]\n\nPendiente');
	await expect(cuadro).toBeFocused();
	await detalle.getByRole('button', { name: 'Deshacer' }).click();
	await expect(turnos.getByText('Revisa la renta.')).toHaveCount(2);
	await expect(respuesta.last()).toHaveValue('Edición sin guardar');
	await expect(cambio).toHaveValue('Pendiente');
	await detalle.getByRole('button', { name: /^Volver aquí: ¿Renta/ }).click();
	await cuadro.fill('¿Renta?');
	await detalle.getByRole('button', { name: 'Enviar' }).click();
	await expect(turnos.getByText('Revisa la renta.')).toHaveCount(1);
	expect(enviados[2].mensajes).toEqual([{ rol: 'usuario', texto: '¿Renta?' }]);
	await expect(detalle.getByRole('button', { name: 'Deshacer' })).toHaveCount(0);
	await expect(detalle.getByText('1 guardada')).toBeVisible();

	await page.reload();
	await abrir();
	await expect(respuesta).toHaveValue('Conversable, escribe a [correo]');
	await detalle.getByRole('button', { name: 'Borrar' }).click();
	await expect(respuesta).toHaveCount(0);
});

test('la respuesta avisa qué datos tuyos lleva, mientras los lleve', async ({ page }) => {
	await declararNombre(page);
	await page.route('**/api/agentes', (r) => r.fulfill({ json: { ...agentes, claude: true } }));
	const propuesta = {
		pregunta: '¿Contacto?',
		respuesta: 'Mi fono es +56 9 1234 5678',
		faltan: [],
		datos: ['+56 9 1234 5678']
	};
	await page.route('**/api/listings/*/asistente', (r) =>
		r.fulfill({ json: { ia: null, texto: '', respuestas: [propuesta] } })
	);
	await page.goto('/');
	await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	await esperarPanel(detalle);
	await detalle.getByText('Preguntas de postulación').click();
	await detalle.getByRole('textbox', { name: 'Preguntas del formulario' }).fill('¿Contacto?');
	await detalle.getByRole('button', { name: 'Enviar' }).click();
	const aviso = detalle.getByText('Lleva datos tuyos: +56 9 1234 5678.');
	await expect(aviso).toBeVisible();
	await detalle.getByRole('textbox', { name: '¿Contacto?' }).fill('Prefiero no decirlo');
	await expect(aviso).toHaveCount(0);
});

test('las flechas recorren las pestañas y Tab pasa de largo', async ({ page }) => {
	await page.goto('/');
	const pestana = (nombre: RegExp) => page.getByRole('tab', { name: nombre });
	await pestana(/^Nuevas/).focus();
	await page.keyboard.press('ArrowRight');
	await expect(pestana(/^Seguimiento/)).toBeFocused();
	await page.keyboard.press('End');
	await expect(page.getByRole('tab').last()).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(page.locator('[role="tab"]:focus')).toHaveCount(0);
	await page.keyboard.press('Shift+Tab');
	await expect(page.locator('[role="tab"]:focus')).toHaveCount(1);
});

test('el aviso de Deshacer espera mientras se lo mira', async ({ page }) => {
	await page.clock.install();
	await page.goto('/');
	const fila = page.getByRole('article').filter({ hasText: 'Técnico de prueba uno' });
	await fila.getByRole('button', { name: 'Marcar postulada' }).click();
	const deshacer = page.getByRole('button', { name: 'Deshacer' });
	await page.clock.runFor(8_000);
	await deshacer.hover();
	await page.clock.runFor(30_000);
	await expect(deshacer).toBeVisible();
	await deshacer.focus();
	await page.mouse.move(0, 0);
	await page.clock.runFor(30_000);
	await expect(deshacer).toBeVisible();
	await deshacer.click();
	await expect(fila).toBeVisible();
});

test('cerrar el detalle con el ratón sobre Deshacer no deja el aviso fijo', async ({
	page,
	request
}) => {
	await page.clock.install();
	await page.goto('/');
	const fila = page.getByRole('article').filter({ hasText: 'Técnico de prueba uno' });
	const id = (await fila.getAttribute('aria-labelledby'))!.replace('fila-titulo-', '');
	await page.getByRole('button', { name: 'Técnico de prueba uno' }).click();
	const detalle = page.getByRole('dialog', { name: 'Técnico de prueba uno' });
	await esperarPanel(detalle);
	await detalle.getByRole('button', { name: 'Postulada', exact: true }).click();
	const deshacer = page.getByRole('button', { name: 'Deshacer' });
	await deshacer.hover();
	await page.clock.runFor(20_000);
	await expect(deshacer).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(detalle).toBeHidden();
	await expect(deshacer).toBeVisible();
	await page.clock.runFor(12_000);
	await expect(deshacer).toHaveCount(0);
	await request.post(`/api/listings/${id}/estado`, { data: { estado: 'nueva' } });
});

test('los campos se distinguen del fondo en los dos temas', async ({ page }) => {
	for (const colorScheme of ['light', 'dark'] as const) {
		await page.emulateMedia({ colorScheme });
		await page.goto('/');
		const contraste = await page
			.getByRole('searchbox')
			.first()
			.evaluate((campo) => {
				const luz = (color: string): number => {
					const lienzo = document.createElement('canvas').getContext('2d')!;
					lienzo.fillStyle = color;
					lienzo.fillRect(0, 0, 1, 1);
					const [r, g, b] = [...lienzo.getImageData(0, 0, 1, 1).data].map((v) => {
						const c = v / 255;
						return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
					});
					return 0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05;
				};
				const raiz = getComputedStyle(document.documentElement);
				const borde = luz(getComputedStyle(campo).borderTopColor);
				return ['--surface', '--bg', '--surface-subtle'].map((fondo) => {
					const f = luz(raiz.getPropertyValue(fondo));
					return Math.max(borde, f) / Math.min(borde, f);
				});
			});
		expect(Math.min(...contraste), colorScheme).toBeGreaterThanOrEqual(3);
	}
});
