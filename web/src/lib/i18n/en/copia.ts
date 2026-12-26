import type { Textos } from '../es/index.ts';

export const copia: Textos['copia'] = {
	pestana: 'Data copy',
	guardarTitulo: 'Save a copy',
	guardarAyuda:
		'One file with your listings, applications, notes, letters, saved CV, documents and settings, to take to another computer. It holds personal data: keep it somewhere safe. It does not include your keys or the RUT from “Your profile”. It holds up to 256 MB.',
	guardar: 'Save copy',
	recuperarTitulo: 'Restore a copy',
	recuperarAyuda:
		'Replaces everything in this Sísifo with what is in the copy. What you have now is kept in the “respaldos” folder, next to the database. The keys on this computer stay. First close Sísifo in your other windows and phones: they would keep showing the old listings.',
	recuperarAyudaTelefono:
		'Replaces everything on this phone with what is in the copy, and it cannot be undone: to keep what you have now, save a copy first. The keys on this phone stay.',
	archivo: 'Copy file (.zip)',
	recuperar: 'Restore',
	confirmar: 'Replace all the data in this Sísifo?',
	siRecuperar: 'Yes, replace',
	siElegir: 'Yes, choose the file',
	recuperando: 'Restoring…',
	sinElegir: 'No file was chosen: your data has not changed.',
	sinRecuperar: 'Could not restore the copy',
	donde: {
		titulo: 'Where Sísifo runs',
		telefono:
			"It now searches and keeps everything on this phone. You can also view your computer's Sísifo here.",
		computador:
			"You are viewing your computer's Sísifo. It can also run on this phone alone, with its own data.",
		cambiar: 'Change'
	}
};
