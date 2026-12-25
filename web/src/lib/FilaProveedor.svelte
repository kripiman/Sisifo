<script lang="ts">
	import CampoClave from './CampoClave.svelte';
	import { ESTADOS, opcionesModelo } from './claves.ts';
	import type { Claves } from './claves.svelte.ts';
	import { abrirExterno } from './externo.ts';
	import { recuperarFoco } from './foco.ts';
	import { formatAbsoluteDate } from './format.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import { textoServidor } from './i18n/servidor.ts';
	import type { Proveedor } from './proveedoresApi.ts';

	let { p, claves }: { p: Proveedor; claves: Claves } = $props();

	let errorFila = $state<string | null>(null);
	let guardando = $state(false);

	const t = $derived(textos().claves);
	const probando = $derived(claves.probando.includes(p.id));
	const tono = $derived(ESTADOS[p.estado]);
	const conClave = $derived(p.puesto !== null);
	const guardada = $derived(conClave || p.estado === 'ilegible');
	const ocupada = $derived(probando || guardando);

	async function hacer(accion: () => Promise<void>): Promise<void> {
		guardando = true;
		errorFila = null;
		try {
			await accion();
		} catch (err: unknown) {
			errorFila = err instanceof Error ? err.message : t.errores.guardar;
		} finally {
			guardando = false;
		}
	}

	const elegirModelo = (event: Event & { currentTarget: { value: string } }): Promise<void> =>
		hacer(() => claves.elegirModelo(p, event.currentTarget.value)).then(() =>
			recuperarFoco(`modelo-${p.id}`)
		);

	const probar = (): Promise<void> =>
		claves.probar(p.id).then(() => recuperarFoco(`probar-${p.id}`));

	/** La acción desaparece: la fila ya es la primera. */
	const usarPrimero = (): Promise<void> =>
		hacer(() => claves.usarPrimero(p)).then(() => recuperarFoco(`probar-${p.id}`));
</script>

<li class="fila" class:nueva={!guardada}>
	<div class="datos">
		<div class="cabeza">
			<h4>
				{#if p.puesto !== null}<span class="puesto num">{p.puesto + 1}</span>{/if}
				{p.nombre}
			</h4>
			{#if guardada}
				<span class="estado {tono}" class:probando role="status">
					<span class="punto" aria-hidden="true"></span>
					<span class="sr-only">{p.nombre}:</span>
					{probando ? t.fila.probando : t.estados[p.estado]}
				</span>
				{#if p.probada && !probando}
					<span class="ayuda num">{formatAbsoluteDate(p.probada)}</span>
				{/if}
			{:else if p.catalogo?.de_pago}
				<span class="ayuda">{t.fila.sueleCobrar}</span>
			{/if}
		</div>

		{#if p.detalle && !probando}
			<p class="ayuda detalle">{textoServidor(p.detalle)}</p>
		{/if}

		{#if conClave}
			{#if p.catalogo}
				<div class="modelo">
					<label for="modelo-{p.id}">{t.fila.modelo}</label>
					{#if p.modelos.length > 0}
						<span class="select-wrap">
							<select
								id="modelo-{p.id}"
								class="input"
								disabled={ocupada}
								value={p.modelo}
								onchange={(e) => void elegirModelo(e)}
							>
								{#each opcionesModelo(p) as o (o.valor)}
									<option value={o.valor}>{o.texto}</option>
								{/each}
							</select>
						</span>
					{:else}
						<input
							id="modelo-{p.id}"
							class="input"
							autocomplete="off"
							autocapitalize="off"
							spellcheck="false"
							placeholder={p.catalogo.sugerido}
							disabled={ocupada}
							value={p.modelo}
							onchange={(e) => void elegirModelo(e)}
						/>
					{/if}
				</div>
			{:else}
				<p class="ayuda">
					{t.fila.modeloEnEnv(p.modelo ?? '')}
				</p>
			{/if}
		{/if}

		{#if p.catalogo}
			<p class="ayuda">
				{textoServidor(p.catalogo.datos)}
				{#if p.de_env}{t.fila.claveDeEnv}{/if}
				{#if !guardada}
					{@const url = p.catalogo.obtener}
					<a
						href={url}
						target="_blank"
						rel="noopener noreferrer"
						aria-label={t.fila.obtenerClaveDe(p.nombre)}
						onclick={(e) => abrirExterno(e, url)}
					>
						{t.fila.obtenerClave}
					</a>
				{/if}
			</p>
		{/if}
	</div>

	{#snippet acciones()}
		{#if conClave}
			<button
				id="probar-{p.id}"
				type="button"
				class="btn btn-secondary"
				disabled={ocupada}
				aria-busy={probando}
				aria-label="{t.fila.probar}: {p.nombre}"
				onclick={() => void probar()}
			>
				{t.fila.probar}
			</button>
			{#if p.puesto}
				<button
					type="button"
					class="btn btn-ghost"
					disabled={ocupada}
					aria-label="{t.fila.usarPrimero}: {p.nombre}"
					onclick={() => void usarPrimero()}
				>
					{t.fila.usarPrimero}
				</button>
			{/if}
		{/if}
	{/snippet}

	{#if p.catalogo}
		<CampoClave
			id={p.id}
			etiqueta={p.nombre}
			configurada={guardada}
			inactiva={ocupada}
			onguardar={(clave) => claves.guardarClave(p, clave)}
			onquitar={() => claves.quitarClave(p)}
			children={acciones}
		/>
	{:else}
		<div class="acciones">{@render acciones()}</div>
	{/if}

	{#if errorFila}
		<p class="ayuda fallo" role="alert">{errorFila}</p>
	{/if}
</li>

<style>
	.fila {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		min-inline-size: 0;
		padding-block: 0.875rem;
		border-block-end: 1px solid var(--border);
	}

	.datos {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		min-inline-size: 0;
	}

	.nueva {
		flex-flow: row wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem 1rem;
	}

	.nueva .datos {
		flex: 1 1 14rem;
		gap: 0.25rem;
	}

	.fila:last-child {
		border-block-end: 0;
	}

	.cabeza {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 0.25rem 0.75rem;
	}

	h4 {
		margin: 0;
		font-size: var(--text-md);
		font-weight: 600;
	}

	.puesto {
		margin-inline-end: 0.375rem;
		font-weight: 400;
		color: var(--text-muted);
	}

	.estado {
		display: inline-flex;
		align-items: center;
		gap: 0.375rem;
		font-size: var(--text-sm);
		font-weight: 500;
	}

	.punto {
		inline-size: 8px;
		block-size: 8px;
		border-radius: 50%;
		background: var(--line-descartada);
	}

	.ok .punto {
		background: var(--line-postulada);
	}

	.aviso .punto {
		background: var(--line-entrevista);
	}

	.mal {
		color: var(--risk-fg);
	}

	.mal .punto {
		background: var(--risk-fg);
	}

	.neutro,
	.probando {
		color: var(--text-muted);
	}

	.probando .punto {
		background: var(--line-descartada);
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.detalle {
		overflow-wrap: anywhere;
	}

	.fallo {
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}

	.modelo {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-inline-size: 0;
		font-size: var(--text-sm);
	}

	.modelo .select-wrap,
	.modelo > .input {
		flex: 1;
		min-inline-size: 0;
		max-inline-size: 26rem;
	}

	.acciones {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem;
	}
</style>
