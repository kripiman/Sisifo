<script lang="ts">
	import { textos } from './i18n/idioma.svelte.ts';
	import { tema } from './tema.svelte.ts';
	import { esquemaActual, toggleTheme } from './theme.ts';

	const t = $derived(textos().barra.tema);

	// Antes de dibujar: si no, la perilla se desliza al cargar.
	tema.oscuro = esquemaActual() === 'dark';
</script>

<button
	type="button"
	role="switch"
	class="interruptor"
	aria-label={t.oscuro}
	aria-checked={tema.oscuro}
	title={tema.oscuro ? t.aClaro : t.aOscuro}
	onclick={toggleTheme}
>
	<span class="riel" aria-hidden="true">
		<svg viewBox="0 0 16 16">
			<circle cx="8" cy="8" r="2.75" />
			<path
				d="M8 1.75v1.5M8 12.75v1.5M1.75 8h1.5M12.75 8h1.5M3.6 3.6l1 1M11.4 11.4l1 1M12.4 3.6l-1 1M4.6 11.4l-1 1"
			/>
		</svg>
		<svg viewBox="0 0 16 16">
			<path d="M13.25 9.6A5.6 5.6 0 0 1 6.4 2.75a5.6 5.6 0 1 0 6.85 6.85z" />
		</svg>
		<span class="perilla"></span>
	</span>
</button>

<style>
	.interruptor {
		display: grid;
		flex: none;
		place-items: center;
		min-block-size: var(--control-h);
		padding: 0;
		background: none;
		border: 0;
		border-radius: var(--radius-pill);
		cursor: pointer;
	}

	.riel {
		position: relative;
		display: grid;
		grid-template-columns: 1fr 1fr;
		place-items: center;
		inline-size: 3.25rem;
		block-size: 1.75rem;
		background: var(--surface-subtle);
		border: 1px solid var(--borde-campo);
		border-radius: var(--radius-pill);
	}

	svg {
		position: relative;
		z-index: 1;
		inline-size: 1rem;
		block-size: 1rem;
		fill: none;
		stroke: var(--text-muted);
		stroke-width: 1.5;
		stroke-linecap: round;
		stroke-linejoin: round;
		transition: stroke var(--dur-2) ease;
	}

	.interruptor[aria-checked='false'] svg:first-child,
	.interruptor[aria-checked='true'] svg:nth-child(2) {
		stroke: var(--action-fg);
	}

	.perilla {
		position: absolute;
		inset-block: 1px;
		inset-inline-start: 1px;
		inline-size: calc(50% - 1px);
		background: var(--action-bg);
		border-radius: var(--radius-pill);
		/* Se desliza aunque el sistema pida menos movimiento, igual que la ola del tema. */
		transition: translate 420ms var(--ease-in-out);
	}

	.interruptor[aria-checked='true'] .perilla {
		translate: 100% 0;
	}

	.interruptor:hover .riel {
		border-color: var(--text-muted);
	}

	/* Los colores forzados borran los fondos: la perilla se dibuja con borde. */
	@media (forced-colors: active) {
		.perilla {
			border: 2px solid;
		}
	}
</style>
