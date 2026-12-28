<script lang="ts" module>
	import medidas from './assets/laminas/medidas.json' with { type: 'json' };

	/** Lugar y movimiento de una capa, como los escribe contrib/marca/objetos.py. */
	interface Pieza {
		nombre: string;
		/** Cero en una imagen fija. */
		cuadros: number;
		x: number;
		y: number;
		ancho: number;
		alto: number;
		gesto?: string;
		desde?: number[];
		medio?: number[];
		giro?: number;
		escala?: number;
		eje?: number[];
		pasos?: number;
		dura?: number;
		tras?: number;
	}

	const imagenes = import.meta.glob<string>('./assets/laminas/*.webp', {
		eager: true,
		query: '?url',
		import: 'default'
	});

	/** Parte de la lámina que debe verse para que empiece a moverse. */
	const VISIBLE = 0.4;

	const con = (valor: number | undefined, unidad = '') =>
		valor === undefined ? undefined : `${valor}${unidad}`;
</script>

<script lang="ts">
	import { onMount, tick, untrack } from 'svelte';
	import { estrena, quietaAlSalir, yaVista, type NombreLamina } from './laminas.ts';

	/** Para cambiar de lámina hay que montarla de nuevo: si es su primera vez, se anima. */
	let {
		nombre,
		siempre = false
	}: {
		nombre: NombreLamina;
		/** Se anima cada vez que aparece. */
		siempre?: boolean;
	} = $props();

	let estreno = $state(untrack(() => siempre || !yaVista(nombre)));
	const { proporcion, piezas } = $derived(
		medidas[nombre] as { proporcion: number; piezas: Pieza[] }
	);
	// Las tiras son el movimiento: el último cuadro ya está en las piezas fijas.
	const visibles = $derived(piezas.filter((p) => p.cuadros === 0 || estreno));

	let raiz: HTMLDivElement;
	let lista = $state(false);

	onMount(() => {
		let montada = true;
		// Más abajo en un panel, espera a que la persona llegue: si no, se movería sin que nadie la vea.
		const vigia = new IntersectionObserver(
			async (entradas) => {
				if (!entradas.some((e) => e.intersectionRatio >= VISIBLE)) return;
				vigia.disconnect();
				await Promise.allSettled(Array.from(raiz.querySelectorAll('img'), (img) => img.decode()));
				if (!montada) return;
				lista = true;
				estrena(nombre);
				await tick();
				const movimientos = raiz.getAnimations({ subtree: true });
				await Promise.allSettled(movimientos.map((m) => m.finished));
				// Un panel que se esconde y vuelve empezaría de nuevo su animación.
				estreno = false;
			},
			{ threshold: VISIBLE }
		);
		vigia.observe(raiz);
		return () => {
			montada = false;
			vigia.disconnect();
		};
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
			class={['pieza', { tira: p.cuadros > 0 }]}
			data-pieza={p.nombre}
			data-gesto={p.gesto}
			style:--gesto={p.gesto}
			style:--cuadros={p.cuadros || undefined}
			style:--dx={con(p.desde?.[0], 'cqi')}
			style:--dy={con(p.desde?.[1], 'cqi')}
			style:--mx={con(p.medio?.[0], 'cqi')}
			style:--my={con(p.medio?.[1], 'cqi')}
			style:--giro={con(p.giro, 'deg')}
			style:--escala={p.escala}
			style:--pasos={p.pasos}
			style:--dura={con(p.dura, 'ms')}
			style:--tras={con(p.tras, 'ms')}
			style:transform-origin={p.eje && `${p.eje[0]}% ${p.eje[1]}%`}
			style:left="{p.x}%"
			style:top="{p.y}%"
			style:width="{p.ancho}%"
			style:height="{p.alto}%"
		>
			<img src={imagenes[`./assets/laminas/${nombre}-${p.nombre}.webp`]} alt="" />
		</div>
	{/each}
</div>
