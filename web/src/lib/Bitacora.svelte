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
			id: number,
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
	<summary class="resumen">
		<span class="titulo">
			<span>Bitácora y notas</span>
			{#if !open && tieneRegistro}
				<span class="aviso">Con datos</span>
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

	<div class="cuerpo">
		<section class="grupo" aria-labelledby="postulacion-titulo">
			<h3 id="postulacion-titulo">Postulación</h3>
			<FichaPostulacion {oferta} onSaved={onPostulacionSaved} />
		</section>

		<div class="grupo">
			<label for="drawer-note">Nota personal</label>
			<textarea
				id="drawer-note"
				class="input"
				rows="3"
				bind:value={noteText}
				placeholder="Comentarios sobre la oferta o el proceso…"
				oninput={onNoteInput}
				onkeydown={handleNoteKeydown}></textarea>
			<div class="acciones">
				<button
					type="button"
					class="btn"
					class:btn-primary={noteDirty}
					class:btn-secondary={!noteDirty}
					disabled={savingNote || savingStatus || !noteDirty}
					aria-busy={savingNote}
					onclick={onSaveNote}
				>
					{savingNote ? 'Guardando…' : 'Guardar nota'}
				</button>
				{#if noteFeedback}
					<span class="ok" role="status">{noteFeedback}</span>
				{:else if noteError}
					<span class="fallo" role="alert">{noteError}</span>
				{/if}
			</div>
		</div>
	</div>
</details>

<style>
	.bitacora {
		min-width: 0;
		padding-block: 1rem;
		border-block-end: 1px solid var(--border);
	}

	.bitacora {
		interpolate-size: allow-keywords;
	}

	.bitacora::details-content {
		block-size: 0;
		overflow-y: clip;
		overflow-clip-margin: 0.25rem;
		transition:
			block-size var(--dur-3) var(--ease-out),
			content-visibility var(--dur-3) allow-discrete;
	}

	.bitacora[open]::details-content {
		block-size: auto;
	}

	.resumen {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text);
		cursor: pointer;
		user-select: none;
		list-style: none;
		border-radius: var(--radius-sm);
	}

	.resumen::-webkit-details-marker {
		display: none;
	}

	.titulo {
		display: inline-flex;
		align-items: baseline;
		gap: 0.5rem;
		min-width: 0;
	}

	.aviso {
		font-size: var(--text-xs);
		font-weight: 400;
		color: var(--text-muted);
	}

	.chevron {
		inline-size: 1rem;
		block-size: 1rem;
		flex: none;
		color: var(--text-muted);
		transition: rotate var(--dur-3) var(--ease-out);
	}

	.bitacora[open] .chevron {
		rotate: 180deg;
	}

	.cuerpo {
		display: flex;
		flex-direction: column;
		min-width: 0;
		margin-block-start: 1rem;
	}

	.grupo {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		min-width: 0;
	}

	.grupo + .grupo {
		margin-block-start: 1rem;
		padding-block-start: 1rem;
		border-block-start: 1px solid var(--border);
	}

	h3,
	label {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text);
	}

	textarea {
		min-width: 0;
		padding-block: 0.5rem;
		line-height: 1.5;
		resize: vertical;
	}

	.acciones {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 0.75rem;
	}

	.ok {
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.fallo {
		padding: 0.25rem 0.5rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}

	@media (pointer: coarse) {
		.resumen {
			min-block-size: 44px;
		}
	}
</style>
