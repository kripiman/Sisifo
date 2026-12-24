<script lang="ts">
	import { onDestroy, tick, untrack } from 'svelte';
	import { destino, notaEnvio } from './agentes.ts';
	import { fetchAgentes } from './agentesApi.ts';
	import {
		borrarRespuesta,
		fetchPerfil,
		fetchRespuestas,
		guardarRespuesta,
		type Respuesta
	} from './asistenteApi.ts';
	import { fetchAjustes } from './api.ts';
	import { preguntasSinGuardar, respuestas } from './borradores.ts';
	import { clavesGuardadas } from './claves.svelte.ts';
	import { conexion } from './conexion.svelte.ts';
	import { conversacionDe } from './conversacion.svelte.ts';
	import RespuestaOferta from './RespuestaOferta.svelte';
	import SelectIa from './SelectIa.svelte';
	import { SelectorIa } from './selectorIa.svelte.ts';

	let { ofertaId }: { ofertaId: number } = $props();

	let abierto = $state(untrack(() => preguntasSinGuardar(ofertaId)));
	let guardadas = $state<Respuesta[]>([]);
	const selector = new SelectorIa();
	let sinPerfil = $state(false);
	let sinNombre = $state(false);
	let cargado = $state(false);
	let error = $state<string | null>(null);
	let cuadro = $state<HTMLTextAreaElement | null>(null);
	/** Cerrado el detalle no hay oferta: leer `ofertaId` falla. */
	let montado = true;
	onDestroy(() => (montado = false));

	const conv = $derived(conversacionDe(ofertaId));
	const agente = $derived(selector.ia);

	$effect(() => {
		const id = ofertaId;
		void conexion.recuperada;
		const control = new AbortController();
		error = null;
		fetchRespuestas(id, control.signal)
			.then((lista) => {
				guardadas = lista;
				// Las que se borraron en otro equipo ya no tienen dónde mostrar su borrador.
				for (const [r, { oferta }] of respuestas) {
					if (oferta === id && !lista.some((g) => g.id === r)) respuestas.delete(r);
				}
			})
			.catch(() => {
				if (!control.signal.aborted) error = 'No se pudieron cargar las respuestas guardadas';
			});
		return () => control.abort();
	});

	$effect(() => {
		void clavesGuardadas.veces;
		void conexion.recuperada;
		if (!abierto) return;
		const control = new AbortController();
		Promise.all([
			fetchAgentes(control.signal),
			fetchPerfil(control.signal),
			fetchAjustes(control.signal)
		])
			.then(([info, perfil, { campos }]) => {
				selector.fijar(info);
				sinPerfil = !perfil;
				sinNombre = !campos.MI_NOMBRE?.configurado;
				cargado = true;
			})
			.catch(() => {
				if (!control.signal.aborted) error = 'No se pudo preparar el asistente';
			});
		return () => control.abort();
	});

	const clave = (pregunta: string): string =>
		pregunta
			.normalize('NFD')
			.replace(/[\u0300-\u036f]/g, '')
			.trim()
			.replace(/\s+/g, ' ')
			.toLowerCase();

	function textoGuardado(pregunta: string): string | null {
		return guardadas.find((g) => clave(g.pregunta) === clave(pregunta))?.respuesta ?? null;
	}

	async function guardar(pregunta: string, respuesta: string, en = ofertaId): Promise<string> {
		const abierta = ofertaId;
		const nueva = await guardarRespuesta(en, pregunta, respuesta);
		// La API deja una sola respuesta por pregunta entre las copias.
		const mismas = guardadas.filter((g) => clave(g.pregunta) === clave(nueva.pregunta));
		for (const { id } of mismas) respuestas.delete(id);
		// Se pudo cerrar el detalle o abrir otra oferta durante el guardado.
		if (montado && abierta === ofertaId) {
			const i = guardadas.findIndex((g) => g.id === nueva.id);
			if (i >= 0) guardadas[i] = nueva;
			else guardadas.push(nueva);
			guardadas = guardadas.filter((g) => g.id === nueva.id || !mismas.includes(g));
		}
		return nueva.respuesta;
	}

	async function borrar(r: Respuesta): Promise<void> {
		await borrarRespuesta(r);
		respuestas.delete(r.id);
		guardadas = guardadas.filter((g) => g.id !== r.id);
	}

	function anotar(r: Respuesta, texto: string | null): void {
		if (texto === null) respuestas.delete(r.id);
		else respuestas.set(r.id, { oferta: ofertaId, texto });
	}

	function enviar(): void {
		if (agente) void conv.enviar(agente);
	}

	async function volver(i: number): Promise<void> {
		const { texto } = conv.turnos[i];
		conv.volver(i);
		await tick();
		cuadro?.focus();
		cuadro?.setSelectionRange(texto.length, texto.length);
	}

	async function deshacer(): Promise<void> {
		conv.deshacer();
		await tick();
		cuadro?.focus();
	}

	const inicio = (texto: string): string =>
		texto.length > 40 ? `${texto.slice(0, 40).trimEnd()}…` : texto;

	function tecla(event: KeyboardEvent): void {
		if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
			event.preventDefault();
			enviar();
		}
	}
