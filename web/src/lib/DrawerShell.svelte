<script lang="ts">
	import type { Snippet } from 'svelte';
	import { cubicOut } from 'svelte/easing';
	import { avisosCajon } from './avisosCajon.ts';
	import { capaMientras } from './historial.svelte.ts';
	import { isEditableTarget } from './shortcuts.ts';
	import VentanaControles from './VentanaControles.svelte';

	let {
		clave,
		labelledby,
		label,
		onclose,
		children
	}: {
		/** Abre el drawer cuando deja de ser null y lo cierra al volver a null. */
		clave: number | null;
		labelledby?: string;
		label?: string;
		onclose: () => void;
		/** Recibe la función de cierre animado; el botón que lleva `data-drawer-close` toma el foco al abrir. */
		children: Snippet<[() => void]>;
	} = $props();

	const APERTURA_MS = 500;
	const CIERRE_MS = 380;

	let dialogEl: HTMLDialogElement | null = $state(null);
	let scrollerEl: HTMLDivElement | null = $state(null);
	let sheetEl: HTMLElement | null = $state(null);
	const avisos = avisosCajon();
	const escritorio = typeof window !== 'undefined' && window.__RADAR_ESCRITORIO__ === true;

	let phase: 'closed' | 'opening' | 'open' | 'closing' = 'closed';
	let returnFocusEl: HTMLElement | null = null;
	let cuadro = 0;

	function detener(): void {
		cancelAnimationFrame(cuadro);
		scrollerEl?.style.removeProperty('scroll-snap-type');
	}

	/**
	 * Lleva el scroll a `destino` en `duracion` ms: el scroll suave nativo no deja elegir la duración.
	 * No consulta `prefers-reduced-motion` a propósito: el panel se desliza siempre.
	 */
	function desplazar(
		scroller: HTMLElement,
		destino: number,
		duracion: number,
		alTerminar?: () => void
	): void {
		detener();
		const desde = scroller.scrollLeft;
		if (desde === destino) {
			alTerminar?.();
			return;
		}
		// El ajuste a los extremos saltaría al más cercano en cada cuadro.
		scroller.style.scrollSnapType = 'none';
		let inicio: number | null = null;
		const paso = (ahora: number): void => {
			inicio ??= ahora;
			const avance = Math.min(1, (ahora - inicio) / duracion);
			scroller.scrollLeft = desde + (destino - desde) * cubicOut(avance);
			if (avance < 1) {
				cuadro = requestAnimationFrame(paso);
				return;
			}
			detener();
			alTerminar?.();
		};
		cuadro = requestAnimationFrame(paso);
	}

	function finishClose(): void {
		detener();
		if (phase === 'closed') return;
		phase = 'closed';
		if (!CSS.supports('animation-timeline: scroll()')) {
			dialogEl?.style.setProperty('--drawer-backdrop', '0');
		}
		if (dialogEl?.open) dialogEl.close();
		const target = returnFocusEl;
		returnFocusEl = null;
		onclose();
		if (target && target.isConnected && document.activeElement === document.body) {
			target.focus();
		}
	}

	async function openDrawer(): Promise<void> {
		const dialog = dialogEl;
		const scroller = scrollerEl;
		if (!dialog || !scroller) return;

		if (!dialog.open) {
			returnFocusEl = document.activeElement instanceof HTMLElement ? document.activeElement : null;
			phase = 'opening';
			dialog.showModal();
			sheetEl?.querySelector<HTMLElement>('[data-drawer-close]')?.focus({ preventScroll: true });

			scroller.scrollTo({ left: 0, behavior: 'instant' });
			await new Promise<void>((resolve) =>
				requestAnimationFrame(() => requestAnimationFrame(() => resolve()))
			);
			if (!dialog.open || phase !== 'opening') return;
			desplazar(scroller, scroller.scrollWidth - scroller.clientWidth, APERTURA_MS);
		}
	}

	function requestClose(): void {
		const dialog = dialogEl;
		const scroller = scrollerEl;
		if (!dialog?.open || phase === 'closing' || phase === 'closed') return;

		phase = 'closing';
		if (!scroller) {
			finishClose();
			return;
		}
		desplazar(scroller, 0, CIERRE_MS, finishClose);
	}

	$effect(() => {
		const dialog = dialogEl;
		const scroller = scrollerEl;
		const sheet = sheetEl;
		if (!dialog || !scroller || !sheet) return;

		const visibleThreshold = Math.max(0.001, 1 / Math.max(window.innerWidth, 1));
		const observer = new IntersectionObserver(
			(entries) => {
				const entry = entries.at(-1);
				if (!entry || !dialog.open) return;
				// `open` lo pone el fin de la apertura: un scroll ajeno a mitad de ella (foco con Tab) deja
				// ver la hoja entera un instante y el cuadro siguiente parecería un cierre.
				if (entry.intersectionRatio >= 0.99) {
					phase = 'open';
				} else if (
					entry.intersectionRatio < visibleThreshold &&
					(phase === 'open' || phase === 'closing')
				) {
					finishClose();
				}
			},
			{ root: dialog, threshold: [visibleThreshold, 1] }
		);
		observer.observe(sheet);

		const onDialogClick = (event: MouseEvent) => {
			if (event.target instanceof Node && !sheet.contains(event.target)) {
				requestClose();
			}
		};

		const onCancel = (event: Event) => {
			if (event.cancelable) {
				event.preventDefault();
				requestClose();
			} else {
				finishClose();
			}
		};

		const onNativeClose = () => {
			if (phase !== 'closed') finishClose();
		};

		dialog.addEventListener('click', onDialogClick);
		dialog.addEventListener('cancel', onCancel);
		dialog.addEventListener('close', onNativeClose);

		const useScrollFallback = !CSS.supports('animation-timeline: scroll()');
		const onScroll = () => {
			const width = sheet.offsetWidth;
			const ratio = width > 0 ? Math.min(1, Math.max(0, scroller.scrollLeft / width)) : 0;
			dialog.style.setProperty('--drawer-backdrop', String(ratio));
		};
		if (useScrollFallback) {
			scroller.addEventListener('scroll', onScroll, { passive: true });
		}

		return () => {
			detener();
			observer.disconnect();
			dialog.removeEventListener('click', onDialogClick);
			dialog.removeEventListener('cancel', onCancel);
			dialog.removeEventListener('close', onNativeClose);
			if (useScrollFallback) scroller.removeEventListener('scroll', onScroll);
		};
	});

	/** Al salir el teclado la vista encoge y el campo que se escribe puede quedar fuera. */
	function seguirCampo(): void {
		const campo = document.activeElement;
		if (campo && isEditableTarget(campo) && sheetEl?.contains(campo)) {
			campo.scrollIntoView({ block: 'nearest' });
		}
	}

	capaMientras(() => clave !== null, requestClose);

	$effect(() => {
		if (clave === null) {
			if (dialogEl?.open) requestClose();
			return;
		}
		void openDrawer();
	});
</script>

<svelte:window onresize={seguirCampo} />

<dialog
	class="Drawer"
	class:escritorio
	bind:this={dialogEl}
	aria-labelledby={labelledby}
	aria-label={label}
>
	<div class="Drawer-scroller" bind:this={scrollerEl}>
		<section class="Drawer-sheet" bind:this={sheetEl}>
			{@render children(requestClose)}
			{#if clave !== null}{@render avisos()}{/if}
		</section>
	</div>
	{#if escritorio}
		<VentanaControles fija />
	{/if}
</dialog>

<style>
	.Drawer:modal {
		overscroll-behavior: contain;
	}

	/* Alto del pie de los paneles: los avisos van encima. */
	.Drawer {
		--barra-inferior: 4rem;
	}

	.Drawer-sheet > :global(.bottom-notices) {
		inset-inline: auto 0;
		inline-size: var(--drawer-width);
		padding-inline: 1rem;
	}

	.Drawer::backdrop {
		overflow: hidden;
		overscroll-behavior: contain;
	}

	@media (max-width: 600px) {
		.Drawer-sheet {
			grid-template-rows: auto 1fr auto;
		}
	}
</style>
