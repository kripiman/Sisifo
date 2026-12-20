<script lang="ts">
	import type { Listing } from './api.ts';
	import FichaPostulacion from './FichaPostulacion.svelte';

	interface Props {
		oferta: Listing;
		open: boolean;
		noteText: string;
		tieneRegistro: boolean;
		noteDirty: boolean;
		savingNote: boolean;
		savingStatus: boolean;
		noteFeedback: string | null;
		noteError: string | null;
		onNoteInput: () => void;
		onSaveNote: () => void;
		onPostulacionSaved: (
			datos: Pick<Listing, 'cv_version' | 'carta' | 'contacto' | 'entrevista_at'>
		) => void;
	}

	let {
		oferta,
		open = $bindable(),
		noteText = $bindable(),
		tieneRegistro,
		noteDirty,
		savingNote,
		savingStatus,
		noteFeedback,
		noteError,
		onNoteInput,
		onSaveNote,
		onPostulacionSaved
	}: Props = $props();

	function handleNoteKeydown(event: KeyboardEvent): void {
		if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
			event.preventDefault();
			onSaveNote();
		}
	}
</script>

<details class="bitacora" bind:open>
	<summary class="bitacora-summary">
		<span class="bitacora-title">
			<span>Bitácora y notas</span>
			{#if !open && tieneRegistro}
				<span class="bitacora-cue">Con datos</span>
			{/if}
		</span>
		<svg
			class="chevron"
			viewBox="0 0 16 16"
			fill="none"
			stroke="currentColor"
			stroke-width="1.5"
			stroke-linecap="round"
			stroke-linejoin="round"
			aria-hidden="true"
		>
			<path d="m4 6 4 4 4-4" />
		</svg>
	</summary>

	<div class="bitacora-body">
		<section class="bitacora-group" aria-labelledby="postulacion-titulo">
			<h3 id="postulacion-titulo" class="bitacora-heading">Postulación</h3>
			<FichaPostulacion {oferta} onSaved={onPostulacionSaved} />
		</section>

		<div class="note-box">
			<label for="drawer-note">Nota personal</label>
			<textarea
				id="drawer-note"
				rows="3"
				bind:value={noteText}
				placeholder="Comentarios sobre la oferta o el proceso…"
				oninput={onNoteInput}
				onkeydown={handleNoteKeydown}
			></textarea>
			<div class="note-actions">
				<button
					type="button"
					class="save-btn"
					disabled={savingNote || savingStatus || !noteDirty}
					aria-busy={savingNote}
					onclick={onSaveNote}
				>
					{savingNote ? 'Guardando...' : 'Guardar nota'}
				</button>
				{#if noteFeedback}
					<span class="save-ok" role="status">{noteFeedback}</span>
				{:else if noteError}
					<span class="note-error" role="alert">{noteError}</span>
				{/if}
			</div>
		</div>
	</div>
</details>

<style>
	.save-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 0.4rem;
		padding: 0.45rem 0.95rem;
		border-radius: var(--radius-pill);
		background: transparent;
		border: 1px solid var(--border-strong);
		color: var(--text);
		font-size: var(--text-sm);
		font-weight: 600;
		line-height: 1.2;
		cursor: pointer;
		white-space: nowrap;
		transition:
			background-color var(--dur-1) ease,
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			opacity var(--dur-1) ease;
	}

	.save-btn:hover:not(:disabled) {
		background: var(--surface-subtle);
		border-color: var(--text);
	}

	.save-btn:disabled {
		border-color: var(--border);
		color: var(--text-muted);
		opacity: 0.55;
		cursor: not-allowed;
	}

	.save-btn[aria-busy='true'] {
		cursor: wait;
	}

	.bitacora {
		border-top: 1px solid var(--border);
		padding-top: 0.75rem;
		min-width: 0;
	}

	.bitacora-summary {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		padding: 0.35rem 0;
		font-size: var(--text-md);
		font-weight: 700;
		color: var(--text);
		cursor: pointer;
		user-select: none;
		list-style: none;
		border-radius: var(--radius-sm);
		transition: color var(--dur-1) ease;
	}

	.bitacora-summary::-webkit-details-marker {
		display: none;
	}

	.bitacora-summary:hover {
		color: var(--accent);
	}

	.bitacora-title {
		display: inline-flex;
		align-items: baseline;
		gap: 0.55rem;
		min-width: 0;
	}

	.bitacora-cue {
		font-size: var(--text-xs);
		font-weight: 500;
		color: var(--text-muted);
	}

	.chevron {
		width: 1rem;
		height: 1rem;
		flex: none;
		color: var(--text-muted);
	}

	.bitacora[open] .chevron {
		rotate: 180deg;
	}

	.bitacora-body {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
		padding-top: 0.85rem;
		min-width: 0;
	}

	.bitacora-group {
		display: flex;
		flex-direction: column;
		gap: 0.65rem;
		min-width: 0;
	}

	.bitacora-heading {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 700;
		color: var(--text);
	}

	.note-box {
		display: flex;
		flex-direction: column;
		gap: 0.45rem;
		padding-top: 1rem;
		border-top: 1px solid var(--border);
		min-width: 0;
	}

	.note-box label {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
	}

	.note-box textarea {
		width: 100%;
		min-width: 0;
		resize: vertical;
		padding: 0.55rem 0.75rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-size: var(--text-sm);
		line-height: 1.5;
		color: var(--text);
		transition: border-color var(--dur-1) ease;
	}

	.note-box textarea::placeholder {
		color: var(--text-muted);
	}

	.note-box textarea:hover {
		border-color: var(--border-strong);
	}

	.note-box textarea:focus {
		border-color: var(--accent);
	}

	.note-actions {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 0.75rem;
		margin-top: 0.1rem;
	}

	.save-ok {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
	}

	.note-error {
		padding: 0.3rem 0.65rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}

	@media (prefers-reduced-motion: no-preference) {
		.save-btn:active:not(:disabled) {
			scale: 0.97;
		}

		.chevron {
			transition: rotate var(--dur-2) var(--ease-out);
		}
	}

	@media (pointer: coarse) {
		.save-btn,
		.bitacora-summary {
			min-block-size: 2.75rem;
		}
	}
</style>
