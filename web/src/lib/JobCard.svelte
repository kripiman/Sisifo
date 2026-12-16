<script lang="ts">
	import type { Listing, ListingStatus } from './api.ts';
	import { abrirExterno } from './externo.ts';
	import {
		formatAbsoluteDate,
		formatDriverLicense,
		formatLocation,
		formatModality,
		formatRelativeDate,
		formatSalary,
		formatSalaryRefClp,
		formatSource,
		formatYears,
		hasSalary,
		normalizarEmpresa
	} from './format.ts';
	import StationLine from './StationLine.svelte';

	interface Props {
		listing: Listing;
		showFilterReason?: boolean;
		busy?: boolean;
		onOpen: (listing: Listing) => void;
		onStatusChange: (listing: Listing, status: ListingStatus) => void;
		onRescatar?: (listing: Listing) => void;
		onFocusCard?: () => void;
		registerFocusTarget?: (el: HTMLButtonElement | null) => void;
	}

	let {
		listing,
		showFilterReason = false,
		busy = false,
		onOpen,
		onStatusChange,
		onRescatar,
		onFocusCard,
		registerFocusTarget
	}: Props = $props();

	let titleBtn: HTMLButtonElement | null = $state(null);

	$effect(() => {
		registerFocusTarget?.(titleBtn);
		return () => registerFocusTarget?.(null);
	});

	const POSTULADA_O_POSTERIOR: readonly ListingStatus[] = [
		'postulada',
		'entrevista',
		'oferta',
		'aceptada',
		'rechazada'
	];

	const rawLocationText = $derived(formatLocation(listing.city, listing.region));
	const modalityText = $derived(formatModality(listing.modality));
	const locationText = $derived(
		rawLocationText &&
			modalityText &&
			normalizarEmpresa(rawLocationText) === normalizarEmpresa(modalityText)
			? null
			: rawLocationText
	);
	const shiftText = $derived(listing.shift ? `Turno ${listing.shift}` : null);
	const sourceLabel = $derived(formatSource(listing.source));
	const showYaPostulaste = $derived(
		listing.postulaste_empresa && !POSTULADA_O_POSTERIOR.includes(listing.status)
	);
	const dateIso = $derived(listing.posted_at ?? listing.first_seen);
	const hasMetaLeft = $derived(
		Boolean(listing.company || locationText || modalityText || shiftText)
	);
	const hasMetaRow = $derived(hasMetaLeft || Boolean(dateIso));
	const salaryText = $derived(formatSalary(listing));
	const salaryKnown = $derived(hasSalary(listing));
	const salaryRef = $derived(formatSalaryRefClp(listing));
	const noteText = $derived(listing.notes?.trim() ?? '');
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
		<span class="salary num" class:muted={!salaryKnown}>
			{salaryText}
			{#if salaryRef}
				<span class="salary-ref">{salaryRef}</span>
			{/if}
		</span>
	</div>

	{#if hasMetaRow}
		<div class="meta-row">
			{#if hasMetaLeft}
				<div class="meta-items">
					{#if listing.company}
						<span class="company">{listing.company}</span>
					{/if}
					{#if locationText}
						<span class="meta-item">
							<svg
								class="icon"
								viewBox="0 0 16 16"
								fill="none"
								stroke="currentColor"
								stroke-width="1.5"
								stroke-linecap="round"
								stroke-linejoin="round"
								aria-hidden="true"
							>
								<path d="M8 14s4.5-4.1 4.5-7.75a4.5 4.5 0 1 0-9 0C3.5 9.9 8 14 8 14Z" />
								<circle cx="8" cy="6.25" r="1.5" />
							</svg>
							<span>{locationText}</span>
						</span>
					{/if}
					{#if modalityText}
						<span class="meta-item">{modalityText}</span>
					{/if}
					{#if shiftText}
						<span class="meta-item">{shiftText}</span>
					{/if}
				</div>
			{/if}
			{#if dateIso}
				<time class="date num" datetime={dateIso} title={formatAbsoluteDate(dateIso)}>
					{formatRelativeDate(dateIso)}
				</time>
			{/if}
		</div>
	{/if}

	{#if showFilterReason && listing.filter_reason}
		<p class="filter-reason">
			<svg
				class="icon"
				viewBox="0 0 16 16"
				fill="none"
				stroke="currentColor"
				stroke-width="1.5"
				stroke-linecap="round"
				stroke-linejoin="round"
				aria-hidden="true"
			>
				<path d="M2 3h12l-4.5 5.25v4.25l-3 1.5V8.25L2 3Z" />
			</svg>
			<span>
				<strong class="filter-reason-label">Descartada por filtro:</strong>
				{listing.filter_reason}
			</span>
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
				<li class="chip num">{formatYears(listing.requirements.years_experience)}</li>
			{/if}
			{#if listing.requirements.english}
				<li class="chip">Inglés</li>
			{/if}
			{#if listing.requirements.high_altitude}
				<li class="chip">Altura geográfica</li>
			{/if}
		</ul>
	{/if}

	<div class="card-foot">
		<div class="foot-line">
			<StationLine
				status={listing.status}
				filtered={listing.filtered}
				{busy}
				size="sm"
				onChange={(s) => onStatusChange(listing, s)}
				onRescatar={onRescatar ? () => onRescatar(listing) : undefined}
				onMore={() => onOpen(listing)}
			/>
		</div>

		<div class="foot-right">
			<span class="source-meta">
				<span>en {sourceLabel}</span>
				{#if listing.is_original}
					<span class="original-mark">original</span>
				{/if}
			</span>

			{#if showYaPostulaste}
				<span class="empresa-mark">
					<svg
						class="icon"
						viewBox="0 0 16 16"
						fill="none"
						stroke="currentColor"
						stroke-width="1.5"
						stroke-linecap="round"
						stroke-linejoin="round"
						aria-hidden="true"
					>
						<path d="m3 8.5 3.25 3.25L13 4.5" />
					</svg>
					<span>Ya postulaste aquí</span>
				</span>
			{/if}

			{#if noteText}
				<span class="note-mark" title={noteText}>
					<svg
						class="icon"
						viewBox="0 0 16 16"
						fill="none"
						stroke="currentColor"
						stroke-width="1.5"
						stroke-linecap="round"
						stroke-linejoin="round"
						aria-hidden="true"
					>
						<path d="M3.5 2.5h9a1 1 0 0 1 1 1v6.25L10.25 13H3.5a1 1 0 0 1-1-1V3.5a1 1 0 0 1 1-1Z" />
						<path d="M10 13V9.5h3.5" />
					</svg>
					<span>Con nota</span>
				</span>
			{/if}

			<a
				class="ext-link"
				href={listing.url}
				target="_blank"
				rel="noopener noreferrer"
				onclick={(e) => abrirExterno(e, listing.url)}
			>
				<span>Ver aviso</span>
				<svg
					class="icon"
					viewBox="0 0 16 16"
					fill="none"
					stroke="currentColor"
					stroke-width="1.5"
					stroke-linecap="round"
					stroke-linejoin="round"
					aria-hidden="true"
				>
					<path d="M6.5 3.5H3.5a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1v-3" />
					<path d="M9.5 2.5h4v4" />
					<path d="M7.5 8.5 13.5 2.5" />
				</svg>
			</a>
		</div>
	</div>
</article>

<style>
	.card {
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		padding: 1rem 1.25rem;
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		min-width: 0;
		container-type: inline-size;
		transition: border-color var(--dur-1) ease;
	}

	.card:hover {
		border-color: var(--border-strong);
	}

	.card:focus-within {
		border-color: var(--accent);
	}

	.card:is([data-status='descartada'], [data-status='rechazada'], [data-status='cerrada'])
		:is(.card-title, .salary) {
		color: var(--text-muted);
	}

	.card:is([data-status='descartada'], [data-status='rechazada'], [data-status='cerrada'])
		.card-title:hover {
		color: var(--text);
	}

	.card-head {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: start;
		gap: 0.25rem 1.5rem;
	}

	.title-wrap {
		margin: 0;
		font-size: var(--text-lg);
		font-weight: 750;
		line-height: 1.25;
		min-width: 0;
	}

	.card-title {
		display: block;
		max-inline-size: 100%;
		background: none;
		border: 0;
		padding: 0;
		text-align: left;
		color: var(--text);
		cursor: pointer;
		font: inherit;
		border-radius: 3px;
		overflow-wrap: break-word;
		transition: color var(--dur-1) ease;
	}

	.card-title:hover {
		color: var(--accent);
		text-decoration: underline;
		text-underline-offset: 0.2em;
		text-decoration-thickness: 1.5px;
	}

	.salary {
		font-size: var(--text-lg);
		font-weight: 700;
		line-height: 1.25;
		color: var(--text);
		text-align: right;
		justify-self: end;
		white-space: nowrap;
	}

	.salary-ref {
		display: block;
		font-size: var(--text-sm);
		font-weight: 400;
		color: var(--text-muted);
	}

	.salary.muted {
		font-size: var(--text-sm);
		font-weight: 400;
		color: var(--text-muted);
	}

	.meta-row {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 0.3rem 1rem;
		flex-wrap: wrap;
		font-size: var(--text-sm);
		color: var(--text-muted);
		min-width: 0;
	}

	.meta-items {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		column-gap: 1rem;
		row-gap: 0.25rem;
		min-width: 0;
	}

	.company {
		font-weight: 500;
		color: var(--text);
		overflow-wrap: break-word;
	}

	.meta-item {
		display: inline-flex;
		align-items: center;
		gap: 0.3rem;
		color: var(--text-muted);
	}

	.date {
		margin-inline-start: auto;
		font-size: var(--text-xs);
		color: var(--text-muted);
		white-space: nowrap;
	}

	.filter-reason {
		margin: 0.1rem 0 0;
		padding: 0.45rem 0.7rem;
		background: var(--descartada-bg);
		border: 1px solid var(--descartada-border);
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		color: var(--descartada-fg);
		display: flex;
		align-items: flex-start;
		gap: 0.45rem;
		overflow-wrap: break-word;
	}

	.filter-reason .icon {
		margin-top: 0.18em;
	}

	.filter-reason-label {
		font-weight: 600;
	}

	.chips {
		display: flex;
		flex-wrap: wrap;
		gap: 0.4rem;
		margin: 0.1rem 0 0;
		padding: 0;
		list-style: none;
	}

	.chip {
		padding: 0.18rem 0.65rem;
		font-size: var(--text-xs);
		font-weight: 500;
		line-height: 1.35;
		border-radius: var(--radius-pill);
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		color: var(--text);
	}

	.chip-warn {
		background: var(--entrevista-bg);
		border-color: var(--entrevista-border);
		color: var(--entrevista-fg);
	}

	.chip-risk {
		background: var(--risk-bg);
		border-color: var(--risk-border);
		color: var(--risk-fg);
	}

	.card-foot {
		display: flex;
		flex-direction: column;
		align-items: stretch;
		gap: 0.75rem 1.25rem;
		margin-top: 0.15rem;
		padding-top: 0.65rem;
		border-top: 1px solid var(--border);
	}

	.foot-line {
		min-width: 0;
	}

	.foot-right {
		display: flex;
		align-items: center;
		justify-content: flex-start;
		flex-wrap: wrap;
		gap: 0.45rem 0.9rem;
		min-width: 0;
	}

	.foot-right .ext-link {
		margin-inline-start: auto;
	}

	.source-meta {
		display: inline-flex;
		align-items: baseline;
		gap: 0.4rem;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.original-mark {
		font-weight: 600;
		color: var(--accent);
	}

	.empresa-mark {
		display: inline-flex;
		align-items: center;
		gap: 0.3rem;
		padding: 0.12rem 0.6rem;
		font-size: var(--text-xs);
		font-weight: 600;
		border-radius: var(--radius-pill);
		background: var(--postulada-bg);
		border: 1px solid var(--postulada-border);
		color: var(--postulada-fg);
	}

	.note-mark {
		display: inline-flex;
		align-items: center;
		gap: 0.3rem;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.ext-link {
		display: inline-flex;
		align-items: center;
		gap: 0.3rem;
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--accent);
		text-decoration: none;
		white-space: nowrap;
		border-radius: 3px;
		transition: color var(--dur-1) ease;
	}

	.ext-link:hover {
		color: var(--accent-hover);
		text-decoration: underline;
		text-underline-offset: 0.2em;
		text-decoration-thickness: 1.5px;
	}

	.icon {
		width: 0.95em;
		height: 0.95em;
		flex: none;
	}

	@media (prefers-reduced-motion: no-preference) {
		.ext-link {
			transition:
				color var(--dur-1) ease,
				scale var(--dur-1) var(--ease-out);
		}

		.ext-link:active {
			scale: 0.97;
		}

		.ext-link .icon {
			transition: translate var(--dur-1) var(--ease-out);
		}

		.ext-link:hover .icon {
			translate: 1px -1px;
		}
	}

	@media (pointer: coarse) {
		.card-title {
			display: flex;
			align-items: flex-start;
			inline-size: 100%;
			min-block-size: 2.75rem;
		}

		.ext-link {
			min-block-size: 2.75rem;
			padding-inline: 0.25rem;
		}
	}

	@media (max-width: 600px) {
		.card {
			padding: 0.9rem 1rem;
		}

		.card-head {
			grid-template-columns: 1fr;
			gap: 0.25rem;
		}

		.salary {
			text-align: left;
			justify-self: start;
		}

		.date {
			margin-inline-start: 0;
		}

		.card-foot {
			flex-direction: column;
			align-items: stretch;
			gap: 0.7rem;
		}

		.foot-line {
			flex: none;
			width: 100%;
		}

		.foot-right {
			justify-content: flex-start;
			width: 100%;
		}

		.ext-link {
			margin-inline-start: auto;
		}
	}
</style>
