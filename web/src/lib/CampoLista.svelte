<script lang="ts">
	import { tick } from 'svelte';
	import { agregarCargos, focoTrasQuitar, quitarCargo, separarEscrito } from './cargos.ts';
	import { elementos } from './format.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	let {
		id,
		etiqueta,
		valor = $bindable(),
		ayuda,
		error = null,
		disabled = false,
		opciones = [],
		sumar = agregarCargos
	}: {
		id: string;
		etiqueta: string;
		valor: string;
		ayuda?: string;
		error?: string | null;
		disabled?: boolean;
		/** Se sugieren al escribir. */
		opciones?: readonly string[];
		/** Cómo queda la lista con lo escrito; la misma si no cambia. */
		sumar?: (lista: string[], texto: string) => string[];
	} = $props();

	let entrada: HTMLInputElement;
	let pildoras: HTMLUListElement | undefined = $state();
	let activo = $state(0);
	let aviso = $state('');

	const t = $derived(textos().claves.lista);
	const palabras = $derived(elementos(valor));
	const enTab = $derived(Math.min(activo, palabras.length - 1));

	function agregar(texto: string): void {
		const antes = palabras;
		const lista = sumar(antes, texto);
		if (lista === antes) return;
		aviso = t.agregado(lista.slice(antes.length).join(', '));
		valor = lista.join('\n');
	}

	function agregarEscrito(): void {
		agregar(entrada.value);
		entrada.value = '';
	}

	function quitar(indice: number): void {
		aviso = t.quitado(palabras[indice]);
		valor = quitarCargo(palabras, indice).join('\n');
	}

	function enfocar(indice: number | null): void {
		if (indice === null) {
			entrada.focus();
			return;
		}
		activo = indice;
		pildoras?.querySelectorAll('button')[indice]?.focus();
	}

	async function quitarPildora(indice: number): Promise<void> {
		const foco = focoTrasQuitar(palabras.length, indice);
		quitar(indice);
		await tick();
		enfocar(foco);
	}

	function teclaEntrada(e: KeyboardEvent): void {
		const alInicio = entrada.selectionStart === 0 && entrada.selectionEnd === 0;
		if (e.key === 'Enter') {
			e.preventDefault();
			agregarEscrito();
		} else if (e.key === 'Backspace' && entrada.value === '' && palabras.length) {
			e.preventDefault();
			// Al mantenerla para borrar lo escrito no se lleva también los óvalos.
			if (!e.repeat) quitar(palabras.length - 1);
		} else if (e.key === 'ArrowLeft' && alInicio && palabras.length) {
			e.preventDefault();
			enfocar(palabras.length - 1);
		}
	}

	function teclaPildora(e: KeyboardEvent, indice: number): void {
		if (e.key === 'Delete' || e.key === 'Backspace') {
			void quitarPildora(indice);
		} else if (e.key === 'ArrowLeft') {
			enfocar(Math.max(indice - 1, 0));
		} else if (e.key === 'ArrowRight') {
			enfocar(indice + 1 < palabras.length ? indice + 1 : null);
		} else {
			return;
		}
		e.preventDefault();
	}

	function escribir(): void {
		const { listos, resto } = separarEscrito(entrada.value);
		agregar(listos);
		if (entrada.value !== resto) entrada.value = resto;
	}

	function pegar(e: ClipboardEvent): void {
		const pegado = e.clipboardData?.getData('text') ?? '';
		if (!/[,\n]/.test(pegado)) return;
		e.preventDefault();
		const { value, selectionStart, selectionEnd } = entrada;
		// Se arma aparte: un <input> borra los saltos de línea al asignarle el valor.
		agregar(
			value.slice(0, selectionStart ?? value.length) +
				pegado +
				value.slice(selectionEnd ?? value.length)
		);
		entrada.value = '';
	}

	// Sin preventDefault el campo pierde el foco y agrega a medias lo que se escribía.
	function enfocarEntrada(e: MouseEvent): void {
		if (e.target !== e.currentTarget) return;
		e.preventDefault();
		entrada.focus();
	}
