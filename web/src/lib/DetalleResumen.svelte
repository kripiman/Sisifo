<script lang="ts">
	import type { Listing } from './api.ts';
	import {
		formatLocation,
		formatModality,
		formatRelativeDate,
		formatSalary,
		formatSalaryRefClp,
		formatSource,
		hasSalary,
		normalizarTexto
	} from './format.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	let { oferta }: { oferta: Listing } = $props();

	const t = $derived(textos().detalle);

	const salaryRef = $derived(formatSalaryRefClp(oferta));
	const meta = $derived.by(() => {
		const lugar = formatLocation(oferta.city, oferta.region);
		const modalidad = formatModality(oferta.modality);
		const mismo = Boolean(
			lugar && modalidad && normalizarTexto(lugar) === normalizarTexto(modalidad)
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

<div class="resumen">
	<div class="titulos">
		<h2>{oferta.title}</h2>
		{#if oferta.company}<p class="empresa">{oferta.company}</p>{/if}
	</div>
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
		<p class="nota">{t.notaConversion}</p>
	{/if}
</div>

<style>
	.resumen {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		padding-block: 1rem;
		border-block-end: 1px solid var(--border);
	}

	/* Reemplaza al título de la cabecera cuando allá no cabe. */
	.titulos {
		display: none;
	}

	h2 {
		margin: 0;
		font-size: var(--text-md);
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

	@media (max-width: 18em) {
		.titulos {
			display: block;
		}
	}

	.meta {
		margin: 0;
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
		margin: 0;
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
</style>
