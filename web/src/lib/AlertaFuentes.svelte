<script lang="ts">
	import type { AlertaFuente } from './api.ts';

	interface Props {
		alertas: AlertaFuente[];
	}

	let { alertas }: Props = $props();

	const corridas = $derived(Math.min(...alertas.map((a) => a.corridas)));
</script>

{#if alertas.length > 0}
	<div class="aviso" role="status">
		<details>
			<summary>
				<span class="via" aria-hidden="true"></span>
				<span class="titulo">
					Sin ofertas en {corridas}
					{corridas === 1 ? 'corrida' : 'corridas'}:
					<strong>{alertas.map((a) => a.fuente).join(', ')}</strong>
				</span>
				<span class="ver">Ver detalle</span>
			</summary>
			<ul>
				{#each alertas as alerta (alerta.fuente)}
					<li>
						<span class="fuente">{alerta.fuente}</span>
						<span class="num seguidas">{alerta.corridas} seguidas</span>
						<span class="motivo">{alerta.ultimo_error ?? 'Sin error, 0 ofertas'}</span>
					</li>
				{/each}
			</ul>
		</details>
	</div>
{/if}

<style>
	.aviso {
		background: var(--entrevista-bg);
		border: 1px solid var(--entrevista-border);
		border-radius: var(--radius);
		color: var(--entrevista-fg);
		font-size: var(--text-sm);
	}

	summary {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.25rem 0.75rem;
		padding: 0.5rem 0.9rem;
		border-radius: var(--radius);
		cursor: pointer;
		list-style: none;
	}

	summary::-webkit-details-marker {
		display: none;
	}

	.via {
		flex: none;
		inline-size: 1.5rem;
		border-block-start: 3px dashed currentColor;
	}

	.titulo {
		flex: 1 1 auto;
		min-inline-size: 0;
		overflow-wrap: anywhere;
	}

	.ver {
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}

	details[open] .ver::after {
		content: ' (ocultar)';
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
		grid-template-columns: 6.5rem 6rem minmax(0, 1fr);
		gap: 0.15rem 0.75rem;
		align-items: baseline;
		font-size: var(--text-xs);
	}

	.fuente {
		font-weight: 700;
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
</style>
