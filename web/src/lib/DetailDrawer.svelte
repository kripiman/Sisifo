<script lang="ts">
	import { untrack } from 'svelte';
	import { MediaQuery } from 'svelte/reactivity';
	import {
		fetchListingDetail,
		updateListingNote,
		updateListingStatus,
		type Listing,
		type ListingStatus,
		type OtherSource,
		type PostulacionEmpresa
	} from './api.ts';
	import { abrirExterno } from './externo.ts';
	import { formatAbsoluteDate, formatOrigin, formatRelativeDate, formatSource } from './format.ts';
	import FichaPostulacion from './FichaPostulacion.svelte';
	import ListaEmpresa from './ListaEmpresa.svelte';
	import DetalleMeta from './DetalleMeta.svelte';
	import DrawerShell from './DrawerShell.svelte';
	import StationLine from './StationLine.svelte';

	interface Props {
		listingId: number | null;
		preview: Listing | null;
		onClose: () => void;
		onStatusUpdated: (id: number, status: ListingStatus, notes: string) => void;
		onOpenOther: (id: number) => void;
		onEmpresaChanged: () => void;
		onPostulacionSaved: () => void;
	}

	let {
		listingId,
		preview,
		onClose,
		onStatusUpdated,
		onOpenOther,
		onEmpresaChanged,
		onPostulacionSaved
	}: Props = $props();

	const isMobile = new MediaQuery('(max-width: 600px)', false);

	let detail = $state<Listing | null>(null);
	let otherSources = $state<OtherSource[]>([]);
	let postulacionesEmpresa = $state<PostulacionEmpresa[]>([]);
	let loading = $state(false);
	let errorMsg = $state<string | null>(null);

	const ESTADOS_BITACORA_ABIERTA: readonly ListingStatus[] = [
		'postulada',
		'entrevista',
		'oferta',
		'aceptada',
		'rechazada'
	];

	let status = $state<ListingStatus>('nueva');
	let noteText = $state('');
	let savedNote = $state('');
	let savingStatus = $state(false);
	let savingNote = $state(false);
	let noteFeedback = $state<string | null>(null);
	let noteError = $state<string | null>(null);
	let bitacoraOpen = $state(false);

	const oferta = $derived(detail ?? preview);
	const noteDirty = $derived(noteText.trim() !== savedNote);
	const bitacoraPorDefecto = $derived(ESTADOS_BITACORA_ABIERTA.includes(status));
	const tieneRegistroBitacora = $derived(
		Boolean(
			savedNote ||
				oferta?.cv_version ||
				oferta?.contacto ||
				oferta?.entrevista_at ||
				oferta?.carta
		)
	);
	let empresaListable = $state(false);

	$effect(() => {
		const id = listingId;
		if (id === null) return;

		detail = null;
		otherSources = [];
		postulacionesEmpresa = [];
		empresaListable = false;
		errorMsg = null;
		noteFeedback = null;
		noteError = null;
		const initialPreview = untrack(() => preview);
		if (initialPreview && initialPreview.id === id) {
			status = initialPreview.status;
			noteText = initialPreview.notes ?? '';
			savedNote = (initialPreview.notes ?? '').trim();
		} else {
			status = 'nueva';
			noteText = '';
			savedNote = '';
		}

		const controller = new AbortController();
		loading = true;
		fetchListingDetail(id, controller.signal)
			.then((res) => {
				detail = res.oferta;
				otherSources = res.otras_fuentes;
				postulacionesEmpresa = res.postulaciones_empresa;
				empresaListable = res.empresa_listable;
				status = res.oferta.status;
				noteText = res.oferta.notes ?? '';
				savedNote = (res.oferta.notes ?? '').trim();
			})
			.catch((err: unknown) => {
				if (err instanceof DOMException && err.name === 'AbortError') return;
				errorMsg = err instanceof Error ? err.message : 'Error al cargar la oferta';
			})
			.finally(() => {
				loading = false;
			});

		return () => controller.abort();
	});

	// Expande al cambiar de oferta o al pasar a postulada o posterior; no interfiere con el toggle manual.
	$effect(() => {
		void listingId;
		bitacoraOpen = bitacoraPorDefecto;
	});

	async function persist(nextStatus: ListingStatus): Promise<void> {
		if (!oferta) return;
		savingStatus = true;
		errorMsg = null;
		try {
			// La nota va primero: si falla, el estado queda sin cambiar.
			let notes = savedNote;
			if (noteText.trim() !== savedNote) {
				await updateListingNote(oferta.id, noteText);
				notes = noteText.trim();
				noteText = notes;
				savedNote = notes;
				noteFeedback = 'Guardado';
				noteError = null;
			}
			await updateListingStatus(oferta.id, nextStatus);
			status = nextStatus;
			if (detail) {
				detail = { ...detail, status: nextStatus, notes };
			}
			onStatusUpdated(oferta.id, nextStatus, notes);
		} catch (err: unknown) {
			errorMsg = err instanceof Error ? err.message : 'No se pudo guardar el estado';
		} finally {
			savingStatus = false;
		}
	}

	async function persistNote(): Promise<void> {
		if (!oferta || !noteDirty || savingNote || savingStatus) return;
		savingNote = true;
		noteError = null;
		noteFeedback = null;
		try {
			await updateListingNote(oferta.id, noteText);
			const saved = noteText.trim();
			noteText = saved;
			savedNote = saved;
			if (detail) {
				detail = { ...detail, notes: saved };
			}
			onStatusUpdated(oferta.id, status, saved);
			noteFeedback = 'Guardado';
		} catch (err: unknown) {
			noteError = err instanceof Error ? err.message : 'No se pudo guardar la nota';
		} finally {
			savingNote = false;
		}
	}

	function handlePostulacionSaved(
		datos: Pick<Listing, 'cv_version' | 'carta' | 'contacto' | 'entrevista_at'>
	): void {
		if (detail) detail = { ...detail, ...datos };
		onPostulacionSaved();
	}

	function handleNoteInput(): void {
		noteFeedback = null;
		noteError = null;
	}

	function handleNoteKeydown(event: KeyboardEvent): void {
		if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
			event.preventDefault();
			void persistNote();
		}
	}
