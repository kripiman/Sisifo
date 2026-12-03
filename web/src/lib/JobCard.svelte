<script lang="ts">
	import type { Listing, ListingStatus } from './api.ts';
	import { abrirExterno } from './externo.ts';
	import {
		STATUS_LABELS,
		STATUS_ORDER,
		formatAbsoluteDate,
		formatDriverLicense,
		formatLocation,
		formatModality,
		formatRelativeDate,
		formatSalary,
		formatYears,
		hasSalary
	} from './format.ts';

	interface Props {
		listing: Listing;
		showFilterReason?: boolean;
		busy?: boolean;
		onOpen: (listing: Listing) => void;
		onStatusChange: (listing: Listing, status: ListingStatus) => void;
		onFocusCard?: () => void;
		registerFocusTarget?: (el: HTMLButtonElement | null) => void;
	}

	let {
		listing,
		showFilterReason = false,
		busy = false,
		onOpen,
		onStatusChange,
		onFocusCard,
		registerFocusTarget
	}: Props = $props();

	let titleBtn: HTMLButtonElement | null = $state(null);

	$effect(() => {
		registerFocusTarget?.(titleBtn);
		return () => registerFocusTarget?.(null);
	});

	const metaParts = $derived.by(() => {
		const parts: string[] = [];
		if (listing.company) parts.push(listing.company);
		const loc = formatLocation(listing.city, listing.region);
		if (loc) parts.push(loc);
		const mod = formatModality(listing.modality);
		if (mod) parts.push(mod);
		if (listing.shift) parts.push(`Turno ${listing.shift}`);
		return parts;
	});

	const dateIso = $derived(listing.posted_at ?? listing.first_seen);
	const salaryText = $derived(formatSalary(listing));
	const salaryKnown = $derived(hasSalary(listing));
	const hasChips = $derived(
		Boolean(
			listing.requirements.driver_license ||
				listing.requirements.years_experience !== null ||
				listing.requirements.english ||
				listing.requirements.high_altitude
		)
	);
</script>

