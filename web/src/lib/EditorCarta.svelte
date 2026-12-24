<script lang="ts">
	import { untrack } from 'svelte';
	import { destino, NOMBRES, notaEnvio } from './agentes.ts';
	import { fetchAgentes } from './agentesApi.ts';
	import { cartaDe } from './carta.svelte.ts';
	import type { OfertaCarta } from './cartaApi.ts';
	import CartaCompleta from './CartaCompleta.svelte';
	import { clavesGuardadas } from './claves.svelte.ts';
	import { conexion } from './conexion.svelte.ts';
	import type { Identidad } from './identidad.svelte.ts';
	import SelectIa from './SelectIa.svelte';
	import { SelectorIa } from './selectorIa.svelte.ts';

	let {
		oferta,
		visible = true,
		identidad
	}: {
		/** `null`: la carta base. */
		oferta: OfertaCarta;
		/** El panel que la contiene está abierto. */
		visible?: boolean;
		/** Los datos que se editan en el mismo panel: se guardan antes de redactar. */
		identidad?: Identidad;
	} = $props();

	const uid = $props.id();
	let abierto = $state(false);
	const selector = new SelectorIa();

	const carta = $derived(cartaDe(oferta));
	const ia = $derived(selector.ia);
	const sinNombre = $derived(identidad ? !identidad.datos.nombre.trim() : carta.sinNombre);

	// Relee al abrir y al guardar los datos personales, que cambian la carta completa.
	$effect(() => {
		void identidad?.campos;
		if (!abierto || !visible) return;
		const actual = carta;
		untrack(() => void actual.leer());
	});

	$effect(() => {
		void clavesGuardadas.veces;
		void conexion.recuperada;
		if (!abierto || !visible) return;
		untrack(() => {
			fetchAgentes()
				.then((info) => {
					selector.fijar(info);
				})
				.catch(() => {});
		});
	});
</script>

