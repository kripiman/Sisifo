import { expect, test } from 'vitest';
import { pesoLegible, tipoDocumento, urlDocumento } from './documentos.ts';

test('urlDocumento es absoluta y escapa el nombre', () => {
	const doc = { oferta_id: 7, nombre: 'cv a.pdf', bytes: 1 };
	expect(urlDocumento(doc, 'https://pc.tailnet.ts.net')).toBe(
		'https://pc.tailnet.ts.net/api/listings/7/documentos/cv%20a.pdf'
	);
});

test('tipoDocumento distingue CV, carta y formato', () => {
	expect(tipoDocumento('001-acme-cv.pdf')).toBe('CV PDF');
	expect(tipoDocumento('001-acme-cover.docx')).toBe('Carta Word');
});

test('pesoLegible', () => {
	expect(pesoLegible(10)).toBe('1 KB');
	expect(pesoLegible(61_000)).toBe('60 KB');
	expect(pesoLegible(1_600_000)).toBe('1,5 MB');
});
