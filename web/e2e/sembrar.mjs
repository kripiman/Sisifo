// Agrega ofertas ficticias a una base que radar ya creó. Uso: node sembrar.mjs <radar.db>
import { DatabaseSync } from 'node:sqlite';

const OFERTAS = ['Técnico de prueba uno', 'Técnico de prueba dos'];
// En `vista`: guardar ajustes vuelve a filtrar las `nueva` y las sacaría de Filtradas.
const FILTRADAS = ['Soporte de prueba filtrado', 'Geomensor de prueba filtrado'];
// «ç» y «ã»: el servidor las conserva en la clave de la empresa.
const EMPRESAS = { 'Técnico de prueba dos': 'Conceição Serviços' };

const db = new DatabaseSync(process.argv[2]);
const insertar = db.prepare(`
	INSERT INTO listings (source, source_job_id, url, is_original, title, company, city, modality,
		salary_kind, description, requirements, matched_keywords, filtered, filter_reason, status, origin,
		group_key, first_seen, last_seen, raw_json)
	VALUES ('getonboard', ?, ?, 1, ?, ?, 'Antofagasta', 'presencial',
		'desconocido', 'Aviso ficticio para las pruebas.', '{}', '[]', ?, ?, ?, 'manual',
		?, ?, ?, '{}')
`);
const ahora = new Date().toISOString();
for (const [i, titulo] of [...OFERTAS, ...FILTRADAS].entries()) {
	const id = `e2e-${i}`;
	const veredicto =
		i < OFERTAS.length ? [0, null, 'nueva'] : [1, 'fuera de zona: Santiago', 'vista'];
	const empresa = EMPRESAS[titulo] ?? 'Empresa Ficticia';
	insertar.run(id, `https://example.com/${id}`, titulo, empresa, ...veredicto, id, ahora, ahora);
}
db.close();