</script>

<DrawerShell
	clave={listingId}
	labelledby={oferta ? 'drawer-title' : undefined}
	label={oferta ? undefined : 'Detalle de la oferta'}
	onclose={onClose}
>
	{#snippet children(requestClose)}
			<header class="sheet-header">
				{#if !isMobile.current}
					<div class="header-top">
						<button
							type="button"
							class="close-btn"
							data-drawer-close
							onclick={requestClose}
						>
							<svg
								width="18"
								height="18"
								viewBox="0 0 24 24"
								fill="none"
								stroke="currentColor"
								stroke-width="1.5"
								stroke-linecap="round"
								stroke-linejoin="round"
								aria-hidden="true"
							>
								<path d="M18 6 6 18" />
								<path d="m6 6 12 12" />
							</svg>
							<span class="sr-only">Cerrar</span>
						</button>
						{#if oferta}
							<a
								class="ext-btn"
								href={oferta.url}
								target="_blank"
								rel="noopener noreferrer"
								onclick={(e) => abrirExterno(e, oferta.url)}
							>
								<span>Ver aviso</span>
								<svg
									width="15"
									height="15"
									viewBox="0 0 24 24"
									fill="none"
									stroke="currentColor"
									stroke-width="1.5"
									stroke-linecap="round"
									stroke-linejoin="round"
									aria-hidden="true"
								>
									<path d="M15 3h6v6" />
									<path d="M10 14 21 3" />
									<path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
								</svg>
							</a>
						{/if}
					</div>
				{/if}
				{#if oferta}
					<h2 id="drawer-title" class="sheet-title">{oferta.title}</h2>
					{#if oferta.company}
						<p class="sheet-sub">{oferta.company}</p>
					{/if}
				{/if}
			</header>

			<div class="sheet-body">
				{#if errorMsg}
					<div class="drawer-error" role="alert">{errorMsg}</div>
				{/if}

				{#if oferta}
					<DetalleMeta
						{oferta}
						{postulacionesEmpresa}
						{otherSources}
						{loading}
						{onOpenOther}
					>
						{#snippet estaciones()}
								<StationLine
									{status}
									busy={savingStatus || savingNote}
									size="lg"
									terminales={['descartada', 'rechazada', 'cerrada']}
									onChange={(next) => void persist(next)}
								/>
						{/snippet}
					</DetalleMeta>

					<details class="bitacora" bind:open={bitacoraOpen}>
						<summary class="bitacora-summary">
							<span class="bitacora-title">
								<span>Bitácora y notas</span>
								{#if !bitacoraOpen && tieneRegistroBitacora}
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
								<FichaPostulacion {oferta} onSaved={handlePostulacionSaved} />
							</section>

							<div class="note-box">
								<label for="drawer-note">Nota personal</label>
								<textarea
									id="drawer-note"
									rows="3"
									bind:value={noteText}
									placeholder="Comentarios sobre la oferta o el proceso…"
									oninput={handleNoteInput}
									onkeydown={handleNoteKeydown}
								></textarea>
								<div class="note-actions">
									<button
										type="button"
										class="save-btn"
										disabled={savingNote || savingStatus || !noteDirty}
										aria-busy={savingNote}
										onclick={persistNote}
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

					<footer class="sheet-footer">
						<dl class="meta-footer">
							<div>
								<dt>Fuente</dt>
								<dd>
									{formatSource(oferta.source)}{oferta.is_original ? ' (original)' : ''}
								</dd>
							</div>
							<div>
								<dt>Origen</dt>
								<dd>{formatOrigin(oferta.origin)}</dd>
							</div>
							{#if oferta.posted_at}
								<div>
									<dt>Publicada</dt>
									<dd class="num" title={formatAbsoluteDate(oferta.posted_at)}>
										{formatRelativeDate(oferta.posted_at)} ({formatAbsoluteDate(oferta.posted_at)})
									</dd>
								</div>
							{/if}
							{#if oferta.expires_at}
								<div>
									<dt>Vence</dt>
									<dd class="num">{formatAbsoluteDate(oferta.expires_at)}</dd>
								</div>
							{/if}
							{#if oferta.applied_at}
								<div>
									<dt>Postulada</dt>
									<dd class="num">{formatAbsoluteDate(oferta.applied_at)}</dd>
								</div>
							{/if}
							{#if oferta.first_seen}
								<div>
									<dt>Detectada</dt>
									<dd class="num">{formatAbsoluteDate(oferta.first_seen)}</dd>
								</div>
							{/if}
							{#if oferta.last_seen}
								<div>
									<dt>Última vista</dt>
									<dd class="num">{formatAbsoluteDate(oferta.last_seen)}</dd>
								</div>
							{/if}
							{#if oferta.matched_keywords.length > 0}
								<div class="meta-wide">
									<dt>Palabras clave</dt>
									<dd>{oferta.matched_keywords.join(', ')}</dd>
								</div>
							{/if}
						</dl>

						{#if empresaListable && oferta.company}
							<section class="footer-empresa" aria-labelledby="empresa-titulo">
								<h3 id="empresa-titulo">Empresa</h3>
								<ListaEmpresa empresa={oferta.company} onChanged={onEmpresaChanged} />
							</section>
						{/if}
					</footer>
				{:else if loading}
					<p class="muted">Cargando oferta...</p>
				{/if}
			</div>

			{#if isMobile.current}
				<div class="sheet-mobile-bar">
					<button
						type="button"
						class="mobile-close-btn"
						data-drawer-close
						onclick={requestClose}
					>
						<svg
							width="16"
							height="16"
							viewBox="0 0 24 24"
							fill="none"
							stroke="currentColor"
							stroke-width="1.5"
							stroke-linecap="round"
							stroke-linejoin="round"
							aria-hidden="true"
						>
							<path d="M18 6 6 18" />
							<path d="m6 6 12 12" />
						</svg>
						<span>Cerrar</span>
					</button>
					{#if oferta}
						<a
							class="ext-btn"
							href={oferta.url}
							target="_blank"
							rel="noopener noreferrer"
							onclick={(e) => abrirExterno(e, oferta.url)}
						>
							<span>Ver aviso</span>
							<svg
								width="15"
								height="15"
								viewBox="0 0 24 24"
								fill="none"
								stroke="currentColor"
								stroke-width="1.5"
								stroke-linecap="round"
								stroke-linejoin="round"
								aria-hidden="true"
							>
								<path d="M15 3h6v6" />
								<path d="M10 14 21 3" />
								<path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
							</svg>
						</a>
					{/if}
				</div>
			{/if}
	{/snippet}
</DrawerShell>

<style>
	:global(.Drawer.escritorio) .sheet-header {
		padding-block-start: 2.75rem;
	}

	.sheet-header {
		position: sticky;
		top: 0;
		z-index: 2;
		background: var(--surface);
		border-bottom: 1px solid var(--border);
		padding: 1rem 1.35rem 1.05rem;
		display: flex;
		flex-direction: column;
		gap: 0.45rem;
	}

	.header-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
	}

	.close-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		inline-size: 2.25rem;
		block-size: 2.25rem;
		padding: 0;
		border-radius: var(--radius-pill);
		background: transparent;
		border: 1px solid var(--border);
		color: var(--text);
		cursor: pointer;
		transition:
			background-color var(--dur-1) ease,
			border-color var(--dur-1) ease,
			color var(--dur-1) ease;
	}

	.close-btn:hover {
		background: var(--surface-subtle);
		border-color: var(--border-strong);
	}

	.ext-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 0.4rem;
		padding: 0.45rem 0.95rem;
		border-radius: var(--radius-pill);
		background: var(--action-bg);
		border: 1px solid transparent;
		color: var(--action-fg);
		font-size: var(--text-sm);
		font-weight: 700;
		line-height: 1.2;
		cursor: pointer;
		text-decoration: none;
		white-space: nowrap;
		transition:
			background-color var(--dur-1) ease,
			opacity var(--dur-1) ease;
	}

	.ext-btn:hover {
		background: color-mix(in oklch, var(--action-bg) 88%, var(--surface));
	}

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

	.sheet-title {
		margin: 0.35rem 0 0;
		font-size: var(--text-xl);
		line-height: 1.2;
		font-weight: 750;
		color: var(--text);
		overflow-wrap: break-word;
	}

	.sheet-sub {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-muted);
		overflow-wrap: anywhere;
	}

	.sheet-body {
		padding: 1.15rem 1.35rem 2.25rem;
		display: flex;
		flex-direction: column;
		gap: 1.5rem;
		min-width: 0;
	}

	@media (prefers-reduced-motion: no-preference) {
		:global(.Drawer[open]) .sheet-body {
			opacity: 1;
			translate: 0 0;
			transition:
				opacity var(--dur-2) var(--ease-out),
				translate var(--dur-2) var(--ease-out);
		}

		@starting-style {
			:global(.Drawer[open]) .sheet-body {
				opacity: 0;
				translate: 0 8px;
			}
		}

		.close-btn:active,
		.mobile-close-btn:active,
		.ext-btn:active,
		.save-btn:active:not(:disabled) {
			scale: 0.97;
		}

		.chevron {
			transition: rotate var(--dur-2) var(--ease-out);
		}
	}

	.drawer-error {
		padding: 0.65rem 0.85rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		color: var(--risk-fg);
		font-size: var(--text-sm);
	}

	.meta-footer dt {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
		margin-bottom: 0.15rem;
	}

	.meta-footer dd {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text);
		overflow-wrap: anywhere;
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

	.sheet-footer {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
		padding-top: 1.25rem;
		border-top: 1px solid var(--border);
		min-width: 0;
	}

	.meta-footer {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr));
		gap: 0.75rem 1.25rem;
		margin: 0;
		min-width: 0;
	}

	.meta-footer > div {
		min-width: 0;
	}

	.meta-wide {
		grid-column: 1 / -1;
	}

	.footer-empresa {
		display: flex;
		flex-direction: column;
		gap: 0.55rem;
		padding-top: 1rem;
		border-top: 1px solid var(--border);
		min-width: 0;
	}

	.footer-empresa h3 {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 700;
		color: var(--text);
	}

	.muted {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
	}

	.sheet-mobile-bar {
		position: sticky;
		inset-block-end: 0;
		z-index: 2;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		padding: 0.75rem 1rem calc(0.75rem + env(safe-area-inset-bottom, 0px));
		background: var(--surface);
		border-top: 1px solid var(--border);
	}

	.mobile-close-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 0.4rem;
		min-block-size: 2.75rem;
		padding: 0.45rem 1rem;
		border-radius: var(--radius-pill);
		background: transparent;
		border: 1px solid var(--border-strong);
		color: var(--text);
		font-size: var(--text-sm);
		font-weight: 600;
		line-height: 1.2;
		cursor: pointer;
		transition:
			background-color var(--dur-1) ease,
			border-color var(--dur-1) ease;
	}

	.mobile-close-btn:hover {
		background: var(--surface-subtle);
	}

	@media (max-width: 600px) {
		.sheet-header {
			padding: 0.85rem 1rem;
		}

		.sheet-title {
			margin-top: 0;
		}

		.sheet-body {
			padding: 1rem 1rem 1.5rem;
		}

		.sheet-mobile-bar .ext-btn {
			min-block-size: 2.75rem;
			margin-inline-start: auto;
		}
	}

	@media (max-width: 480px) {
		.sheet-header {
			padding: 0.85rem 0.95rem 0.9rem;
		}

		.sheet-body {
			padding: 1rem 0.95rem 1.5rem;
		}

		.sheet-mobile-bar {
			padding-inline: 0.95rem;
		}
	}

	@media (pointer: coarse) {
		.close-btn {
			min-inline-size: 2.75rem;
			min-block-size: 2.75rem;
		}

		.ext-btn,
		.save-btn,
		.bitacora-summary {
			min-block-size: 2.75rem;
		}
	}
</style>