</script>

<details class="panel" bind:open={abierto}>
	<summary>
		<span>
			Preguntas de postulación
			{#if guardadas.length > 0}
				<span class="ayuda num">
					{guardadas.length === 1 ? '1 guardada' : `${guardadas.length} guardadas`}
				</span>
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
		{#if error}
			<p class="fallo" role="alert">{error}</p>
		{/if}

		{#if guardadas.length > 0}
			<section aria-labelledby="respuestas-guardadas">
				<h3 id="respuestas-guardadas">Respuestas guardadas</h3>
				{#each guardadas as r (r.id)}
					{@const original = r.respuesta}
					<RespuestaOferta
						pregunta={r.pregunta}
						respuesta={respuestas.get(r.id)?.texto ?? original}
						guardada={original}
						onGuardar={(texto) => guardar(r.pregunta, texto, r.oferta_id)}
						onEditar={(texto) => anotar(r, texto)}
						onBorrar={() => borrar(r)}
					/>
				{/each}
			</section>
		{/if}

		{#if conv.turnos.length > 0}
			<ol class="turnos" aria-label="Conversación">
				{#each conv.turnos as turno, i (i)}
					<li class={turno.rol}>
						{#if turno.rol === 'usuario'}
							<div class="cabeza">
								<span class="ayuda">Tú</span>
								<button
									type="button"
									class="btn btn-ghost"
									aria-label="Volver aquí: {inicio(turno.texto)}"
									disabled={conv.ocupada}
									onclick={() => void volver(i)}
								>
									Volver aquí
								</button>
							</div>
						{:else}
							<span class="ayuda">Asistente{turno.ia ? ` · ${turno.ia}` : ''}</span>
						{/if}
						{#if turno.texto}
							<p class="texto">{turno.texto}</p>
						{/if}
						{#if turno.rol === 'asistente'}
							{#each turno.respuestas as r, j (j)}
								<RespuestaOferta
									pregunta={r.pregunta}
									bind:respuesta={r.respuesta}
									faltan={r.faltan}
									datos={r.datos}
									guardada={textoGuardado(r.pregunta)}
									onGuardar={async (texto) => {
										const guardada = await guardar(r.pregunta, texto);
										r.editada = false;
										return guardada;
									}}
									onEditar={(texto) => (r.editada = texto !== null)}
								/>
							{/each}
						{/if}
					</li>
				{/each}
			</ol>
		{/if}

		{#if agente}
			{#if sinNombre}
				<p class="ayuda">
					Antes de usarlo, escribe tu nombre en «Tu perfil»: radar lo oculta en todo lo que envía a
					la IA.
				</p>
			{/if}
			{#if sinPerfil}
				<p class="ayuda">
					Aún no has guardado tu CV: agrégalo en «Tu perfil». Sin él, la IA solo usa lo que escribas
					aquí.
				</p>
			{/if}
			<div class="campo">
				<label for="asistente-mensaje">
					{conv.turnos.length === 0 ? 'Preguntas del formulario' : 'Pide un cambio o pega otra'}
				</label>
				<textarea
					id="asistente-mensaje"
					class="input"
					rows="4"
					placeholder={conv.turnos.length === 0
						? 'Pega las preguntas tal como aparecen'
						: 'Más corta, menciona Active Directory…'}
					aria-describedby="asistente-envio"
					onkeydown={tecla}
					bind:this={cuadro}
					bind:value={conv.borrador}></textarea>
			</div>
			<div class="acciones">
				<SelectIa {selector} id="asistente-ia" disabled={conv.ocupada} />
				{#if conv.ocupada}
					<button type="button" class="btn btn-secondary" onclick={() => conv.cancelar()}>
						Cancelar
					</button>
				{:else}
					<button
						type="button"
						class="btn btn-primary"
						disabled={!conv.borrador.trim() || sinNombre}
						onclick={enviar}
					>
						Enviar
					</button>
				{/if}
				{#if conv.puedeDeshacer}
					<button type="button" class="btn btn-ghost" onclick={() => void deshacer()}>
						Deshacer
					</button>
				{/if}
				<span class="ayuda" role="status">{conv.ocupada ? 'Redactando…' : ''}</span>
			</div>
			{#if conv.error}
				<p class="fallo" role="alert">{conv.error}</p>
			{/if}
			<p class="ayuda" id="asistente-envio">
				El aviso, tu CV, respuestas guardadas parecidas y este chat se envían a
				{destino(agente, selector.api)}. {notaEnvio(agente, selector.api)} Antes se ocultan tu nombre,
				RUT, correo, teléfono, dirección, enlaces y lo que agregaste en «Tu perfil». Revisa cada respuesta
				antes de enviarla.
			</p>
		{:else if cargado}
			<p class="ayuda">
				Para redactar respuestas, agrega la clave de un proveedor en Más opciones, «Claves», o
				instala Claude o Codex en el equipo que corre radar.
			</p>
		{/if}
	</div>
</details>

<style>
	.panel {
		min-inline-size: 0;
		padding-block: 1rem;
		border-block-end: 1px solid var(--border);
	}

	summary {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		font-size: var(--text-sm);
		font-weight: 600;
		cursor: pointer;
		list-style: none;
		border-radius: var(--radius-sm);
	}

	summary::-webkit-details-marker {
		display: none;
	}

	.chevron {
		inline-size: 1rem;
		block-size: 1rem;
		flex: none;
		color: var(--text-muted);
		transition: rotate var(--dur-3) var(--ease-out);
	}

	.panel[open] .chevron {
		rotate: 180deg;
	}

	summary .ayuda {
		margin-inline-start: 0.5rem;
		font-weight: 400;
	}

	.cuerpo,
	section,
	.turnos,
	li,
	.campo {
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
	}

	.cuerpo {
		gap: 1rem;
		padding-block-start: 1rem;
	}

	section,
	.turnos {
		gap: 1rem;
	}

	.turnos {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li,
	.campo {
		gap: 0.5rem;
	}

	.cabeza {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		margin-block-start: -0.25rem;
		margin-inline-end: -0.25rem;
	}

	li.asistente {
		gap: 1rem;
	}

	li.asistente > .texto {
		margin-block-start: -0.5rem;
	}

	.usuario {
		padding: 0.625rem 0.75rem;
		background: var(--surface-subtle);
		border-radius: var(--radius-sm);
	}

	h3,
	label {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 600;
	}

	.texto {
		margin: 0;
		font-size: var(--text-sm);
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	textarea {
		padding-block: 0.5rem;
		line-height: 1.5;
		resize: vertical;
	}

	.acciones {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.fallo {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}

	@media (pointer: coarse) {
		summary {
			min-block-size: 44px;
		}
	}
</style>
