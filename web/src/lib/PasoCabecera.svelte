<script lang="ts">
	import { PASOS, type Guia } from './guia.svelte.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import { estrena } from './laminas.ts';
	import Sisifo from './Sisifo.svelte';

	let { guia }: { guia: Guia } = $props();

	const t = $derived(textos().guia);
	const { paso } = $derived(guia);
	const llega = estrena('bienvenida');
</script>

<div class={['portada afiche campo-cobalto', { grabado: paso === 'datos' }]}>
	<div class="saludo">
		<p class="avance">{t.paso(guia.numero, PASOS.length)}</p>
		<div class="tramos" aria-hidden="true">
			{#each PASOS as tramo, i (tramo)}
				<span class:hecho={i < guia.numero}></span>
			{/each}
		</div>
		<h2 class="titular titular-grande" id="primeros-titulo" tabindex="-1">{t[paso].titulo}</h2>
		<p class="intro">{t[paso].intro}</p>
	</div>
	{#if paso === 'datos'}
		<Sisifo {llega} />
	{/if}
</div>

<style>
	.portada {
		display: grid;
		margin: -1.5rem -1.5rem 0;
		border-block-end: 1px solid var(--filete);
	}

	/* La ladera se apoya en el filete de abajo y sale por la derecha. */
	.grabado {
		grid-template-columns: minmax(0, 1fr) minmax(0, 1.35fr);
	}

	.saludo {
		display: flex;
		flex-direction: column;
		justify-content: center;
		gap: 0.75rem;
		padding: 1.5rem;
	}

	.grabado .saludo {
		padding-inline-end: 0;
	}

	/* Al tomar el foco se ve completa la banda, con el número del paso, bajo la barra superior. */
	h2 {
		outline: none;
		scroll-margin-block-start: calc(var(--topbar-h, 4rem) + 5rem);
	}

	.avance {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 500;
	}

	.tramos {
		display: flex;
		gap: 0.25rem;
		max-inline-size: 16rem;
	}

	.tramos span {
		flex: 1;
		block-size: 4px;
		border: 1px solid currentColor;
	}

	.tramos .hecho {
		background: currentColor;
	}

	.intro {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
	}

	@media (max-width: 639px) {
		.grabado {
			grid-template-columns: minmax(0, 1fr);
		}

		.grabado .saludo {
			padding: 1.5rem 1.5rem 0;
		}
	}
</style>
