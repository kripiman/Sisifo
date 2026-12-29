<script lang="ts">
	import { untrack } from 'svelte';
	import { MediaQuery } from 'svelte/reactivity';
	import {
		fetchListingDetail,
		updateListingNote,
		type Listing,
		type ListingStatus,
		type OtherSource,
		type PostulacionEmpresa
	} from './api.ts';
	import AsistenteOferta from './AsistenteOferta.svelte';
	import Bitacora from './Bitacora.svelte';
	import { bitacoraSinGuardar, notas } from './borradores.ts';
	import { conexion } from './conexion.svelte.ts';
	import DetalleBarraMovil from './DetalleBarraMovil.svelte';
	import DetalleCabecera from './DetalleCabecera.svelte';
	import DetalleFooter from './DetalleFooter.svelte';
	import DetalleMeta from './DetalleMeta.svelte';
	import DetalleResumen from './DetalleResumen.svelte';
	import DocumentosOferta from './DocumentosOferta.svelte';
	import DrawerShell from './DrawerShell.svelte';
	import { cambiosLocales, guardarEstado, type Descarte } from './descarte.ts';
	import EditorCarta from './EditorCarta.svelte';
	import { espera } from './espera.svelte.ts';
	import EstadoOferta from './EstadoOferta.svelte';
	import { recuperarFoco } from './foco.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	interface Props {
		listingId: number | null;
		preview: Listing | null;
		/** Se guarda un cambio o un «Deshacer» suyo, aquí o en la lista. */
		ocupada: boolean;
		onOcupar: (id: number, si: boolean) => void;
		onClose: () => void;
		/** `previa`: la oferta antes del cambio, con la nota ya guardada. */
		onStatusUpdated: (previa: Listing, status: ListingStatus, descarte?: Descarte) => void;
		onOpenOther: (id: number) => void;
		onEmpresaChanged: () => void;
		onPostulacionSaved: () => void;
		/** Un guardado que falló con el panel ya cerrado. */
		onError: (mensaje: string) => void;
	}

	let {
		listingId,
		preview,
		ocupada,
		onOcupar,
		onClose,
		onStatusUpdated,
		onOpenOther,
		onEmpresaChanged,
		onPostulacionSaved,
		onError
	}: Props = $props();

	const { detalle: t, comun } = $derived(textos());
	const isMobile = new MediaQuery('(max-width: 600px)', false);

	let detail = $state<Listing | null>(null);
	let otherSources = $state<OtherSource[] | null>(null);
	let postulacionesEmpresa = $state<PostulacionEmpresa[]>([]);
	let loading = $state(false);
	let errorMsg = $state<string | null>(null);
	/** No se pudo leer la oferta; `errorMsg` es de un guardado. */
	let errorCarga = $state<string | null>(null);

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
	/** Tras deshacer se ve el estado viejo hasta que llega la oferta. */
	let releyendo = $state(false);
	let savingNote = $state(false);
	let noteFeedback = $state<string | null>(null);
	let noteError = $state<string | null>(null);

	const oferta = $derived(detail ?? preview);
	const ocupado = $derived(ocupada || releyendo || savingNote);
	const noteDirty = $derived(noteText.trim() !== savedNote);
	const bitacoraPorDefecto = $derived(ESTADOS_BITACORA_ABIERTA.includes(status));
	/** Se vuelve a calcular al cambiar de oferta o de estado; entre medio manda la persona. */
	let bitacoraOpen = $derived(
		(listingId !== null && bitacoraSinGuardar(listingId)) || bitacoraPorDefecto
	);
	const tieneRegistroBitacora = $derived(
		Boolean(
			savedNote || oferta?.cv_version || oferta?.contacto || oferta?.entrevista_at || oferta?.carta
		)
	);
	let empresaNorm = $state<string | null>(null);
	/** Guardados hechos desde el detalle: si suben mientras carga, la respuesta ya quedó vieja. */
	let guardados = 0;
	/** Cambia en cada apertura: cerrar y reabrir la misma oferta también cuenta como otra. */
	let apertura = 0;
	let control: AbortController | null = null;

	$effect(() => {
		const id = listingId;
		apertura += 1;
		releyendo = false;
		if (id === null) {
			// Desmonta la ficha: al reabrir la misma oferta no debe quedar un aviso viejo.
			detail = null;
			return;
		}

		detail = null;
		otherSources = null;
		postulacionesEmpresa = [];
		empresaNorm = null;
		errorMsg = null;
		errorCarga = null;
		noteFeedback = null;
		noteError = null;
		const vista = untrack(() => preview);
		const previa = vista?.id === id ? vista : null;
		const nota = previa?.notes ?? '';
		status = previa?.status ?? 'nueva';
		noteText = notas.get(id) ?? nota;
		savedNote = nota.trim();

		const controller = new AbortController();
		control = controller;
		loading = true;
		void leer(id, controller.signal).finally(() => (loading = false));

		return () => controller.abort();
	});

	async function cargar(id: number, signal: AbortSignal): Promise<void> {
		const antes = guardados;
		const res = await fetchListingDetail(id, signal);
		if (guardados !== antes) return cargar(id, signal);
		detail = res.oferta;
		otherSources = res.otras_fuentes;
		postulacionesEmpresa = res.postulaciones_empresa;
		empresaNorm = res.empresa_norm;
		status = res.oferta.status;
		// Se puede escribir sobre la vista previa: lo tecleado no se pisa con la nota guardada.
		if (!notas.has(id)) noteText = res.oferta.notes ?? '';
		savedNote = (res.oferta.notes ?? '').trim();
	}

	async function leer(id: number, signal: AbortSignal): Promise<void> {
		try {
			await cargar(id, signal);
			if (errorCarga) conexion.recuperada += 1;
			errorCarga = null;
		} catch (err: unknown) {
			if (signal.aborted) return;
			errorCarga = err instanceof Error ? err.message : t.sinCargar;
		}
	}

	/** Con «Reintentar», y tras deshacer desde el aviso, que no pasa por este panel. */
	export async function releer(): Promise<void> {
		if (listingId === null || !control) return;
		const { signal } = control;
		guardados += 1;
		releyendo = true;
		await leer(listingId, signal);
		if (signal.aborted) return;
		releyendo = false;
		await enfocarEstado();
	}

	/** El control pulsado se deshabilita o desaparece y suelta el foco. */
	const enfocarEstado = (): Promise<void> =>
		recuperarFoco('estado-titulo', { preventScroll: true });

	/** Si el detalle se reabrió durante el guardado, lo recarga: pudo leer los datos de antes. */
	function sigueAbierto(id: number, desde: number): boolean {
		if (apertura === desde) return true;
		if (listingId === id && control) void leer(id, control.signal);
		return false;
	}

	/** Guarda la nota de `id`; solo toca el formulario si sigue abierto el mismo detalle. */
	async function guardarNota(id: number, texto: string): Promise<string> {
		const desde = apertura;
		await espera.seguir(updateListingNote(id, texto));
		guardados += 1;
		const nota = texto.trim();
		if (sigueAbierto(id, desde)) {
			if (detail) detail = { ...detail, notes: nota };
			if (noteText === texto) noteText = nota;
			savedNote = nota;
			noteFeedback = t.guardado;
			noteError = null;
			anotarNota(id);
		} else if (notas.get(id)?.trim() === nota) notas.delete(id);
		return nota;
	}

	/** El error de una oferta que ya no está abierta lleva su título; con el panel cerrado, va a la página. */
	function fallar(mostrar: (texto: string) => void, err: unknown, porDefecto: string, de: Listing) {
		const texto = err instanceof Error ? err.message : porDefecto;
		if (listingId === de.id) mostrar(texto);
		else (listingId === null ? onError : mostrar)(`${de.title}: ${texto}`);
	}

	async function persist(nextStatus: ListingStatus, descarte?: Descarte): Promise<void> {
		// `oferta` cambia si se abre otra durante la espera: todo el guardado usa la de este momento.
		const objetivo = oferta;
		if (!objetivo || ocupada || releyendo) return;
		const { id } = objetivo;
		const desde = apertura;
		onOcupar(id, true);
		errorMsg = null;
		try {
			// La nota va primero: si falla, el estado queda sin cambiar.
			const conNota = noteDirty;
			const notes = conNota ? await guardarNota(id, noteText) : savedNote;
			// Si el estado falla, la lista igual debe tener la nota que ya se guardó.
			const previa = { ...objetivo, notes };
			if (conNota) onStatusUpdated(previa, previa.status);
			await espera.seguir(guardarEstado(id, nextStatus, descarte));
			guardados += 1;
			if (sigueAbierto(id, desde)) {
				status = nextStatus;
				if (detail) {
					detail = { ...detail, ...cambiosLocales(detail, nextStatus, descarte), notes };
				}
			}
			onStatusUpdated(previa, nextStatus, descarte);
		} catch (err: unknown) {
			fallar((texto) => (errorMsg = texto), err, t.sinGuardarEstado, objetivo);
		} finally {
			onOcupar(id, false);
		}
		if (apertura === desde) await enfocarEstado();
	}

	async function persistNote(): Promise<void> {
		const objetivo = oferta;
		if (!objetivo || !noteDirty || savingNote || ocupada) return;
		const { id } = objetivo;
		savingNote = true;
		noteError = null;
		noteFeedback = null;
		try {
			const saved = await guardarNota(id, noteText);
			onStatusUpdated({ ...objetivo, notes: saved }, objetivo.status);
		} catch (err: unknown) {
			fallar((texto) => (noteError = texto), err, t.sinGuardarNota, objetivo);
		} finally {
			savingNote = false;
		}
	}

	function handlePostulacionSaved(
		id: number,
		datos: Pick<Listing, 'cv_version' | 'carta' | 'contacto' | 'entrevista_at'>
	): void {
		guardados += 1;
		if (detail?.id === id) detail = { ...detail, ...datos };
		onPostulacionSaved();
	}

	function handleNoteInput(): void {
		noteFeedback = null;
		noteError = null;
		if (listingId !== null) anotarNota(listingId);
	}

	function anotarNota(id: number): void {
		if (noteDirty) notas.set(id, noteText);
		else notas.delete(id);
	}
