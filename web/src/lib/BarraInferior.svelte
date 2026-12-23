<script lang="ts">
	import { iniciales } from './identidad.svelte.ts';
	import { isEditableTarget } from './shortcuts.ts';

	let {
		enInicio,
		nuevas,
		pendientes,
		buscando,
		nombre,
		oninicio,
		onfiltrar,
		onbuscar,
		onpendientes,
		onperfil
	}: {
		enInicio: boolean;
		nuevas: number;
		pendientes: number;
		buscando: boolean;
		/** `null` mientras no se sabe; vacío si falta. */
		nombre: string | null;
		oninicio: () => void;
		onfiltrar: () => void;
		onbuscar: () => void;
		onpendientes: () => void;
		onperfil: () => void;
	} = $props();

	/** Menos que esto es la barra del navegador, no el teclado. */
	const MIN_TECLADO = 120;

	let alto = $state(0);
	let altoLibre = $state(0);
	let escribiendo = $state(false);

	// El foco solo no basta: en Android el campo lo conserva al esconder el teclado.
	const teclado = $derived(escribiendo && altoLibre - alto > MIN_TECLADO);
	const letras = $derived(iniciales(nombre ?? ''));

	$effect(() => {
		if (!escribiendo) altoLibre = alto;
	});

	const conNumero = (texto: string, n: number): string => (n > 0 ? `${texto}, ${n}` : texto);
	const corto = (n: number): string => (n > 99 ? '99+' : String(n));
</script>

<svelte:window
	bind:innerHeight={alto}
	onfocusin={(e) => (escribiendo = isEditableTarget(e.target))}
	onfocusout={(e) => (escribiendo = isEditableTarget(e.relatedTarget))}
/>

