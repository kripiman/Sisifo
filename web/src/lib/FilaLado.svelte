<script lang="ts">
	import type { Listing } from './api.ts';
	import {
		formatAbsoluteDate,
		formatRelativeDate,
		formatSalary,
		formatSalaryRefClp,
		hasSalary
	} from './format.ts';

	let { listing, apagada }: { listing: Listing; apagada: boolean } = $props();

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
	{#if dateIso}
		<time class="fecha num" datetime={dateIso} title={formatAbsoluteDate(dateIso)}>
			{formatRelativeDate(dateIso)}
		</time>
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

	.fecha {
		margin-block-start: 0.125rem;
		font-size: var(--text-xs);
		line-height: 1.4;
		color: var(--text-muted);
		white-space: nowrap;
	}

	@media (max-width: 899px) {
		.lado {
			min-inline-size: 0;
		}
	}

	@media (max-width: 639px) {
		.lado {
			flex-direction: row;
			align-items: baseline;
			justify-content: space-between;
			gap: 0.75rem;
			text-align: start;
		}

		.pago {
			flex-direction: row;
			align-items: baseline;
			gap: 0.5rem;
		}
	}
</style>
