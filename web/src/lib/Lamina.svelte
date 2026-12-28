<script lang="ts" module>
	import medidas from './assets/laminas/medidas.json' with { type: 'json' };

	const imagenes = import.meta.glob<string>('./assets/laminas/*.webp', {
		eager: true,
		query: '?url',
		import: 'default'
	});
</script>

<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { estrena, quietaAlSalir, type NombreLamina } from './laminas.ts';

	/** Para cambiar de lámina hay que montarla de nuevo: si es su primera vez, se anima. */
	let { nombre }: { nombre: NombreLamina } = $props();

	const estreno = untrack(() => estrena(nombre));
	const { proporcion, piezas } = $derived(medidas[nombre]);
	// Las tiras son el movimiento: el último cuadro ya está en las piezas fijas.
	const visibles = $derived(piezas.filter((p) => p.cuadros === 1 || estreno));

	let raiz: HTMLDivElement;
	let lista = $state(false);

	onMount(async () => {
		await Promise.allSettled(Array.from(raiz.querySelectorAll('img'), (img) => img.decode()));
		lista = true;
	});
</script>

<!-- Estilos y movimiento: assets/laminas.css. -->
<div
	class={['lamina', { estreno, lista }]}
	data-lamina={nombre}
	style:--proporcion={proporcion}
	aria-hidden="true"
	bind:this={raiz}
	{@attach quietaAlSalir}
>
	{#each visibles as p (p.nombre)}
		<div
			class={['pieza', { tira: p.cuadros > 1 }]}
			data-pieza={p.nombre}
			style:--cuadros={p.cuadros}
			style:left="{p.x}%"
			style:top="{p.y}%"
			style:width="{p.ancho}%"
			style:height="{p.alto}%"
		>
			<img src={imagenes[`./assets/laminas/${nombre}-${p.nombre}.webp`]} alt="" />
		</div>
	{/each}
</div>