<details class="carta" bind:open={abierto}>
	<summary>
		<span>
			{oferta === null ? 'Carta base' : 'Carta de presentación'}
			{#if carta.hayCambios}
				<span class="ayuda">Sin guardar</span>
			{:else if carta.hayGuardada}
				<span class="ayuda">Guardada</span>
			{/if}
		</span>
		<svg class="chevron" viewBox="0 0 16 16" aria-hidden="true"><path d="m4 6 4 4 4-4" /></svg>
	</summary>

	<div class="cuerpo">
		<p class="ayuda" id="{uid}-ayuda">
			{#if oferta === null}
				Escribe solo el texto. radar agrega tu nombre, contacto, fecha, saludo y firma. Cada oferta
				puede tener su propia versión a partir de esta.
			{:else}
				Escribe solo el texto. radar agrega tu nombre, contacto, fecha, saludo a la empresa y firma.
			{/if}
		</p>

		{#if carta.cargada}
			{#if ia}
				<div class="acciones">
					<button
						type="button"
						class="btn btn-secondary"
						disabled={carta.ocupada !== null || sinNombre}
						aria-busy={carta.ocupada === 'redactar'}
						aria-describedby="{uid}-envio"
						onclick={() => void carta.redactar(ia, identidad?.guardar)}
					>
						{carta.ocupada === 'redactar' ? 'Redactando…' : `Redactar con ${NOMBRES[ia]}`}
					</button>
					<SelectIa {selector} id="{uid}-ia" disabled={carta.ocupada !== null} />
					{#if carta.puedeDeshacer}
						<button
							type="button"
							class="btn btn-ghost"
							disabled={carta.ocupada !== null}
							onclick={carta.deshacer}
						>
							Deshacer
						</button>
					{/if}
				</div>
				<p class="ayuda" id="{uid}-envio">
					{#if sinNombre}
						Escribe tu nombre en «Tu perfil» para usar {NOMBRES[ia]}: radar lo oculta en lo que
						envía.
					{:else}
						{oferta === null ? 'Tu CV y este texto guardado' : 'El aviso, tu CV y tu carta base'} se envían
						a {destino(ia, selector.api)} sin tu nombre, RUT, correo, teléfono, comuna, dirección ni enlaces.
						{notaEnvio(ia, selector.api)}
					{/if}
				</p>
			{:else}
				<p class="ayuda">
					Para que una IA la redacte, agrega la clave de un proveedor en Más opciones, «Claves», o
					instala Claude o Codex en el equipo que corre radar.
				</p>
			{/if}

			<div class="campo">
				<label for="{uid}-texto">Texto de la carta</label>
				<textarea
					id="{uid}-texto"
					class="input"
					rows="10"
					aria-describedby="{uid}-ayuda"
					readonly={carta.ocupada !== null}
					bind:value={carta.cuerpo}></textarea>
			</div>

			<div role="status">
				{#if carta.avisos.length > 0 || carta.ia}
					<p class="ayuda">
						{carta.ia ? `Redactada por ${carta.ia}. ` : ''}Revísala antes de guardarla.
					</p>
				{/if}
				{#if carta.avisos.length > 0}
					<ul class="avisos">
						{#each carta.avisos as a, i (i)}
							<li>{a}</li>
						{/each}
					</ul>
				{/if}
			</div>

			{#if carta.larga}
				<p class="fallo" role="alert">El texto pasa de 8 KB: acórtalo para guardarlo.</p>
			{/if}

			<div class="acciones">
				<button
					type="button"
					class="btn btn-secondary"
					disabled={carta.ocupada !== null || !carta.hayCambios || carta.larga}
					aria-busy={carta.ocupada === 'guardar'}
					onclick={() => void carta.guardar()}
				>
					Guardar carta
				</button>
			</div>

			{#if carta.completa}
				<CartaCompleta {carta} completa={carta.completa} />
			{:else if carta.hayCambios}
				<p class="ayuda">Guárdala para copiarla o descargarla en Word con tus datos.</p>
			{:else if carta.hayGuardada && carta.sinNombre}
				<p class="ayuda">Escribe tu nombre en «Tu perfil» para copiarla o descargarla en Word.</p>
			{:else if carta.hayGuardada}
				<div>
					<button type="button" class="btn btn-secondary" onclick={() => void carta.leer()}>
						Mostrar la carta
					</button>
				</div>
			{/if}
		{:else if carta.error}
			<div>
				<button type="button" class="btn btn-secondary" onclick={() => void carta.leer()}>
					Reintentar
				</button>
			</div>
		{:else}
			<p class="ayuda" role="status">Cargando la carta…</p>
		{/if}
		{#if carta.error}
			<p class="fallo" role="alert">{carta.error}</p>
		{/if}
	</div>
</details>

<style>
	.carta {
		min-inline-size: 0;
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

	summary .ayuda {
		margin-inline-start: 0.5rem;
		font-weight: 400;
	}

	.chevron {
		inline-size: 1rem;
		block-size: 1rem;
		flex: none;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.5;
		stroke-linecap: round;
		stroke-linejoin: round;
		color: var(--text-muted);
		transition: rotate var(--dur-3) var(--ease-out);
	}

	.carta[open] .chevron {
		rotate: 180deg;
	}

	.cuerpo,
	.campo {
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
	}

	.cuerpo {
		gap: 0.75rem;
		padding-block-start: 0.75rem;
	}

	.campo {
		gap: 0.25rem;
	}

	label {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 600;
	}

	textarea {
		padding-block: 0.5rem;
		line-height: 1.5;
		field-sizing: content;
		min-block-size: 10rem;
		max-block-size: min(28rem, 60svh);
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

	.avisos {
		margin: 0.25rem 0 0;
		padding-inline-start: 1.25rem;
		font-size: var(--text-sm);
		font-weight: 500;
	}

	.fallo {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}
</style>
