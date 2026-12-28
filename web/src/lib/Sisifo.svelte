<script lang="ts">
	import { quietaAlSalir } from './laminas.ts';

	let {
		anda = false,
		llega = false
	}: {
		anda?: boolean;
		/** Da unos pasos al aparecer y se detiene. */
		llega?: boolean;
	} = $props();
</script>

<!-- La ladera sale cortada a la derecha y abajo: esos lados van contra un borde. Estilos: assets/sisifo.css. -->
<div class={['sisifo', { anda, llega, estreno: llega }]} aria-hidden="true" {@attach quietaAlSalir}>
	<div class="ladera trazo"></div>
	<div class="bola trazo"></div>
	<div class="sombra"></div>
	<div class="paso">
		<div class="tira trazo"></div>
		<div class="tira corbata"></div>
	</div>
</div>
