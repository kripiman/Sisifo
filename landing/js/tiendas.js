const AVISOS = {
	play: ['Próximamente en Google Play. Mientras tanto, ', 'descarga el APK para Android', '.'],
	apple: ['Próximamente en App Store. Por ahora no hay versión para iPhone.']
};
const DESCARGA = 'https://github.com/kripiman/Sisifo/releases/latest';

export function avisarTienda(boton) {
	const grupo = boton.closest('.tiendas');
	for (const b of grupo.querySelectorAll('.tienda')) b.classList.toggle('apretada', b === boton);
	const [antes, enlace, despues = ''] = AVISOS[boton.dataset.tienda];
	const partes = [antes];
	if (enlace) {
		const a = document.createElement('a');
		a.href = DESCARGA;
		a.textContent = enlace;
		partes.push(a, despues);
	}
	grupo.querySelector('.aviso-tienda').replaceChildren(...partes);
}

/** El sistema se lee aquí mismo y no se envía ni se guarda. */
function sistemaActual() {
	const agente = navigator.userAgent;
	if (/iPhone|iPad|iPod/.test(agente)) return 'iPhone';
	if (/Android/.test(agente)) return 'android';
	if (/Windows/.test(agente)) return 'windows';
	// Un iPad se presenta como Mac; se distingue porque tiene pantalla táctil.
	if (/Macintosh/.test(agente)) return navigator.maxTouchPoints > 1 ? 'iPhone' : 'Mac';
	return /Linux|X11/.test(agente) ? 'linux' : '';
}

export function ofrecerSistema(seccion) {
	const sistema = sistemaActual();
	const suyo = seccion.querySelector(`[data-sistema="${sistema}"]`);
	if (suyo) {
		suyo.classList.add('suyo');
		suyo.parentElement.prepend(suyo);
		const nombre = suyo.querySelector('.sistema');
		nombre.textContent = `Descargar para ${nombre.textContent}`;
	} else if (sistema) {
		const aviso = seccion.querySelector('.sin-version');
		aviso.textContent = `Todavía no hay versión para ${sistema}.`;
		aviso.hidden = false;
	}
}
