<script lang="ts">
	import type { Snippet } from 'svelte';
	import { avisosCajon } from './avisosCajon.ts';
	import { seguirCampo } from './foco.ts';
	import { capaMientras } from './historial.svelte.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import VentanaControles from './VentanaControles.svelte';

	let {
		id,
		titulo,
		abierta,
		contenido = $bindable(null),
		pestanas,
		oncerrar,
		children
	}: {
		/** El título lleva `<id>-titulo`. */
		id: string;
		titulo: string;
		abierta: boolean;
		/** La parte que se desplaza. */
		contenido?: HTMLDivElement | null;
		/** Fijas bajo el título. */
		pestanas?: Snippet;
		oncerrar: () => void;
		/** Sigue montado al cerrar: conserva lo escrito sin guardar. */
		children: Snippet;
	} = $props();

	const avisos = avisosCajon();
	const escritorio = typeof window !== 'undefined' && window.__RADAR_ESCRITORIO__ === true;

	let dialogo: HTMLDialogElement | null = $state(null);
	const { comun } = $derived(textos());

	$effect(() => {
		if (!dialogo) return;
		if (abierta && !dialogo.open) dialogo.showModal();
		else if (!abierta && dialogo.open) dialogo.close();
	});

	capaMientras(
		() => abierta,
		() => dialogo?.close()
	);
</script>

<svelte:window onresize={() => seguirCampo(contenido)} />

<dialog bind:this={dialogo} class:escritorio aria-labelledby="{id}-titulo" onclose={oncerrar}>
	<div class="hoja">
		<header class="campo-cobalto">
			<!-- svelte-ignore a11y_autofocus -->
			<button
				type="button"
				class="btn btn-ghost btn-icon"
				aria-label={comun.volver}
				autofocus
				onclick={() => dialogo?.close()}
			>
				<svg
					width="18"
					height="18"
					viewBox="0 0 24 24"
					fill="none"
					stroke="currentColor"
					stroke-width="1.75"
					stroke-linecap="round"
					stroke-linejoin="round"
					aria-hidden="true"
				>
					<path d="M20 12H4" />
					<path d="m10 6-6 6 6 6" />
				</svg>
			</button>
			<h2 class="titular" id="{id}-titulo" tabindex="-1">{titulo}</h2>
		</header>
		{@render pestanas?.()}
		<div class="Ventana-contenido" bind:this={contenido}>
			{@render children()}
		</div>
	</div>
	{#if abierta}{@render avisos()}{/if}
	{#if escritorio}
		<VentanaControles fija />
	{/if}
</dialog>

<style>
	dialog {
		inset: 0;
		inline-size: 100dvw;
		block-size: 100dvh;
		max-inline-size: none;
		max-block-size: none;
		margin: 0;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--text);
		overflow: hidden;
		opacity: 0;
		transition:
			opacity var(--dur-2) ease,
			overlay var(--dur-2) allow-discrete,
			display var(--dur-2) allow-discrete;
	}

	dialog[open] {
		display: grid;
		place-items: center;
		opacity: 1;
	}

	dialog:modal {
		overscroll-behavior: contain;
	}

	dialog::backdrop {
		background: rgb(0 0 0 / 40%);
		-webkit-backdrop-filter: blur(6px);
		backdrop-filter: blur(6px);
		overflow: hidden;
		overscroll-behavior: contain;
		opacity: 0;
		transition:
			opacity var(--dur-2) ease,
			overlay var(--dur-2) allow-discrete,
			display var(--dur-2) allow-discrete;
	}

	dialog[open]::backdrop {
		opacity: 1;
	}

	@starting-style {
		dialog[open],
		dialog[open]::backdrop {
			opacity: 0;
		}
	}

	/* Alto fijo: al cambiar de pestaña la ventana no salta. Bajo ella caben los avisos. */
	.hoja {
		display: flex;
		flex-direction: column;
		inline-size: min(46rem, 100dvw - 3rem);
		block-size: min(46rem, 100dvh - 9rem);
		background: var(--surface);
		border: 1px solid var(--filete);
		border-radius: var(--radius);
		overflow: hidden;
	}

	dialog[open] .hoja {
		animation: desplegar var(--dur-3) var(--ease-out);
	}

	header {
		display: flex;
		flex: none;
		align-items: center;
		gap: 0.5rem;
		padding: 0.625rem 1.35rem 0.625rem 0.75rem;
	}

	h2 {
		min-inline-size: 0;
	}

	.Ventana-contenido {
		/* Sin esto, los textos `sr-only` alargan el diálogo y al enfocar se corre entero. */
		position: relative;
		display: flex;
		flex: 1;
		flex-direction: column;
		min-block-size: 0;
		border-block-start: 1px solid var(--border);
		overflow-y: auto;
		overscroll-behavior: contain;
		/* El campo enfocado no queda bajo el pie fijo. */
		scroll-padding-block: 1rem 5rem;
	}

	.Ventana-contenido :global(h3) {
		font-family: var(--font-titular);
		font-size: 1.5rem;
		font-synthesis: none;
		font-weight: 400;
		line-height: 1.1;
	}

	@media (max-width: 600px), (max-height: 499px) {
		dialog {
			/* Alto del pie: los avisos van encima. */
			--barra-inferior: 4rem;
		}

		/* Tapa todo el fondo: difuminarlo solo gastaría batería. */
		dialog::backdrop {
			-webkit-backdrop-filter: none;
			backdrop-filter: none;
		}

		.hoja {
			inline-size: 100%;
			block-size: 100%;
			border: 0;
			border-radius: 0;
		}

		header {
			padding-inline: 0.25rem 1rem;
		}

		.escritorio header {
			padding-block-start: 2.75rem;
		}

		/* Los botones de la ventana caen sobre la cabecera. */
		.escritorio :global(.ventana) {
			--text: var(--bg-light);
			--text-muted: var(--bg-light);
			--surface-subtle: var(--campo-cobalto-hondo);
		}
	}
</style>
