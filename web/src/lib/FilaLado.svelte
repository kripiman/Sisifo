<script lang="ts">
	import type { Listing } from './api.ts';
	import {
		formatAbsoluteDate,
		formatRelativeDate,
		formatSalary,
		formatSalaryRefClp,
		hasSalary
	} from './format.ts';

	let {
		listing,
		apagada,
		estado = null
	}: { listing: Listing; apagada: boolean; estado?: string | null } = $props();

	const dateIso = $derived(listing.posted_at ?? listing.first_seen);
	const salaryRef = $derived(formatSalaryRefClp(listing));
</script>

<div class="lado">
	<div class="pago num" class:sin-sueldo={!hasSalary(listing)} class:apagada>
		<span class="sueldo">{formatSalary(listing)}</span>
		{#if salaryRef}
			<span class="ref">{salaryRef}</span>
		{/if}
	</div>
	{#if estado || dateIso}
		<p class="fecha-linea">
			{#if estado}
				<span class="estado">{estado}</span>
			{/if}
			{#if estado && dateIso}
				<span class="sep"><span aria-hidden="true">·</span><span class="sr-only">,</span></span>
			{/if}
			{#if dateIso}
				<time class="fecha num" datetime={dateIso} title={formatAbsoluteDate(dateIso)}>
					{formatRelativeDate(dateIso)}
				</time>
			{/if}
		</p>
	{/if}
</div>

<style>
	.lado {
		grid-area: lado;
		align-self: start;
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		min-inline-size: 7.5rem;
		text-align: end;
	}

	.pago {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		white-space: nowrap;
	}

	.sueldo {
		font-size: var(--text-md);
		font-weight: 600;
		line-height: 1.35;
		color: var(--text);
	}

	.apagada .sueldo,
	.sin-sueldo .sueldo {
		color: var(--text-muted);
	}

	.sin-sueldo .sueldo {
		font-size: var(--text-sm);
		font-weight: 400;
	}

	.ref {
		font-size: var(--text-xs);
		line-height: 1.35;
		color: var(--text-muted);
	}

	.fecha-linea {
		text-align: end;
		margin: 0.125rem 0 0;
		font-size: var(--text-xs);
		line-height: 1.4;
		color: var(--text-muted);
		white-space: nowrap;
	}

	.sep {
		margin-inline: 0.4em;
	}

	.estado {
		font-weight: 500;
		color: var(--estado-fg, var(--text-muted));
	}

	@media (max-width: 899px) {
		.lado,
		.pago {
			flex-flow: row wrap;
			align-items: baseline;
			gap: 0 0.5rem;
			text-align: start;
			white-space: normal;
		}

		.lado {
			min-inline-size: 0;
		}

		.fecha-linea {
			text-align: start;
			white-space: normal;
			margin-block-start: 0;
		}
	}

	@media (max-width: 639px) {
		.lado {
			flex-flow: column;
			align-items: flex-start;
		}
	}
</style>
