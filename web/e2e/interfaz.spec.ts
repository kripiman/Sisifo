import { expect, test, type Locator, type Page } from '@playwright/test';
import {
	abrirAjustes,
	abrirAvanzadas,
	abrirPerfil,
	agentes,
	CARGOS_DE_PRUEBA,
	declararNombre,
	esperarPanel,
	SIN_CARGOS
} from './paneles';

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
	await expect(page.getByText('No se pudo conectar con Sísifo')).toBeVisible();
	await expect(soporte).toHaveCount(0);
});

test('los ajustes guardados siguen al recargar', async ({ page }) => {
	await page.goto('/');
	let ajustes = await abrirAjustes(page, 'Filtros');
	await abrirAvanzadas(ajustes);
	const campo = page.getByRole('textbox', { name: 'Máximo fijo de años de experiencia' });
	await campo.fill('4');
	await page.getByRole('button', { name: 'Guardar', exact: true }).click();
	await expect(page.getByRole('status').getByText('Ajustes guardados')).toBeVisible();

	await page.reload();
	ajustes = await abrirAjustes(page, 'Filtros');
	await abrirAvanzadas(ajustes);
	await expect(campo).toHaveValue('4');
});

test('las pestañas de Ajustes comparten el borrador y se recorren con flechas', async ({
	page
}) => {
	await page.goto('/');
	const ajustes = await abrirAjustes(page);
	const pestanas = ajustes.getByRole('tab');
	await expect(pestanas).toHaveText([
		'Filtros',
		'Fuentes',
		'Avisos y límites',
		'Idioma (Language)',
		'Copia de datos',
		'Claves'
	]);
	const guardar = ajustes.getByRole('button', { name: 'Guardar', exact: true });
	const claves = pestanas.last();

	await pestanas.first().press('ArrowRight');
	await expect(pestanas.nth(1)).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(pestanas.nth(1)).toHaveAttribute('aria-selected', 'true');
	await expect(ajustes.getByRole('tabpanel', { name: 'Fuentes' })).toBeVisible();

	await claves.click();
	await expect(guardar).toHaveCount(0);
	await pestanas.first().click();

	const excluye = ajustes.getByRole('textbox', { name: 'Palabras que descartan' });
	const excluidas = ajustes
		.getByRole('list', { name: 'Palabras que descartan' })
		.getByRole('listitem');
	await excluye.fill('vendedor');
	await claves.click();
	await expect(guardar).toBeInViewport({ ratio: 1 });
	await ajustes.getByRole('button', { name: 'Volver' }).click();
	await expect(ajustes).toBeHidden();
	await expect(page.getByText('Quedan cambios sin guardar en Ajustes')).toBeVisible();

	await abrirAjustes(page, 'Filtros');
	await expect(excluidas).toHaveText(['vendedor']);
	await claves.click();
	await ajustes.getByRole('button', { name: 'Descartar cambios' }).press('Enter');
	await expect(guardar).toHaveCount(0);
	await expect(claves).toBeFocused();
	await pestanas.first().click();
	await expect(excluye).toBeVisible();
	await expect(excluidas).toHaveCount(0);

	await excluye.fill('vendedor');
	await claves.click();
	await guardar.press('Enter');
	await expect(ajustes.getByRole('status').filter({ hasText: 'Ajustes guardados' })).toBeVisible();
	await expect(guardar).toBeFocused();
	await page.request.post('/api/ajustes', { data: { cambios: { EXCLUDE_KEYWORDS: null } } });
});

async function abrirCv(page: Page): Promise<Locator> {
	await abrirPerfil(page);
	await page.getByText(/^(Agregar|Ver o editar) tu CV/).click();
	return page.getByRole('textbox', { name: 'Texto del CV' });
}

test('un CV guardado una vez sirve para proponer los cargos al volver', async ({ page }) => {
	await page.request.post('/api/ajustes', { data: { cambios: SIN_CARGOS } });
	await page.goto('/');
	const texto = await abrirCv(page);
	await texto.fill('Ana Prueba, RUT 12.345.678-5\nMesa de Ayuda\nAntofagasta, Chile');
	await page.getByRole('button', { name: 'Guardar CV' }).click();
	await expect(page.getByText('CV guardado', { exact: true })).toBeVisible();

	await page.reload();
	await abrirCv(page);
	await expect(texto).toHaveValue('Ana Prueba, RUT [RUT]\nMesa de Ayuda\nAntofagasta, Chile');
	await page.getByRole('button', { name: 'Proponer cargos en este equipo' }).click();
	// La portada también tiene el campo mientras no hay cargos.
	const perfil = page.getByRole('dialog', { name: 'Tu perfil' });
	const cargos = perfil
		.getByRole('list', { name: 'Cargos a los que postulas' })
		.getByRole('listitem');
	await expect(cargos).toHaveText(['mesa de ayuda']);
	await expect(perfil.getByLabel('Comuna o ciudad')).toHaveValue('Antofagasta');
	await page.getByRole('button', { name: 'Guardar', exact: true }).click();
	await expect(page.getByRole('status').getByText('Ajustes guardados')).toBeVisible();

	await page.reload();
	await abrirCv(page);
	await expect(cargos).toHaveText(['mesa de ayuda']);
	await expect(page.getByText('Tu región: Antofagasta')).toBeVisible();
	await texto.fill('');
	await page.getByRole('button', { name: 'Guardar CV' }).click();
	await expect(page.getByText('CV borrado', { exact: true })).toBeVisible();
	await page.reload();
	await abrirCv(page);
	await expect(texto).toHaveValue('');
	await page.request.post('/api/ajustes', { data: { cambios: CARGOS_DE_PRUEBA } });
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
	await expect(page.getByRole('button', { name: 'Proponer cargos con IA por API' })).toBeDisabled();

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
	const interruptor = page.getByRole('switch', { name: 'Tema oscuro' });
	await expect(interruptor).not.toBeChecked();
	await interruptor.press('Space');
	await expect(page.locator('html.cambiando-tema')).toHaveCount(1);
	await expect(page.locator('html.cambiando-tema')).toHaveCount(0);
	const oscuro = await fondo();
	expect(oscuro).not.toBe(claro);

	await page.reload();
	expect(await fondo()).toBe(oscuro);
	await expect(interruptor).toBeChecked();
});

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
	await expect(page.getByRole('button', { name: /^IA\b/ })).toBeVisible();
	await page.getByRole('button', { name: 'Ocultar barra' }).click();
	await expect(page.getByRole('button', { name: /^IA\b/ })).toBeHidden();
	await expect(page.getByRole('button', { name: 'Mostrar barra' })).toBeFocused();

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
