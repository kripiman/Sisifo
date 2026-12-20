<script lang="ts">
	import type { Snippet } from 'svelte';
	import { prefersReducedMotion } from 'svelte/motion';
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

	let dialogEl: HTMLDialogElement | null = $state(null);
	let scrollerEl: HTMLDivElement | null = $state(null);
	let sheetEl: HTMLElement | null = $state(null);
	const escritorio = typeof window !== 'undefined' && window.__RADAR_ESCRITORIO__ === true;

	let phase: 'closed' | 'opening' | 'open' | 'closing' = 'closed';
	let returnFocusEl: HTMLElement | null = null;
	let closeTimer: ReturnType<typeof setTimeout> | null = null;

	function finishClose(): void {
		if (closeTimer) {
			clearTimeout(closeTimer);
			closeTimer = null;
		}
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

		if (closeTimer) {
			clearTimeout(closeTimer);
			closeTimer = null;
		}

		if (!dialog.open) {
			returnFocusEl =
				document.activeElement instanceof HTMLElement ? document.activeElement : null;
			phase = 'opening';
			dialog.showModal();
			sheetEl?.querySelector<HTMLElement>('[data-drawer-close]')?.focus({ preventScroll: true });

			scroller.scrollTo({ left: 0, behavior: 'instant' });
			if (prefersReducedMotion.current) {
				scroller.scrollTo({ left: scroller.scrollWidth, behavior: 'instant' });
				if (!CSS.supports('animation-timeline: scroll()')) {
					dialog.style.setProperty('--drawer-backdrop', '1');
				}
				phase = 'open';
				return;
			}

			await new Promise<void>((resolve) =>
				requestAnimationFrame(() => requestAnimationFrame(() => resolve()))
			);
			if (!dialog.open || phase !== 'opening') return;
			scroller.scrollTo({ left: scroller.scrollWidth, behavior: 'auto' });
		}
	}

	function requestClose(): void {
		const dialog = dialogEl;
		const scroller = scrollerEl;
		if (!dialog?.open || phase === 'closing' || phase === 'closed') return;

		phase = 'closing';
		if (!scroller || prefersReducedMotion.current) {
			scroller?.scrollTo({ left: 0, behavior: 'instant' });
			finishClose();
			return;
		}

		scroller.scrollTo({ left: 0, behavior: 'auto' });
		closeTimer = setTimeout(() => {
			if (phase === 'closing') finishClose();
		}, 380);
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
			if (closeTimer) clearTimeout(closeTimer);
			observer.disconnect();
			dialog.removeEventListener('click', onDialogClick);
			dialog.removeEventListener('cancel', onCancel);
			dialog.removeEventListener('close', onNativeClose);
			if (useScrollFallback) scroller.removeEventListener('scroll', onScroll);
		};
	});

	$effect(() => {
		if (clave === null) {
			if (dialogEl?.open) requestClose();
			return;
		}
		void openDrawer();
	});
</script>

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
