<script lang="ts">
	import type { AlertaFuente } from './api.ts';
	import { formatSource } from './format.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import { textoServidor } from './i18n/servidor.ts';

	interface Props {
		alertas: AlertaFuente[];
		onocultar: () => void;
	}

	let { alertas, onocultar }: Props = $props();

	const t = $derived(textos().barra.alertaFuentes);
	const corridas = $derived(alertas.length > 0 ? Math.min(...alertas.map((a) => a.corridas)) : 0);
	const tieneError = $derived(alertas.some((a) => Boolean(a.ultimo_error?.trim())));
</script>

{#if alertas.length > 0}
	<div class="aviso" class:con-error={tieneError} role="status">
		<details>
			<summary>
				<span class="titulo">
					{t.encabezado(corridas)}
					<strong>{alertas.map((a) => formatSource(a.fuente)).join(', ')}</strong>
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
			<ul>
				{#each alertas as alerta (alerta.fuente)}
					<li>
						<span class="fuente">{formatSource(alerta.fuente)}</span>
						<span class="num seguidas">{t.seguidas(alerta.corridas)}</span>
						<span class="motivo">
							{alerta.ultimo_error ? textoServidor(alerta.ultimo_error) : t.sinErrorCero}
						</span>
					</li>
				{/each}
			</ul>
		</details>
		<button type="button" class="btn btn-ghost ocultar" title={t.ocultarAyuda} onclick={onocultar}>
			{t.ocultar}<span class="sr-only"> {t.ocultarAlerta}</span>
		</button>
	</div>
{/if}

<style>
	.aviso {
		display: flex;
		align-items: flex-start;
		background: var(--surface-subtle);
		border: 1px solid var(--border-strong);
		border-radius: var(--radius);
		color: var(--text);
		font-size: var(--text-sm);
	}

	.aviso.con-error {
		background: var(--risk-bg);
		border-color: var(--risk-border);
		color: var(--risk-fg);
	}

	.ocultar {
		flex: none;
		color: inherit;
	}

	details {
		flex: 1 1 0;
		min-inline-size: 0;
		interpolate-size: allow-keywords;
	}

	details::details-content {
		block-size: 0;
		overflow-y: clip;
		overflow-clip-margin: 0.25rem;
		transition:
			block-size var(--dur-3) var(--ease-out),
			content-visibility var(--dur-3) allow-discrete;
	}

	details[open]::details-content {
		block-size: auto;
	}

	summary {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		min-block-size: var(--control-h);
		padding: 0.375rem 0.9rem;
		border-radius: var(--radius);
		cursor: pointer;
		user-select: none;
		list-style: none;
		transition: background-color var(--dur-1) ease;
	}

	summary::-webkit-details-marker {
		display: none;
	}

	summary:hover {
		background: color-mix(in oklch, currentColor 5%, transparent);
	}

	details[open] summary {
		border-end-start-radius: 0;
		border-end-end-radius: 0;
	}

	.titulo {
		flex: 1 1 auto;
		min-inline-size: 0;
		overflow-wrap: anywhere;
	}

	.chevron {
		width: 1rem;
		height: 1rem;
		flex: none;
		color: var(--text-muted);
		transition: rotate var(--dur-3) var(--ease-out);
	}

	.con-error .chevron {
		color: currentColor;
	}

	details[open] .chevron {
		rotate: 180deg;
	}

	ul {
		margin: 0;
		padding: 0.1rem 0.9rem 0.65rem;
		list-style: none;
		display: grid;
		gap: 0.4rem;
	}

	li {
		display: grid;
		grid-template-columns: 7.5rem 6rem minmax(0, 1fr);
		gap: 0.15rem 0.75rem;
		align-items: baseline;
		font-size: var(--text-xs);
	}

	.fuente {
		font-weight: 700;
	}

	.seguidas,
	.motivo {
		color: var(--text-muted);
	}

	.con-error .seguidas,
	.con-error .motivo {
		color: currentColor;
	}

	.motivo {
		overflow-wrap: anywhere;
	}

	@media (max-width: 600px) {
		li {
			grid-template-columns: auto minmax(0, 1fr);
		}

		.motivo {
			grid-column: 1 / -1;
		}
	}

	@media (pointer: coarse) {
		summary {
			min-block-size: 2.75rem;
		}
	}
</style>
