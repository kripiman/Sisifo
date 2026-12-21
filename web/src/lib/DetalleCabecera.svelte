<script lang="ts">
	import type { Listing } from './api.ts';
	import { abrirExterno } from './externo.ts';
	import {
		formatLocation,
		formatModality,
		formatRelativeDate,
		formatSalary,
		formatSalaryRefClp,
		formatSource,
		hasSalary,
		normalizarEmpresa
	} from './format.ts';

	interface Props {
		oferta: Listing | null;
		conAcciones: boolean;
		onCerrar: () => void;
	}

	let { oferta, conAcciones, onCerrar }: Props = $props();

	const salaryRef = $derived(oferta ? formatSalaryRefClp(oferta) : null);
	const meta = $derived.by(() => {
		if (!oferta) return [];
		const lugar = formatLocation(oferta.city, oferta.region);
		const modalidad = formatModality(oferta.modality);
		const mismo = Boolean(
			lugar && modalidad && normalizarEmpresa(lugar) === normalizarEmpresa(modalidad)
		);
		const fecha = oferta.posted_at ?? oferta.first_seen;
		return [
			lugar,
			mismo ? null : modalidad,
			formatSource(oferta.source),
			fecha ? formatRelativeDate(fecha) : null
		].filter((parte): parte is string => Boolean(parte));
	});
</script>

<header class="cabecera">
	<div class="fila">
		<div class="titulos">
			{#if oferta}
				<h2 id="drawer-title">{oferta.title}</h2>
				{#if oferta.company}
					<p class="empresa">{oferta.company}</p>
				{/if}
			{/if}
		</div>
		{#if conAcciones}
			<div class="acciones">
				{#if oferta}
					<a
						class="btn btn-secondary"
						href={oferta.url}
						target="_blank"
						rel="noopener noreferrer"
						onclick={(e) => abrirExterno(e, oferta.url)}
					>
						Ver aviso original
						<svg
							width="14"
							height="14"
							viewBox="0 0 24 24"
							fill="none"
							stroke="currentColor"
							stroke-width="1.5"
							stroke-linecap="round"
							stroke-linejoin="round"
							aria-hidden="true"
						>
							<path d="M15 3h6v6" />
							<path d="M10 14 21 3" />
							<path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
						</svg>
					</a>
				{/if}
				<button
					type="button"
					class="btn btn-ghost btn-icon"
					data-drawer-close
					aria-label="Cerrar"
					onclick={onCerrar}
				>
					<svg
						width="18"
						height="18"
						viewBox="0 0 24 24"
						fill="none"
						stroke="currentColor"
						stroke-width="1.5"
						stroke-linecap="round"
						stroke-linejoin="round"
						aria-hidden="true"
					>
						<path d="M18 6 6 18" />
						<path d="m6 6 12 12" />
					</svg>
				</button>
			</div>
		{/if}
	</div>

	{#if oferta}
		{#if meta.length > 0}
			<p class="meta">
				{#each meta as parte, i (i)}
					{#if i > 0}<span class="sep" aria-hidden="true">·</span>{/if}
					<span>{parte}</span>
				{/each}
			</p>
		{/if}

		<p class="pago num" class:sin-sueldo={!hasSalary(oferta)}>
			<span class="sueldo">{formatSalary(oferta)}</span>
			{#if salaryRef}
				<span class="ref">{salaryRef}</span>
			{/if}
		</p>
		{#if salaryRef}
			<p class="nota">Conversión aproximada; el aviso puede informar sueldo bruto o líquido.</p>
		{/if}
	{/if}
</header>

<style>
	.cabecera {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		padding: 1rem 1.35rem;
		background: var(--surface);
		border-block-end: 1px solid var(--border);
		min-width: 0;
	}

	:global(.Drawer.escritorio) .cabecera {
		padding-block-start: 2.75rem;
	}

	@media (min-width: 601px) {
		.cabecera {
			position: sticky;
			top: 0;
			z-index: 2;
		}
	}

	.fila {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 0.75rem;
	}

	.titulos {
		min-width: 0;
	}

	h2 {
		margin: 0;
		font-size: var(--text-lg);
		font-weight: 600;
		line-height: 1.3;
		overflow-wrap: break-word;
	}

	.empresa {
		margin: 0.125rem 0 0;
		font-size: var(--text-sm);
		font-weight: 500;
		overflow-wrap: anywhere;
	}

	.acciones {
		display: flex;
		align-items: center;
		flex: none;
		gap: 0.25rem;
	}

	.meta {
		margin: 0.125rem 0 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
		overflow-wrap: anywhere;
	}

	.sep {
		margin-inline: 0.4em;
	}

	.pago {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 0 0.5rem;
		margin: 0.5rem 0 0;
	}

	.sueldo {
		font-size: var(--text-md);
		font-weight: 600;
	}

	.sin-sueldo .sueldo {
		font-size: var(--text-sm);
		font-weight: 400;
		color: var(--text-muted);
	}

	.ref {
		font-size: var(--text-sm);
		color: var(--text-muted);
	}

	.nota {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	@media (max-width: 600px) {
		.cabecera {
			padding-inline: 1rem;
		}
	}
</style>