</script>

<div class="campo">
	<label for={id}>{etiqueta}</label>
	<div class="caja" class:disabled role="presentation" onmousedown={enfocarEntrada}>
		{#if palabras.length}
			<ul bind:this={pildoras} aria-label={etiqueta}>
				{#each palabras as palabra, i (i)}
					<li>
						<span>{palabra}</span>
						<button
							type="button"
							{disabled}
							aria-label={t.quitar(palabra)}
							tabindex={i === enTab ? 0 : -1}
							onfocus={() => (activo = i)}
							onclick={() => void quitarPildora(i)}
							onkeydown={(e) => teclaPildora(e, i)}
						>
							<svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
								<path d="M3 3l6 6M9 3l-6 6" />
							</svg>
						</button>
					</li>
				{/each}
			</ul>
		{/if}
		<input
			bind:this={entrada}
			{id}
			{disabled}
			type="text"
			autocomplete="off"
			autocapitalize="off"
			spellcheck="false"
			enterkeyhint="done"
			list={opciones.length ? `${id}-opciones` : undefined}
			aria-invalid={error !== null}
			aria-describedby="{id}-error {id}-ayuda"
			onkeydown={teclaEntrada}
			oninput={escribir}
			onpaste={pegar}
			onblur={agregarEscrito}
		/>
	</div>
	{#if opciones.length}
		<datalist id="{id}-opciones">
			{#each opciones as opcion (opcion)}
				<option value={opcion}></option>
			{/each}
		</datalist>
	{/if}
	<p class="ayuda fallo" id="{id}-error" role="status">{error ?? ''}</p>
	{#if ayuda}
		<p class="ayuda" id="{id}-ayuda">{ayuda}</p>
	{/if}
	<span class="sr-only" role="status">{aviso}</span>
</div>

<style>
	.campo {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		min-inline-size: 0;
	}

	label {
		font-size: var(--text-sm);
		font-weight: 500;
	}

	.caja {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.375rem;
		min-block-size: var(--control-h);
		padding: 0.25rem;
		background: var(--surface);
		border: 1px solid var(--borde-campo);
		border-radius: var(--radius-sm);
		cursor: text;
		transition: border-color var(--dur-1) ease;
	}

	.caja.disabled {
		color: var(--text-muted);
		cursor: default;
	}

	.caja:focus-within {
		border-color: var(--accent);
	}

	.caja:has(input:focus-visible) {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	/* Sin caja propia: el campo sigue en la línea del último óvalo. */
	ul {
		display: contents;
		list-style: none;
	}

	li {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		min-inline-size: 0;
		max-inline-size: 100%;
		padding-inline-start: 0.625rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-pill);
		font-size: var(--text-sm);
		cursor: default;
	}

	li span {
		min-inline-size: 0;
		overflow-wrap: anywhere;
	}

	button {
		display: inline-flex;
		flex: none;
		align-items: center;
		justify-content: center;
		min-inline-size: 24px;
		min-block-size: 24px;
		padding: 0;
		background: none;
		border: 0;
		border-radius: var(--radius-pill);
		color: var(--text-muted);
		cursor: pointer;
	}

	button:hover:not(:disabled) {
		color: var(--text);
	}

	path {
		stroke: currentColor;
		stroke-width: 1.5;
		stroke-linecap: round;
	}

	input {
		flex: 1 1 8rem;
		min-inline-size: 0;
		padding-inline: 0.375rem;
		background: none;
		border: 0;
		outline: none;
		font-size: var(--text-sm);
	}

	/* La flecha de Chromium: las sugerencias salen al escribir. */
	input::-webkit-calendar-picker-indicator {
		display: none !important;
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.fallo {
		color: var(--risk-fg);
	}

	.fallo:empty {
		display: none;
	}

	@media (pointer: coarse) {
		button {
			min-inline-size: 44px;
			min-block-size: 44px;
		}

		/* Con menos de 16 px el teléfono agranda la página al enfocar. */
		input {
			font-size: max(16px, var(--text-sm));
		}
	}
</style>
