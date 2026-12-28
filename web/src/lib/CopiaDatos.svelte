<script lang="ts">
	import AficheAyuda from './AficheAyuda.svelte';
	import { recuperarCopia, urlCopia } from './copiaApi.ts';
	import { descargar, type Descarga } from './externo.ts';
	import { enfocar } from './foco.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import ResultadoDescarga from './ResultadoDescarga.svelte';
	import { enTelefono, recuperarArchivo } from './telefono.ts';

	let { visible }: { visible: boolean } = $props();

	/** Ahí el archivo se elige al confirmar y no pasa por la página. */
	const telefono = enTelefono();
	let archivo = $state<File | null>(null);
	let modo = $state<'elegir' | 'confirmar' | 'recuperando'>('elegir');
	let error = $state<string | null>(null);
	let descarga = $state<Descarga | null>(null);
	let sinElegir = $state(false);
	let vista = $state(false);

	const { copia: t, comun } = $derived(textos());

	$effect(() => {
		if (visible) vista = true;
	});

	// Al volver, un clic no debe bastar para reemplazar los datos.
	$effect(() => {
		if (!visible && modo === 'confirmar') modo = 'elegir';
	});

	function elegir(event: Event & { currentTarget: HTMLInputElement }): void {
		archivo = event.currentTarget.files?.[0] ?? null;
		modo = 'elegir';
		error = null;
	}

	function confirmar(): void {
		modo = 'confirmar';
		error = null;
		sinElegir = false;
		void enfocar('copia-cancelar');
	}

	function cancelar(): void {
		modo = 'elegir';
		void enfocar('copia-recuperar');
	}

	async function recuperar(): Promise<void> {
		if (modo === 'recuperando' || !(archivo || telefono)) return;
		modo = 'recuperando';
		try {
			if (archivo) await recuperarCopia(archivo);
			else sinElegir = !(await recuperarArchivo());
			if (sinElegir) return cancelar();
			location.reload();
		} catch (err: unknown) {
			error = err instanceof Error ? err.message : t.sinRecuperar;
			cancelar();
		}
	}
</script>

<section aria-labelledby="copia-guardar-titulo">
	<AficheAyuda
		id="copia-guardar"
		lamina="elefante"
		titulo={t.guardarTitulo}
		texto={t.guardarAyuda}
		larga
		ilustrada={vista}
	/>
	<div>
		<a
			class="btn btn-secondary"
			href={urlCopia()}
			download
			onclick={(e) => descargar(e, urlCopia(), (r) => (descarga = r))}
		>
			{t.guardar}
		</a>
	</div>
	<ResultadoDescarga {descarga} />
</section>

<section aria-labelledby="copia-recuperar-titulo">
	<h3 id="copia-recuperar-titulo">{t.recuperarTitulo}</h3>
	<p class="ayuda" id="copia-ayuda">{telefono ? t.recuperarAyudaTelefono : t.recuperarAyuda}</p>
	{#if !telefono}
		<label for="copia-archivo">{t.archivo}</label>
		<input
			id="copia-archivo"
			type="file"
			accept=".zip,application/zip"
			disabled={modo === 'recuperando'}
			aria-describedby="copia-ayuda"
			onchange={elegir}
		/>
	{/if}
	{#if error}
		<p class="fallo" role="alert">{error}</p>
	{:else if sinElegir}
		<p class="ayuda" role="status">{t.sinElegir}</p>
	{/if}
	{#if modo === 'elegir'}
		<div>
			<button
				id="copia-recuperar"
				type="button"
				class="btn btn-secondary"
				disabled={!archivo && !telefono}
				onclick={confirmar}
			>
				{t.recuperar}
			</button>
		</div>
	{:else}
		<div class="botones" role="group" aria-label={t.recuperarTitulo}>
			<span>{t.confirmar}</span>
			<button
				type="button"
				class="btn btn-primary"
				aria-disabled={modo === 'recuperando'}
				aria-busy={modo === 'recuperando'}
				onclick={() => void recuperar()}
			>
				{modo === 'recuperando' ? t.recuperando : telefono ? t.siElegir : t.siRecuperar}
			</button>
			<button
				id="copia-cancelar"
				type="button"
				class="btn btn-ghost"
				disabled={modo === 'recuperando'}
				onclick={cancelar}
			>
				{comun.cancelar}
			</button>
		</div>
	{/if}
</section>

<style>
	section {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		min-inline-size: 0;
	}

	h3 {
		margin: 0;
		font-size: var(--text-md);
		font-weight: 600;
	}

	label {
		font-size: var(--text-sm);
		font-weight: 500;
	}

	input {
		max-inline-size: 100%;
		font-size: var(--text-sm);
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.botones {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem 0.75rem;
		font-size: var(--text-sm);
	}

	/* Igual que `.btn:disabled`, pero sin perder el foco al recuperar. */
	.btn[aria-disabled='true'] {
		opacity: 0.5;
		cursor: default;
	}

	.fallo {
		margin: 0;
		padding: 0.375rem 0.625rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		font-size: var(--text-sm);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}
</style>
