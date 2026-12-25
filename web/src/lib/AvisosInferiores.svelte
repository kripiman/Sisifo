<script lang="ts">
	import { expoOut } from 'svelte/easing';
	import { prefersReducedMotion } from 'svelte/motion';
	import { fade, fly } from 'svelte/transition';
	import type { ListingStatus } from './api.ts';
	import { textoDescarte, type Descarte } from './descarte.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	let {
		runMessage,
		pendingUndo,
		undoing,
		oncerrar,
		ondeshacer,
		onpausar,
		onreanudar
	}: {
		runMessage: string;
		pendingUndo: { nextStatus: ListingStatus; descarte?: Descarte } | null;
		undoing: boolean;
		oncerrar: () => void;
		ondeshacer: () => void;
		/** Con el foco o el puntero encima, el aviso de Deshacer no se va. */
		onpausar: () => void;
		onreanudar: () => void;
	} = $props();

	const sujeto = { foco: false, raton: false };

	function sujetar(con: keyof typeof sujeto, valor: boolean): void {
		sujeto[con] = valor;
		if (sujeto.foco || sujeto.raton) onpausar();
		else onreanudar();
	}

	// Al dedo no se lo espera: tras tocar no hay otro evento que diga que se fue.
	const conRaton = (valor: boolean) => (e: PointerEvent) => {
		if (e.pointerType === 'mouse') sujetar('raton', valor);
	};

	/** Un aviso que se desmonta, como el del detalle al cerrarse, no avisa que lo soltaron. */
	function alDesmontar(): () => void {
		return () => {
			sujeto.foco = sujeto.raton = false;
			onreanudar();
		};
	}

	const reduced = $derived(prefersReducedMotion.current);

	function textoDeshacer(estado: ListingStatus, descarte?: Descarte): string {
		const descartada = textoDescarte(estado, descarte);
		if (descartada) return descartada;
		if (estado === 'nueva') return 'Devuelta a Nuevas';
		return `Marcada como ${textos().comun.estados[estado].toLowerCase()}`;
	}
</script>

<div class="bottom-notices">
	<div class="status-region" role="status" aria-live="polite" aria-atomic="true">
		{#if runMessage}
			<div
				class="live-toast"
				in:fly={{ y: reduced ? 0 : 10, duration: reduced ? 0 : 160 }}
				out:fade={{ duration: reduced ? 0 : 120 }}
			>
				<span class="live-toast-text">{runMessage}</span>
				<button
					type="button"
					class="live-toast-close"
					aria-label="Cerrar mensaje"
					onclick={oncerrar}
				>
					<svg
						width="14"
						height="14"
						viewBox="0 0 24 24"
						fill="none"
						stroke="currentColor"
						stroke-width="1.75"
						stroke-linecap="round"
						stroke-linejoin="round"
						aria-hidden="true"
					>
						<path d="M18 6 6 18" />
						<path d="m6 6 12 12" />
					</svg>
				</button>
			</div>
		{/if}
	</div>
	<div class="undo-region" role="status" aria-live="polite" aria-atomic="true">
		{#if pendingUndo}
			<div
				class="undo-strip"
				role="group"
				onpointerenter={conRaton(true)}
				onpointerleave={conRaton(false)}
				onfocusin={() => sujetar('foco', true)}
				onfocusout={() => sujetar('foco', false)}
				{@attach alDesmontar}
				in:fly={{ y: reduced ? 0 : 12, duration: reduced ? 0 : 180, easing: expoOut }}
				out:fade={{ duration: reduced ? 0 : 120 }}
			>
				<span class="undo-text">{textoDeshacer(pendingUndo.nextStatus, pendingUndo.descarte)}</span>
				<button
					type="button"
					class="undo-btn"
					disabled={undoing}
					aria-busy={undoing}
					onclick={ondeshacer}
				>
					{undoing ? 'Deshaciendo…' : 'Deshacer'}
				</button>
				<kbd class="undo-kbd" aria-hidden="true">u</kbd>
			</div>
		{/if}
	</div>
</div>

<style>
	@media (prefers-reduced-motion: no-preference) {
		.undo-btn:active:not(:disabled),
		.live-toast-close:active {
			scale: 0.97;
		}
	}

	.bottom-notices {
		position: fixed;
		inset-block-end: calc(
			max(1.25rem, env(safe-area-inset-bottom, 0px)) + var(--barra-inferior, 0px)
		);
		inset-inline: 1rem;
		z-index: 8;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.5rem;
		pointer-events: none;
	}

	.status-region,
	.undo-region {
		display: flex;
		justify-content: center;
		inline-size: 100%;
		pointer-events: none;
	}

	.live-toast,
	.undo-strip {
		--toast-h: 40px;
		pointer-events: auto;
		display: inline-flex;
		align-items: center;
		gap: 0.75rem;
		min-block-size: var(--toast-h);
		padding-inline: 0.75rem 0.5rem;
		background: var(--text);
		color: var(--bg);
		border-radius: var(--radius);
		font-size: var(--text-sm);
		line-height: 1.3;
		box-shadow: 0 4px 12px oklch(0% 0 0 / 0.25);
	}

	.live-toast {
		max-inline-size: min(34rem, 100%);
	}

	.undo-strip {
		max-inline-size: min(26rem, 100%);
	}

	.live-toast-text {
		min-inline-size: 0;
		padding-block: 0.375rem;
		overflow-wrap: anywhere;
	}

	.live-toast-close {
		display: inline-grid;
		place-items: center;
		inline-size: 1.75rem;
		block-size: 1.75rem;
		padding: 0;
		flex: none;
		background: transparent;
		border: 0;
		border-radius: var(--radius-sm);
		color: inherit;
		opacity: 0.75;
		cursor: pointer;
		transition:
			opacity var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.live-toast-close:hover {
		opacity: 1;
		background: color-mix(in oklch, var(--bg) 18%, transparent);
	}

	.live-toast :focus-visible,
	.undo-strip :focus-visible {
		outline-color: var(--accent-soft);
	}

	.undo-text {
		white-space: nowrap;
	}

	.undo-btn {
		padding: 0.25rem 0.5rem;
		background: none;
		border: 0;
		border-radius: var(--radius-sm);
		color: var(--accent-soft);
		font-size: var(--text-sm);
		font-weight: 600;
		cursor: pointer;
		white-space: nowrap;
		transition: background-color var(--dur-1) ease;
	}

	.undo-btn:hover:not(:disabled) {
		background: color-mix(in oklch, var(--bg) 18%, transparent);
	}

	.undo-btn:disabled {
		opacity: 0.6;
		cursor: wait;
	}

	.undo-kbd {
		font-family: var(--font-sans);
		font-size: var(--text-xs);
		line-height: 1;
		padding: 0.1875rem 0.375rem;
		border: 1px solid color-mix(in oklch, var(--bg) 40%, transparent);
		border-radius: var(--radius-xs);
		color: color-mix(in oklch, var(--bg) 75%, var(--text));
	}

	@media (max-width: 899px) {
		.undo-kbd {
			display: none;
		}
	}

	@media (pointer: coarse) {
		.live-toast,
		.undo-strip {
			--toast-h: 48px;
		}

		.undo-btn {
			align-self: stretch;
			padding-inline: 0.75rem;
		}

		.undo-kbd {
			display: none;
		}

		.live-toast-close {
			inline-size: 44px;
			block-size: 44px;
		}
	}
</style>
