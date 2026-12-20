<script lang="ts">
	import { expoOut } from 'svelte/easing';
	import { prefersReducedMotion } from 'svelte/motion';
	import { fade, fly } from 'svelte/transition';
	import type { ListingStatus } from './api.ts';
	import { STATUS_LABELS } from './format.ts';

	let {
		runMessage,
		pendingUndo,
		undoing,
		oncerrar,
		ondeshacer
	}: {
		runMessage: string;
		pendingUndo: { nextStatus: ListingStatus } | null;
		undoing: boolean;
		oncerrar: () => void;
		ondeshacer: () => void;
	} = $props();

	const reduced = $derived(prefersReducedMotion.current);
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
					aria-label="Cerrar aviso"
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
				data-status={pendingUndo.nextStatus}
				in:fly={{ y: reduced ? 0 : 12, duration: reduced ? 0 : 180, easing: expoOut }}
				out:fade={{ duration: reduced ? 0 : 120 }}
			>
				<span class="undo-dot" aria-hidden="true"></span>
				<span class="undo-text">Movida a {STATUS_LABELS[pendingUndo.nextStatus]}</span>
				<span class="undo-sep" aria-hidden="true">·</span>
				<button
					type="button"
					class="undo-btn"
					disabled={undoing}
					aria-busy={undoing}
					onclick={ondeshacer}
				>
					{undoing ? 'Deshaciendo...' : 'Deshacer'}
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
		inset-block-end: max(1.25rem, env(safe-area-inset-bottom, 0px));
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

	.live-toast {
		pointer-events: auto;
		display: inline-flex;
		align-items: center;
		gap: 0.65rem;
		max-inline-size: min(34rem, 100%);
		padding: 0.45rem 0.55rem 0.45rem 0.9rem;
		background: var(--surface);
		border: 1px solid var(--border-strong);
		border-radius: var(--radius);
		color: var(--text);
		font-size: var(--text-xs);
		font-weight: 500;
	}

	.live-toast-text {
		min-inline-size: 0;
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
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		color: var(--text-muted);
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.live-toast-close:hover {
		border-color: var(--border-strong);
		color: var(--text);
		background: var(--surface-subtle);
	}

	.undo-strip {
		--undo-line: var(--line-nueva);
		pointer-events: auto;
		display: inline-flex;
		align-items: center;
		gap: 0.55rem;
		max-inline-size: min(26rem, 100%);
		padding: 0.45rem 0.65rem 0.45rem 0.9rem;
		background: var(--surface);
		border: 1px solid var(--border-strong);
		border-radius: var(--radius);
		color: var(--text);
		font-size: var(--text-sm);
	}

	.undo-strip[data-status='vista'] {
		--undo-line: var(--line-vista);
	}

	.undo-strip[data-status='postulada'] {
		--undo-line: var(--line-postulada);
	}

	.undo-strip[data-status='entrevista'] {
		--undo-line: var(--line-entrevista);
	}

	.undo-strip[data-status='oferta'] {
		--undo-line: var(--line-oferta);
	}

	.undo-strip[data-status='aceptada'] {
		--undo-line: var(--line-aceptada);
	}

	.undo-strip[data-status='descartada'] {
		--undo-line: var(--line-descartada);
	}

	.undo-strip[data-status='rechazada'] {
		--undo-line: var(--line-rechazada);
	}

	.undo-strip[data-status='cerrada'] {
		--undo-line: var(--line-cerrada);
	}

	.undo-dot {
		inline-size: 0.55rem;
		block-size: 0.55rem;
		border-radius: 50%;
		background: var(--undo-line);
		flex: none;
	}

	.undo-text {
		font-weight: 600;
		white-space: nowrap;
	}

	.undo-sep {
		color: var(--text-muted);
	}

	.undo-btn {
		padding: 0.3rem 0.85rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-pill);
		color: var(--text);
		font-size: var(--text-xs);
		font-weight: 700;
		cursor: pointer;
		white-space: nowrap;
		transition:
			border-color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.undo-btn:hover:not(:disabled) {
		border-color: var(--text);
		background: var(--bg);
	}

	.undo-btn:disabled {
		opacity: 0.55;
		cursor: wait;
	}

	.undo-kbd {
		font-family: var(--font-sans);
		font-size: 0.72rem;
		line-height: 1;
		padding: 0.22rem 0.4rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		color: var(--text-muted);
	}

	@media (max-width: 899px) {
		.undo-kbd {
			display: none;
		}
	}

	@media (pointer: coarse) {
		.undo-btn {
			min-block-size: 2.75rem;
		}

		.undo-kbd {
			display: none;
		}

		.live-toast-close {
			min-inline-size: 2.75rem;
			min-block-size: 2.75rem;
		}
	}
</style>
