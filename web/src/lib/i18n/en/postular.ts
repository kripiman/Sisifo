import type { Textos } from '../es/index.ts';

export const postular: Textos['postular'] = {
	ia: 'AI',
	redactando: 'Drafting…',
	guardada: 'Saved',
	copiada: 'Copied',
	asistente: {
		titulo: 'Application questions',
		guardadas: (n) => `${n} saved`,
		respuestasGuardadas: 'Saved answers',
		conversacion: 'Conversation',
		tu: 'You',
		volverAqui: 'Go back here',
		volverAquiAria: (texto) => `Go back here: ${texto}`,
		autor: (ia) => (ia ? `Assistant · ${ia}` : 'Assistant'),
		sinNombre:
			'Before using it, enter your name in “Your profile”: Sísifo hides it in everything it sends to the AI.',
		sinPerfil:
			"You haven't saved your CV yet: add it in “Your profile”. Without it, the AI only uses what you write here.",
		etiquetaInicio: 'Form questions',
		etiquetaSeguir: 'Ask for a change or paste another',
		placeholderInicio: 'Paste the questions as they appear',
		placeholderSeguir: 'Shorter, mention Active Directory…',
		enviar: 'Send',
		avisoEnvio: (destino, nota) =>
			`The posting, your CV, similar saved answers, and this chat are sent to ${destino}. ${nota} Your name, RUT, email, phone, address, links, and anything you added in “Your profile” are hidden first. Review each answer before sending it.`,
		sinIa:
			'To draft answers, add a provider key in Settings, “Keys”, or install Claude or Codex on the computer running Sísifo.',
		sinIaTelefono: 'To draft answers, add a provider key in Settings, “Keys”.',
		sinCargar: 'Could not load the saved answers',
		sinPreparar: 'Could not set up the assistant',
		mensajeLargo: 'The message is over 4 KB: send the questions in smaller parts.',
		sinConsultar: 'Could not ask the AI'
	},
	respuesta: {
		falta: (datos) => `Missing: ${datos}`,
		datosPersonales: (datos) =>
			`Includes your personal details: ${datos}. Keep them only if the question asks for them.`,
		borrar: 'Delete',
		caracteres: (n) => (n === 1 ? '1 character' : `${n} characters`),
		copiadaAviso: 'Answer copied',
		sinCopiar: 'Could not copy: select the text and copy it manually.',
		sinGuardar: 'Could not save the answer',
		sinBorrar: 'Could not delete the answer'
	},
	carta: {
		base: 'Base letter',
		presentacion: 'Cover letter',
		sinGuardarEstado: 'Unsaved',
		ayudaBase:
			'Write only the body. Sísifo adds your name, contact info, date, greeting, and signature. Each listing can have its own version based on this one.',
		ayudaOferta:
			'Write only the body. Sísifo adds your name, contact info, date, greeting to the company, and signature.',
		redactarCon: (ia) => `Draft with ${ia}`,
		sinNombreIa: (ia) =>
			`Enter your name in “Your profile” to use ${ia}: Sísifo hides it in what it sends.`,
		envioBase: (destino, nota) =>
			`Your CV and this saved text are sent to ${destino} without your name, RUT, email, phone, comuna, address, or links. ${nota}`,
		envioOferta: (destino, nota) =>
			`The posting, your CV, and your base letter are sent to ${destino} without your name, RUT, email, phone, comuna, address, or links. ${nota}`,
		sinIa:
			'To have an AI draft it, add a provider key in Settings, “Keys”, or install Claude or Codex on the computer running Sísifo.',
		sinIaTelefono: 'To have an AI draft it, add a provider key in Settings, “Keys”.',
		textoEtiqueta: 'Letter text',
		revisar: (ia) =>
			ia ? `Drafted by ${ia}. Review it before saving.` : 'Review it before saving.',
		larga: 'The text is over 8 KB: shorten it to save.',
		guardar: 'Save letter',
		guardarParaVer: 'Save it to copy or download it in Word with your details.',
		sinNombreVer: 'Enter your name in “Your profile” to copy or download it in Word.',
		mostrar: 'Show the letter',
		cargando: 'Loading the letter…',
		sinCargar: 'Could not load the letter',
		sinRedactar: 'Could not draft the letter',
		sinGuardar: 'Could not save the letter',
		asiQueda: 'Preview',
		faltantes: (datos) =>
			`Missing from “Your profile”: ${datos}. The letter goes out without that.`,
		incluirRut: 'Include RUT',
		descargarWord: 'Download Word',
		copiadaAviso: 'Letter copied',
		sinCopiar: 'Could not copy: select the text under “Preview” and copy it manually.'
	}
};
