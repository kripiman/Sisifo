<script lang="ts">
	let { anda = false }: { anda?: boolean } = $props();
</script>

<!-- La ladera sale cortada a la derecha y abajo: esos lados van contra un borde. Estilos: assets/sisifo.css. -->
<div class="sisifo" class:anda aria-hidden="true">
	<div class="ladera trazo"></div>
	<div class="bola trazo"></div>
	<div class="sombra"></div>
	<div class="paso">
		<div class="tira trazo"></div>
		<div class="tira corbata"></div>
	</div>
</div>
