import { apilar } from './afiches.js';
import { recorrer } from './recorrido.js';
import { avisarTienda, ofrecerSistema } from './tiendas.js';

document.documentElement.classList.replace('sin-js', 'con-js');

ofrecerSistema(document.querySelector('.descarga'));
for (const b of document.querySelectorAll('.tienda'))
	b.addEventListener('click', () => avisarTienda(b));
let seMovio = false;
for (const tipo of ['wheel', 'touchmove', 'keydown', 'pointerdown'])
	addEventListener(tipo, () => (seMovio = true), { once: true, passive: true });

await recorrer(document.querySelector('.recorrido'));
apilar(document.querySelector('.recorrido'), [...document.querySelectorAll('.turno')]);
// Las escenas cambian el alto de la página: se vuelve al ancla, salvo que la persona ya se movió.
if (!seMovio) document.getElementById(location.hash.slice(1))?.scrollIntoView();