<article class="card" data-status={listing.status} onfocusin={() => onFocusCard?.()}>
	<div class="card-head">
		<h2 class="title-wrap">
			<button
				type="button"
				class="card-title"
				bind:this={titleBtn}
				onclick={() => onOpen(listing)}
			>
				{listing.title}
			</button>
		</h2>
		<span class="salary mono" class:muted={!salaryKnown}>{salaryText}</span>
	</div>

	{#if metaParts.length > 0}
		<p class="meta">{metaParts.join(' · ')}</p>
	{/if}

	{#if showFilterReason && listing.filter_reason}
		<p class="filter-reason">
			<span class="filter-reason-label">Descartada por filtro:</span>
			{listing.filter_reason}
		</p>
	{/if}

	{#if hasChips}
		<ul class="chips" aria-label="Requisitos detectados">
			{#if listing.requirements.driver_license}
				<li
					class="chip"
					class:chip-risk={listing.requirements.driver_license === 'excluyente'}
					class:chip-warn={listing.requirements.driver_license === 'deseable'}
				>
					{formatDriverLicense(listing.requirements.driver_license)}
				</li>
			{/if}
			{#if listing.requirements.years_experience !== null}
				<li class="chip mono">{formatYears(listing.requirements.years_experience)}</li>
			{/if}
			{#if listing.requirements.english}
				<li class="chip">Inglés</li>
			{/if}
			{#if listing.requirements.high_altitude}
				<li class="chip">Altura geográfica</li>
			{/if}
		</ul>
	{/if}

	<div class="sub-row">
		<div class="sub-left">
			<span class="source-badge">{listing.source}</span>
			{#if listing.is_original}
				<span class="original-mark">original</span>
			{/if}
			{#if listing.matched_keywords.length > 0}
				<span class="keywords">{listing.matched_keywords.join(', ')}</span>
			{/if}
		</div>
		{#if dateIso}
			<time class="date mono" datetime={dateIso} title={formatAbsoluteDate(dateIso)}>
				{formatRelativeDate(dateIso)}
			</time>
		{/if}
	</div>

	<div class="card-foot">
		<div class="segmented" role="group" aria-label="Estado de la oferta">
			{#each STATUS_ORDER as status (status)}
				<button
					type="button"
					class="seg-btn"
					data-kind={status}
					aria-pressed={listing.status === status}
					disabled={busy}
					onclick={() => onStatusChange(listing, status)}
				>
					{STATUS_LABELS[status]}
				</button>
			{/each}
		</div>

		<div class="foot-right">
			{#if listing.notes?.trim()}
				<span class="note-mark" title={listing.notes}>Con nota</span>
			{/if}
			<a
				class="ext-link"
				href={listing.url}
				target="_blank"
				rel="noopener noreferrer"
				onclick={(e) => abrirExterno(e, listing.url)}
			>
				Ver aviso
			</a>
		</div>
	</div>
</article>

<style>
	.card {
		background: var(--surface);
		border: 1px solid var(--border);
		border-inline-start: 3px solid var(--border);
		border-radius: var(--radius);
		padding: 0.85rem 1rem;
		display: flex;
		flex-direction: column;
		gap: 0.45rem;
		transition:
			border-color 180ms ease,
			background-color 180ms ease;
	}

	.card[data-status='nueva'] {
		border-inline-start-color: var(--nueva-border);
	}

	.card[data-status='postulada'] {
		border-inline-start-color: var(--postulada-border);
	}

	.card[data-status='descartada'] {
		border-inline-start-color: var(--descartada-border);
	}

	.card[data-status='entrevista'] {
		border-inline-start-color: var(--entrevista-border);
	}

	.card:focus-within {
		border-color: var(--accent);
	}

	.card-head {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 0.75rem;
	}

	.title-wrap {
		margin: 0;
		font-size: 0.98rem;
		font-weight: 600;
		line-height: 1.3;
		min-width: 0;
	}

	.card-title {
		background: none;
		border: 0;
		padding: 0;
		text-align: left;
		color: var(--text);
		cursor: pointer;
		font: inherit;
		border-radius: 3px;
	}

	.card-title:hover {
		color: var(--accent);
		text-decoration: underline;
		text-underline-offset: 2px;
	}

	.salary {
		flex-shrink: 0;
		font-size: 0.85rem;
		font-weight: 600;
		color: var(--text);
		white-space: nowrap;
	}

	.salary.muted {
		font-weight: 400;
		color: var(--text-muted);
	}

	.meta {
		margin: 0;
		font-size: 0.84rem;
		color: var(--text-muted);
	}

	.filter-reason {
		margin: 0.15rem 0 0;
		padding: 0.4rem 0.6rem;
		background: var(--nueva-bg);
		border: 1px solid var(--nueva-border);
		border-radius: var(--radius-sm);
		font-size: 0.82rem;
		color: var(--nueva-fg);
	}

	.filter-reason-label {
		font-weight: 600;
	}

	.chips {
		display: flex;
		flex-wrap: wrap;
		gap: 0.35rem;
		margin: 0.1rem 0 0;
		padding: 0;
		list-style: none;
	}

	.chip {
		padding: 0.14rem 0.48rem;
		font-size: 0.76rem;
		font-weight: 500;
		border-radius: 4px;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		color: var(--text);
	}

	.chip-warn {
		background: var(--nueva-bg);
		border-color: var(--nueva-border);
		color: var(--nueva-fg);
	}

	.chip-risk {
		background: var(--risk-bg);
		border-color: var(--risk-border);
		color: var(--risk-fg);
	}

	.sub-row {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 0.75rem;
		flex-wrap: wrap;
		font-size: 0.78rem;
	}

	.sub-left {
		display: flex;
		align-items: baseline;
		flex-wrap: wrap;
		gap: 0.45rem;
		min-width: 0;
	}

	.source-badge {
		padding: 0.08rem 0.42rem;
		border-radius: 4px;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		font-family: var(--font-mono);
		font-size: 0.72rem;
		color: var(--text);
	}

	.original-mark {
		font-size: 0.72rem;
		font-weight: 500;
		color: var(--accent);
	}

	.keywords {
		color: var(--text-muted);
		font-size: 0.75rem;
	}

	.date {
		color: var(--text-muted);
		font-size: 0.76rem;
		white-space: nowrap;
	}

	.card-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.6rem;
		flex-wrap: wrap;
		padding-top: 0.35rem;
		border-top: 1px solid var(--border);
	}

	.segmented {
		display: inline-flex;
		flex-wrap: wrap;
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		overflow: hidden;
		background: var(--bg);
	}

	.seg-btn {
		border: 0;
		border-inline-end: 1px solid var(--border);
		background: transparent;
		padding: 0.28rem 0.55rem;
		font-size: 0.76rem;
		font-weight: 500;
		color: var(--text-muted);
		cursor: pointer;
		transition:
			background-color 150ms ease,
			color 150ms ease;
	}

	.seg-btn:last-child {
		border-inline-end: 0;
	}

	.seg-btn:hover:not(:disabled) {
		color: var(--text);
		background: var(--surface-subtle);
	}

	.seg-btn[aria-pressed='true'] {
		color: var(--text);
		background: var(--surface-subtle);
		font-weight: 600;
	}

	.seg-btn[data-kind='nueva'][aria-pressed='true'] {
		background: var(--nueva-bg);
		color: var(--nueva-fg);
	}

	.seg-btn[data-kind='postulada'][aria-pressed='true'] {
		background: var(--postulada-bg);
		color: var(--postulada-fg);
	}

	.seg-btn[data-kind='descartada'][aria-pressed='true'] {
		background: var(--descartada-bg);
		color: var(--descartada-fg);
	}

	.seg-btn[data-kind='entrevista'][aria-pressed='true'] {
		background: var(--entrevista-bg);
		color: var(--entrevista-fg);
	}

	.seg-btn:disabled {
		opacity: 0.6;
		cursor: wait;
	}

	.foot-right {
		display: flex;
		align-items: center;
		gap: 0.65rem;
	}

	.note-mark {
		font-size: 0.74rem;
		color: var(--text-muted);
	}

	.ext-link {
		font-size: 0.8rem;
		font-weight: 500;
		color: var(--accent);
		text-decoration: none;
		white-space: nowrap;
	}

	.ext-link:hover {
		text-decoration: underline;
		text-underline-offset: 2px;
	}

	@media (max-width: 600px) {
		.card-head {
			flex-direction: column;
			gap: 0.25rem;
		}
	}
</style>
