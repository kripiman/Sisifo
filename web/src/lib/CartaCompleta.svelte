<script lang="ts">
	import type { Carta } from './carta.svelte.ts';
	import { urlWord } from './cartaApi.ts';
	import { abrirExterno } from './externo.ts';

	let { carta, completa }: { carta: Carta; completa: string } = $props();

	const uid = $props.id();
	const lista = new Intl.ListFormat('es');
	let copiada = $state(false);
	let error = $state(false);

	const faltan = $derived(carta.faltantes.filter((d) => d !== 'nombre'));
	const word = $derived(urlWord(carta.oferta, carta.conRut, location.origin));

	$effect(() => {
		void completa;
		copiada = false;
		error = false;
	});

	async function copiar(): Promise<void> {
		try {
			await navigator.clipboard.writeText(completa);
			copiada = true;
			error = false;
		} catch {
			error = true;
		}
	}

	function incluirRut(event: Event & { currentTarget: HTMLInputElement }): void {
		carta.conRut = event.currentTarget.checked;
		void carta.leer();
	}
</script>

<div class="completa">
	<p class="titulo" id="{uid}-titulo">Así queda</p>
	<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
	<pre role="region" aria-labelledby="{uid}-titulo" tabindex="0">{completa}</pre>
	{#if faltan.length > 0}
		<p class="ayuda">Falta {lista.format(faltan)} en «Tu perfil»: la carta sale sin eso.</p>
	{/if}
	{#if carta.hayRut}
		<label>
			<input type="checkbox" checked={carta.conRut} onchange={incluirRut} />
			Incluir RUT
		</label>
	{/if}
	<div class="acciones">
		<button
			type="button"
			class="btn btn-secondary"
			disabled={!carta.alDia}
			onclick={() => void copiar()}
		>
			{copiada ? 'Copiada' : 'Copiar'}
		</button>
		<a class="btn btn-secondary" href={word} download onclick={(e) => abrirExterno(e, word)}>
			<svg viewBox="0 0 30 24" aria-hidden="true">
				<path d="M4 2.8h8.5L17 7.3v13.9H4zM12.5 2.8v4.5H17" />
				<path d="m6.8 11.4 1.5 6 2.2-5 2.2 5 1.5-6" />
				<path d="M24 5.5v9.2m-3.2-3.2 3.2 3.2 3.2-3.2M20.4 18.9h7.2" />
			</svg>
			Descargar Word
		</a>
		<span class="sr-only" role="status">{copiada ? 'Carta copiada' : ''}</span>
	</div>
	{#if error}
		<p class="fallo" role="alert">
			No se pudo copiar: selecciona el texto de «Así queda» y cópialo a mano.
		</p>
	{/if}
</div>

<style>
	.completa {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		min-inline-size: 0;
		padding-block-start: 0.75rem;
		border-block-start: 1px solid var(--border);
	}

	.titulo {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 600;
	}

	pre {
		max-block-size: 28rem;
		margin: 0;
		padding: 0.75rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-family: inherit;
		font-size: var(--text-sm);
		line-height: 1.5;
		white-space: pre-wrap;
		overflow: auto;
		overflow-wrap: anywhere;
	}

	label {
		display: flex;
		align-items: center;
		align-self: start;
		gap: 0.5rem;
		min-block-size: 44px;
		font-size: var(--text-sm);
	}

	input {
		inline-size: 1.25rem;
		block-size: 1.25rem;
		margin: 0;
	}

	.acciones {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}

	a {
		gap: 0.5rem;
		text-decoration: none;
	}

	svg {
		inline-size: 1.75rem;
		block-size: 1.4rem;
		flex: none;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.5;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.ayuda,
	.fallo {
		margin: 0;
	}

	.ayuda {
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.fallo {
		font-size: var(--text-sm);
		color: var(--risk-fg);
	}
</style>
