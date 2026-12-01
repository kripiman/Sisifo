<script lang="ts">
	import { untrack } from 'svelte';
	import { prefersReducedMotion } from 'svelte/motion';
	import {
		fetchListingDetail,
		updateListingStatus,
		type Listing,
		type ListingStatus,
		type OtherSource
	} from './api.ts';
	import {
		STATUS_LABELS,
		STATUS_ORDER,
		formatAbsoluteDate,
		formatDriverLicense,
		formatLocation,
		formatModality,
		formatRelativeDate,
		formatSalary,
		formatYears
	} from './format.ts';

	interface Props {
		listingId: number | null;
		preview: Listing | null;
		onClose: () => void;
		onStatusUpdated: (id: number, status: ListingStatus, notes: string) => void;
	}

	let { listingId, preview, onClose, onStatusUpdated }: Props = $props();

	let dialogEl: HTMLDialogElement | null = $state(null);
	let scrollerEl: HTMLDivElement | null = $state(null);
	let sheetEl: HTMLElement | null = $state(null);
	let closeBtnEl: HTMLButtonElement | null = $state(null);

	let detail = $state<Listing | null>(null);
	let otherSources = $state<OtherSource[]>([]);
	let loading = $state(false);
	let errorMsg = $state<string | null>(null);

	let status = $state<ListingStatus>('nueva');
	let noteText = $state('');
	let saving = $state(false);
	let saveFeedback = $state<string | null>(null);

	let phase: 'closed' | 'opening' | 'open' | 'closing' = 'closed';
	let returnFocusEl: HTMLElement | null = null;
	let closeTimer: ReturnType<typeof setTimeout> | null = null;

	const oferta = $derived(detail ?? preview);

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
		onClose();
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
			closeBtnEl?.focus({ preventScroll: true });

			// Right-side drawer starts scrolled at 0 (spacer visible, sheet off-screen right).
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
		// Fallback if IntersectionObserver does not re-fire after scroll settles.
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
			observer.disconnect();
			dialog.removeEventListener('click', onDialogClick);
			dialog.removeEventListener('cancel', onCancel);
			dialog.removeEventListener('close', onNativeClose);
			if (useScrollFallback) scroller.removeEventListener('scroll', onScroll);
		};
	});

	$effect(() => {
		const id = listingId;
		if (id === null) {
			if (dialogEl?.open) requestClose();
			return;
		}

		detail = null;
		otherSources = [];
		errorMsg = null;
		saveFeedback = null;
		const initialPreview = untrack(() => preview);
		if (initialPreview && initialPreview.id === id) {
			status = initialPreview.status;
			noteText = initialPreview.notes ?? '';
		}

		void openDrawer();

		const controller = new AbortController();
		loading = true;
		fetchListingDetail(id, controller.signal)
			.then((res) => {
				detail = res.oferta;
				otherSources = res.otras_fuentes;
				status = res.oferta.status;
				noteText = res.oferta.notes ?? '';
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

	async function persist(nextStatus: ListingStatus): Promise<void> {
		if (!oferta) return;
		saving = true;
		errorMsg = null;
		saveFeedback = null;
		try {
			await updateListingStatus(oferta.id, nextStatus, noteText);
			status = nextStatus;
			if (detail) {
				detail = { ...detail, status: nextStatus, notes: noteText };
			}
			onStatusUpdated(oferta.id, nextStatus, noteText);
			saveFeedback = 'Guardado';
		} catch (err: unknown) {
			errorMsg = err instanceof Error ? err.message : 'No se pudo guardar el estado';
		} finally {
			saving = false;
		}
	}

	function handleNoteKeydown(event: KeyboardEvent): void {
		if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
			event.preventDefault();
			void persist(status);
		}
	}
</script>

<dialog
	class="Drawer"
	bind:this={dialogEl}
	aria-labelledby={oferta ? 'drawer-title' : undefined}
	aria-label={oferta ? undefined : 'Detalle de la oferta'}
>
	<div class="Drawer-scroller" bind:this={scrollerEl}>
		<section class="Drawer-sheet" bind:this={sheetEl}>
			<header class="sheet-header">
				<div class="header-top">
					<button
						type="button"
						class="close-btn"
						bind:this={closeBtnEl}
						onclick={requestClose}
					>
						Cerrar
					</button>
					{#if oferta}
						<a
							class="ext-btn"
							href={oferta.url}
							target="_blank"
							rel="noopener noreferrer"
						>
							Ver aviso
						</a>
					{/if}
				</div>
				{#if oferta}
					<h2 id="drawer-title" class="sheet-title">{oferta.title}</h2>
					<p class="sheet-sub">
						{[
							oferta.company,
							formatLocation(oferta.city, oferta.region),
							formatModality(oferta.modality)
						]
							.filter(Boolean)
							.join(' · ')}
					</p>
				{/if}
			</header>

			<div class="sheet-body">
				{#if errorMsg}
					<div class="drawer-error" role="alert">{errorMsg}</div>
				{/if}

				{#if oferta}
					<div class="status-section">
						<div class="segmented" role="group" aria-label="Estado de la oferta">
							{#each STATUS_ORDER as st (st)}
								<button
									type="button"
									class="seg-btn"
									data-kind={st}
									aria-pressed={status === st}
									disabled={saving}
									onclick={() => persist(st)}
								>
									{STATUS_LABELS[st]}
								</button>
							{/each}
						</div>

						<div class="note-box">
							<label for="drawer-note">Nota personal</label>
							<textarea
								id="drawer-note"
								rows="3"
								bind:value={noteText}
								placeholder="Comentarios, contacto, fecha de entrevista..."
								onkeydown={handleNoteKeydown}
							></textarea>
							<div class="note-actions">
								<button
									type="button"
									class="save-btn"
									disabled={saving}
									onclick={() => persist(status)}
								>
									{saving ? 'Guardando...' : 'Guardar nota'}
								</button>
								{#if saveFeedback}
									<span class="save-ok" role="status">{saveFeedback}</span>
								{/if}
							</div>
						</div>
					</div>

					<dl class="facts">
						<div>
							<dt>Sueldo</dt>
							<dd class="mono">{formatSalary(oferta)}</dd>
						</div>
						<div>
							<dt>Fuente</dt>
							<dd class="mono">
								{oferta.source}{oferta.is_original ? ' (original)' : ''}
							</dd>
						</div>
						{#if oferta.company}
							<div>
								<dt>Empresa</dt>
								<dd>{oferta.company}</dd>
							</div>
						{/if}
						{#if oferta.city || oferta.region}
							<div>
								<dt>Ubicación</dt>
								<dd>{formatLocation(oferta.city, oferta.region)}</dd>
							</div>
						{/if}
						{#if oferta.modality}
							<div>
								<dt>Modalidad</dt>
								<dd>{formatModality(oferta.modality)}</dd>
							</div>
						{/if}
						{#if oferta.shift}
							<div>
								<dt>Turno</dt>
								<dd class="mono">{oferta.shift}</dd>
							</div>
						{/if}
						{#if oferta.contract_type}
							<div>
								<dt>Contrato</dt>
								<dd>{oferta.contract_type}</dd>
							</div>
						{/if}
						{#if oferta.posted_at}
							<div>
								<dt>Publicada</dt>
								<dd class="mono" title={formatAbsoluteDate(oferta.posted_at)}>
									{formatRelativeDate(oferta.posted_at)} ({formatAbsoluteDate(oferta.posted_at)})
								</dd>
							</div>
						{/if}
						{#if oferta.expires_at}
							<div>
								<dt>Vence</dt>
								<dd class="mono">{formatAbsoluteDate(oferta.expires_at)}</dd>
							</div>
						{/if}
						{#if oferta.first_seen}
							<div>
								<dt>Detectada</dt>
								<dd class="mono">{formatAbsoluteDate(oferta.first_seen)}</dd>
							</div>
						{/if}
						{#if oferta.last_seen}
							<div>
								<dt>Última vista</dt>
								<dd class="mono">{formatAbsoluteDate(oferta.last_seen)}</dd>
							</div>
						{/if}
						{#if oferta.applied_at}
							<div>
								<dt>Postulada</dt>
								<dd class="mono">{formatAbsoluteDate(oferta.applied_at)}</dd>
							</div>
						{/if}
						<div>
							<dt>Origen</dt>
							<dd class="mono">{oferta.origin}</dd>
						</div>
						{#if oferta.ai_score !== null}
							<div>
								<dt>Puntaje IA</dt>
								<dd class="mono">{oferta.ai_score.toFixed(1)}</dd>
							</div>
						{/if}
						{#if oferta.filtered && oferta.filter_reason}
							<div>
								<dt>Filtro</dt>
								<dd class="warn-text">{oferta.filter_reason}</dd>
							</div>
						{/if}
						{#if oferta.matched_keywords.length > 0}
							<div class="fact-wide">
								<dt>Palabras clave</dt>
								<dd>{oferta.matched_keywords.join(', ')}</dd>
							</div>
						{/if}
						{#if oferta.requirements.driver_license || oferta.requirements.years_experience !== null || oferta.requirements.english || oferta.requirements.degree_required || oferta.requirements.high_altitude}
							<div class="fact-wide">
								<dt>Requisitos</dt>
								<dd class="req-list">
									{#if oferta.requirements.driver_license}
										<span
											class="chip"
											class:chip-risk={oferta.requirements.driver_license === 'excluyente'}
											class:chip-warn={oferta.requirements.driver_license === 'deseable'}
										>
											{formatDriverLicense(oferta.requirements.driver_license)}
										</span>
									{/if}
									{#if oferta.requirements.years_experience !== null}
										<span class="chip mono">{formatYears(oferta.requirements.years_experience)}</span>
									{/if}
									{#if oferta.requirements.english}
										<span class="chip">Inglés</span>
									{/if}
									{#if oferta.requirements.degree_required}
										<span class="chip">Título técnico/profesional</span>
									{/if}
									{#if oferta.requirements.high_altitude}
										<span class="chip">Altura geográfica</span>
									{/if}
								</dd>
							</div>
						{/if}
					</dl>

					<section class="block">
						<h3>Descripción</h3>
						{#if oferta.description}
							<div class="description">{oferta.description}</div>
						{:else if loading}
							<p class="muted">Cargando descripción...</p>
						{:else}
							<p class="muted">Sin descripción disponible.</p>
						{/if}
					</section>

					<section class="block">
						<h3>Otras fuentes de esta oferta</h3>
						{#if loading}
							<p class="muted">Buscando duplicados...</p>
						{:else if otherSources.length === 0}
							<p class="muted">No se encontraron publicaciones en otras fuentes.</p>
						{:else}
							<ul class="other-sources">
								{#each otherSources as other (other.id)}
									<li>
										<span class="source-badge">{other.source}</span>
										<a href={other.url} target="_blank" rel="noopener noreferrer">
											{other.title}
										</a>
									</li>
								{/each}
							</ul>
						{/if}
					</section>
				{:else if loading}
					<p class="muted">Cargando oferta...</p>
				{/if}
			</div>
		</section>
	</div>
</dialog>

<style>
	.sheet-header {
		position: sticky;
		top: 0;
		z-index: 1;
		background: var(--surface);
		border-bottom: 1px solid var(--border);
		padding: 0.9rem 1.2rem;
		display: flex;
		flex-direction: column;
		gap: 0.35rem;
	}

	.header-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
	}

	.close-btn,
	.ext-btn,
	.save-btn {
		padding: 0.35rem 0.7rem;
		border-radius: var(--radius-sm);
		font-size: 0.8rem;
		font-weight: 500;
		cursor: pointer;
		text-decoration: none;
	}

	.close-btn {
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		color: var(--text);
	}

	.close-btn:hover {
		border-color: var(--border-strong);
	}

	.ext-btn,
	.save-btn {
		background: var(--accent);
		border: 1px solid var(--accent);
		color: var(--accent-text);
	}

	.ext-btn:hover,
	.save-btn:hover:not(:disabled) {
		background: var(--accent-hover);
		border-color: var(--accent-hover);
	}

	.save-btn:disabled {
		opacity: 0.65;
		cursor: wait;
	}

	.sheet-title {
		margin: 0.25rem 0 0;
		font-size: 1.1rem;
		line-height: 1.3;
		font-weight: 600;
	}

	.sheet-sub {
		margin: 0;
		font-size: 0.84rem;
		color: var(--text-muted);
	}

	.sheet-body {
		padding: 1rem 1.2rem 2rem;
		display: flex;
		flex-direction: column;
		gap: 1.2rem;
	}

	.drawer-error {
		padding: 0.55rem 0.75rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		color: var(--risk-fg);
		font-size: 0.84rem;
	}

	.status-section {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.segmented {
		display: inline-flex;
		flex-wrap: wrap;
		align-self: flex-start;
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		overflow: hidden;
		background: var(--bg);
	}

	.seg-btn {
		border: 0;
		border-inline-end: 1px solid var(--border);
		background: transparent;
		padding: 0.32rem 0.6rem;
		font-size: 0.78rem;
		font-weight: 500;
		color: var(--text-muted);
		cursor: pointer;
		transition:
			background-color 150ms ease,
			color 150ms ease;
	}

	.seg-btn:last-child {
		border-inline-end: 0;
	}

	.seg-btn:hover:not(:disabled) {
		background: var(--surface-subtle);
		color: var(--text);
	}

	.seg-btn[aria-pressed='true'] {
		background: var(--surface-subtle);
		color: var(--text);
		font-weight: 600;
	}

	.seg-btn[data-kind='nueva'][aria-pressed='true'] {
		background: var(--nueva-bg);
		color: var(--nueva-fg);
	}

	.seg-btn[data-kind='postulada'][aria-pressed='true'] {
		background: var(--postulada-bg);
		color: var(--postulada-fg);
	}

	.seg-btn[data-kind='descartada'][aria-pressed='true'] {
		background: var(--descartada-bg);
		color: var(--descartada-fg);
	}

	.seg-btn[data-kind='entrevista'][aria-pressed='true'] {
		background: var(--entrevista-bg);
		color: var(--entrevista-fg);
	}

	.note-box {
		display: flex;
		flex-direction: column;
		gap: 0.35rem;
	}

	.note-box label {
		font-size: 0.78rem;
		font-weight: 500;
		color: var(--text-muted);
	}

	.note-box textarea {
		width: 100%;
		resize: vertical;
		padding: 0.5rem 0.65rem;
		background: var(--bg);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-size: 0.86rem;
		color: var(--text);
	}

	.note-actions {
		display: flex;
		align-items: center;
		gap: 0.65rem;
	}

	.save-ok {
		font-size: 0.8rem;
		color: var(--postulada-fg);
	}

	.facts {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
		gap: 0.65rem 1rem;
		margin: 0;
		padding: 0.8rem;
		background: var(--bg);
		border: 1px solid var(--border);
		border-radius: var(--radius);
	}

	.facts > div {
		min-width: 0;
	}

	.fact-wide {
		grid-column: 1 / -1;
	}

	.facts dt {
		font-size: 0.74rem;
		color: var(--text-muted);
		margin-bottom: 0.15rem;
	}

	.facts dd {
		margin: 0;
		font-size: 0.84rem;
		color: var(--text);
		overflow-wrap: anywhere;
	}

	.warn-text {
		color: var(--nueva-fg);
	}

	.req-list {
		display: flex;
		flex-wrap: wrap;
		gap: 0.35rem;
	}

	.chip {
		padding: 0.14rem 0.48rem;
		font-size: 0.76rem;
		font-weight: 500;
		border-radius: 4px;
		background: var(--surface);
		border: 1px solid var(--border);
		color: var(--text);
	}

	.chip-warn {
		background: var(--nueva-bg);
		border-color: var(--nueva-border);
		color: var(--nueva-fg);
	}

	.chip-risk {
		background: var(--risk-bg);
		border-color: var(--risk-border);
		color: var(--risk-fg);
	}

	.block h3 {
		margin: 0 0 0.5rem;
		font-size: 0.88rem;
		font-weight: 600;
		color: var(--text);
	}

	.description {
		white-space: pre-wrap;
		overflow-wrap: anywhere;
		font-size: 0.88rem;
		line-height: 1.55;
		color: var(--text);
	}

	.other-sources {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 0.45rem;
	}

	.other-sources li {
		display: flex;
		align-items: baseline;
		gap: 0.5rem;
		font-size: 0.85rem;
	}

	.source-badge {
		padding: 0.08rem 0.42rem;
		border-radius: 4px;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		font-family: var(--font-mono);
		font-size: 0.72rem;
		flex-shrink: 0;
	}

	.muted {
		margin: 0;
		font-size: 0.85rem;
		color: var(--text-muted);
	}
</style>
