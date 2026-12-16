<script lang="ts">
	import { onMount } from 'svelte';
	import { prefersReducedMotion } from 'svelte/motion';

	interface Props {
		cima: HTMLElement | undefined;
		oculto?: boolean;
	}

	let { cima, oculto = false }: Props = $props();

	let boton: HTMLButtonElement | undefined = $state();
	let bajado = $state(false);

	onMount(() => {
		if (CSS.supports('container-type', 'scroll-state') || !cima) return;
		const observador = new IntersectionObserver(([entrada]) => {
			bajado = !entrada.isIntersecting;
		});
		observador.observe(cima);
		return () => observador.disconnect();
	});

	function pestanaActiva(): HTMLElement | null {
		return document.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]');
	}

	function subir(): void {
		window.scrollTo({ top: 0, behavior: prefersReducedMotion.current ? 'auto' : 'smooth' });
		pestanaActiva()?.focus({ preventScroll: true });
	}

	function alPerderFoco(e: FocusEvent): void {
		if (e.relatedTarget || !boton) return;
		requestAnimationFrame(() => {
			if (boton && getComputedStyle(boton).visibility === 'hidden') {
				pestanaActiva()?.focus({ preventScroll: true });
			}
		});
	}
</script>

<button
	type="button"
	class="subir"
	class:bajado
	class:oculto
	aria-label="Subir"
	bind:this={boton}
	onclick={subir}
	onfocusout={alPerderFoco}
>
	<svg viewBox="0 0 16 16" aria-hidden="true">
		<path d="M8 13V3.5M3.5 8 8 3.5 12.5 8" />
	</svg>
	<span class="subir-label" aria-hidden="true">Subir</span>
</button>

<style>
	:global(html) {
		container-type: scroll-state;
	}

	.subir {
		position: fixed;
		inset-block-end: max(1.25rem, env(safe-area-inset-bottom, 0px));
		inset-inline-end: max(1.25rem, env(safe-area-inset-right, 0px));
		z-index: 5;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 0.4rem;
		min-block-size: 2.75rem;
		padding: 0.55rem 1.1rem 0.55rem 0.9rem;
		background: var(--surface);
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-pill);
		color: var(--text);
		font-size: var(--text-sm);
		font-weight: 700;
		cursor: pointer;
		visibility: hidden;
		opacity: 0;
		transition:
			visibility var(--dur-2),
			opacity var(--dur-2) ease,
			background-color var(--dur-1) ease;
	}

	@media (prefers-reduced-motion: no-preference) {
		.subir {
			translate: 0 0.75rem;
			transition:
				visibility var(--dur-2),
				opacity var(--dur-2) ease,
				translate var(--dur-2) var(--ease-out),
				background-color var(--dur-1) ease,
				scale var(--dur-1) var(--ease-out);
		}

		.subir:active {
			scale: 0.97;
		}
	}

	.subir svg {
		inline-size: 1rem;
		block-size: 1rem;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.5;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.subir:hover {
		background: var(--surface-subtle);
	}

	.subir.bajado:not(.oculto) {
		visibility: visible;
		opacity: 1;
		translate: 0 0;
	}

	@container scroll-state(scrollable: top) {
		.subir:not(.oculto) {
			visibility: visible;
			opacity: 1;
			translate: 0 0;
		}
	}

	@media (max-width: 639px) {
		/* En móvil va abajo a la izquierda como botón circular para no tapar Ver aviso ni Descartar. */
		.subir {
			inset-block-end: max(1rem, env(safe-area-inset-bottom, 0px));
			inset-inline-start: max(1rem, env(safe-area-inset-left, 0px));
			inset-inline-end: auto;
			inline-size: 2.75rem;
			block-size: 2.75rem;
			padding: 0;
		}

		.subir-label {
			display: none;
		}
	}
</style>