<nav class="barra-inferior" aria-label="Principal" hidden={teclado}>
	<button
		type="button"
		aria-label={conNumero('Ofertas nuevas', nuevas)}
		aria-current={enInicio ? 'page' : undefined}
		onclick={oninicio}
	>
		<span class="icono">
			<svg viewBox="0 0 24 24" aria-hidden="true" class:lleno={enInicio}>
				<path d="M4 10.6 12 4l8 6.6V19a1 1 0 0 1-1 1h-4.6v-5.4H9.6V20H5a1 1 0 0 1-1-1z" />
			</svg>
			{#if nuevas > 0}<span class="marca num" aria-hidden="true">{corto(nuevas)}</span>{/if}
		</span>
	</button>
	<button type="button" aria-label="Filtrar ofertas" onclick={onfiltrar}>
		<svg viewBox="0 0 24 24" aria-hidden="true">
			<circle cx="10.8" cy="10.8" r="6.4" />
			<path d="m15.6 15.6 4.6 4.6" />
		</svg>
	</button>
	<button
		type="button"
		aria-label={buscando ? 'Buscando ofertas' : 'Buscar ahora'}
		aria-busy={buscando}
		aria-disabled={buscando}
		onclick={onbuscar}
	>
		<svg viewBox="0 0 24 24" aria-hidden="true" class:girando={buscando}>
			<path d="M19.6 12a7.6 7.6 0 1 1-2.2-5.4l2.2 2.2" />
			<path d="M19.6 4.2v4.6H15" />
		</svg>
	</button>
	<button
		type="button"
		aria-label={conNumero('Pendientes', pendientes)}
		aria-haspopup="dialog"
		onclick={onpendientes}
	>
		<span class="icono">
			<svg viewBox="0 0 24 24" aria-hidden="true">
				<path d="M6 16.6V11a6 6 0 0 1 12 0v5.6l1.4 1.9H4.6z" />
				<path d="M10.2 21.2h3.6" />
			</svg>
			{#if pendientes > 0}
				<span class="marca num" aria-hidden="true">{corto(pendientes)}</span>
			{/if}
		</span>
	</button>
	<button
		type="button"
		aria-label={nombre === '' ? 'Tu perfil, falta tu nombre' : 'Tu perfil'}
		aria-haspopup="dialog"
		onclick={onperfil}
	>
		<span class="icono">
			<span class="avatar" aria-hidden="true">
				{#if letras}
					{letras}
				{:else}
					<svg viewBox="0 0 24 24">
						<circle cx="12" cy="9" r="3.4" />
						<path d="M5.4 19.4a6.8 6.8 0 0 1 13.2 0" />
					</svg>
				{/if}
			</span>
			{#if nombre === ''}<span class="punto" aria-hidden="true"></span>{/if}
		</span>
	</button>
</nav>

<style>
	.barra-inferior {
		position: fixed;
		inset-inline: 0.8rem;
		inset-block-end: max(0.8rem, env(safe-area-inset-bottom, 0px));
		z-index: 9;
		display: grid;
		grid-template-columns: repeat(5, 1fr);
		max-inline-size: 26rem;
		margin-inline: auto;
		padding: 0.2667rem 0.5333rem;
		background: var(--surface);
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-pill);
		box-shadow: 0 8px 24px -8px oklch(0% 0 0 / 0.45);
	}

	.barra-inferior[hidden] {
		display: none;
	}

	button {
		display: grid;
		place-items: center;
		min-inline-size: 0;
		min-block-size: 48px;
		padding: 0;
		background: none;
		border: 0;
		border-radius: var(--radius-pill);
		color: var(--text-muted);
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
		touch-action: manipulation;
		transition:
			background-color var(--dur-1) ease,
			color var(--dur-1) ease;
	}

	button[aria-current],
	button:active {
		color: var(--text);
	}

	button:active {
		background: var(--surface-subtle);
	}

	@media (hover: hover) {
		button:hover {
			color: var(--text);
		}
	}

	button:focus-visible {
		outline-offset: -2px;
	}

	.icono {
		position: relative;
		display: grid;
		place-items: center;
	}

	svg {
		inline-size: 26px;
		block-size: 26px;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.75;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.lleno {
		fill: currentColor;
	}

	/* Contador neutro: el rojo queda para errores y riesgos. */
	.marca {
		position: absolute;
		inset-block-start: -6px;
		inset-inline-start: 14px;
		display: grid;
		place-items: center;
		min-inline-size: 20px;
		block-size: 20px;
		padding-inline: 4px;
		background: var(--action-bg);
		border: 2px solid var(--surface);
		border-radius: var(--radius-pill);
		color: var(--action-fg);
		font-size: 11px;
		font-weight: 600;
		line-height: 1;
	}

	.avatar {
		display: grid;
		place-items: center;
		inline-size: 30px;
		block-size: 30px;
		background: var(--surface-subtle);
		border: 1px solid var(--border-strong);
		border-radius: 50%;
		color: var(--text);
		font-size: 12px;
		font-weight: 600;
		line-height: 1;
	}

	.avatar svg {
		inline-size: 20px;
		block-size: 20px;
	}

	.punto {
		position: absolute;
		inset-block-end: -1px;
		inset-inline-end: -1px;
		inline-size: 10px;
		block-size: 10px;
		background: var(--line-entrevista);
		border: 2px solid var(--surface);
		border-radius: 50%;
	}

	button[aria-busy='true'] {
		color: var(--accent);
		cursor: default;
	}

	@media (prefers-reduced-motion: no-preference) {
		.girando {
			animation: girar 1.1s linear infinite;
		}

		button:active {
			scale: 0.94;
		}
	}

	@keyframes girar {
		to {
			rotate: 360deg;
		}
	}

	/* Teléfono acostado (movil.ts): falta alto y sobra ancho, así que va de pie al costado. */
	@media (min-width: 540px) and (max-width: 950px) and (max-height: 499px) and (pointer: coarse) {
		.barra-inferior {
			inset-inline: 0.5rem auto;
			inset-block-end: 0.5rem;
			grid-template-columns: 48px;
			padding: 0.5333rem 0.2667rem;
		}
	}
</style>