</script>

<DrawerShell
	clave={listingId}
	labelledby={oferta ? 'drawer-title' : undefined}
	label={oferta ? undefined : t.titulo}
	onclose={onClose}
>
	{#snippet children(requestClose)}
		<DetalleCabecera {oferta} onCerrar={requestClose} />

		<div class="sheet-body">
			{#if errorCarga}
				<div class="drawer-error" role="alert">
					<span>{errorCarga}</span>
					<button type="button" class="btn btn-secondary" onclick={() => void releer()}>
						{comun.reintentar}
					</button>
				</div>
			{/if}
			{#if errorMsg}
				<div class="drawer-error" role="alert">{errorMsg}</div>
			{/if}

			{#if oferta}
				<DetalleResumen {oferta} />

				<EstadoOferta
					{status}
					motivo={oferta.motivo_descarte}
					busy={ocupado}
					onChange={(next, descarte) => void persist(next, descarte)}
				/>

				<DetalleMeta {oferta} {postulacionesEmpresa} {otherSources} {loading} {onOpenOther} />

				<DocumentosOferta ofertaId={oferta.id} />

				<div class="carta">
					<EditorCarta oferta={oferta.id} />
				</div>

				<AsistenteOferta ofertaId={oferta.id} />

				<Bitacora
					{oferta}
					bind:open={bitacoraOpen}
					bind:noteText
					tieneRegistro={tieneRegistroBitacora}
					{noteDirty}
					{savingNote}
					savingStatus={ocupada}
					{noteFeedback}
					{noteError}
					onNoteInput={handleNoteInput}
					onSaveNote={() => void persistNote()}
					onPostulacionSaved={handlePostulacionSaved}
				/>

				<DetalleFooter {oferta} {empresaNorm} {onEmpresaChanged} />
			{:else if loading}
				<p class="muted">{t.cargando}</p>
			{/if}
		</div>

		{#if isMobile.current}
			<DetalleBarraMovil {oferta} busy={ocupado} onCambiar={(estado) => void persist(estado)} />
		{/if}
	{/snippet}
</DrawerShell>

<style>
	.sheet-body {
		display: flex;
		flex-direction: column;
		min-width: 0;
		padding: 0 1.35rem 1.5rem;
	}

	.sheet-body > :global(:last-child) {
		border-block-end: 0;
	}

	.carta {
		padding-block: 1rem;
		border-block-end: 1px solid var(--border);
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
	}

	.drawer-error {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		margin-block-start: 1rem;
		padding: 0.625rem 0.75rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		color: var(--risk-fg);
		font-size: var(--text-sm);
	}

	.muted {
		margin: 1rem 0 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
	}

	@media (max-width: 600px) {
		.sheet-body {
			padding-inline: 1rem;
			padding-block-end: calc(1.5rem + env(safe-area-inset-bottom, 0px));
		}
	}
</style>
