<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { Listing, OtherSource, PostulacionEmpresa } from './api.ts';
	import { abrirExterno } from './externo.ts';
	import {
		formatAbsoluteDate,
		formatDriverLicense,
		formatLocation,
		formatModality,
		formatSalary,
		formatSalaryRefClp,
		formatSource,
		formatYears,
		hasSalary,
		normalizarEmpresa,
		STATUS_LABELS
	} from './format.ts';

	let {
		oferta,
		postulacionesEmpresa,
		otherSources,
		loading,
		onOpenOther,
		estaciones
	}: {
		oferta: Listing;
		postulacionesEmpresa: PostulacionEmpresa[];
		otherSources: OtherSource[];
		loading: boolean;
		onOpenOther: (id: number) => void;
		estaciones: Snippet;
	} = $props();

	const salaryKnown = $derived(hasSalary(oferta));
	const salaryRef = $derived(formatSalaryRefClp(oferta));
	const locationText = $derived(formatLocation(oferta.city, oferta.region));
	const modalityText = $derived(formatModality(oferta.modality));
	const sameLocationModality = $derived(
		Boolean(
			locationText &&
				modalityText &&
				normalizarEmpresa(locationText) === normalizarEmpresa(modalityText)
		)
	);
	const lugarModalidad = $derived.by(() => {
		if (locationText && modalityText) {
			if (sameLocationModality) return modalityText;
			return `${locationText}, ${modalityText.toLowerCase()}`;
		}
		return locationText ?? modalityText;
	});
	const lugarModalidadLabel = $derived(
		locationText && modalityText && !sameLocationModality
			? 'Lugar y modalidad'
			: locationText && !sameLocationModality
				? 'Lugar'
				: 'Modalidad'
	);
	const turnoContrato = $derived.by(() => {
		const partes = [oferta.shift?.trim(), oferta.contract_type?.trim()].filter(
			(v): v is string => Boolean(v)
		);
		return partes.length > 0 ? partes.join(', ') : null;
	});
	const turnoContratoLabel = $derived(
		oferta.shift && oferta.contract_type
			? 'Turno y contrato'
			: oferta.shift
				? 'Turno'
				: 'Contrato'
	);
	const hasRequirements = $derived(
		Boolean(
			oferta.requirements.driver_license ||
				oferta.requirements.years_experience !== null ||
				oferta.requirements.english ||
				oferta.requirements.degree_required ||
				oferta.requirements.high_altitude
		)
	);
</script>

<section class="anden" aria-label="Resumen de la oferta">
	{@render estaciones()}

	<dl class="anden-datos">
		<div class="anden-dato">
			<dt>Sueldo</dt>
			<dd
				class="num"
				class:salary-value={salaryKnown}
				class:salary-muted={!salaryKnown}
			>
				{formatSalary(oferta)}
				{#if salaryRef}
					<span class="salary-ref">{salaryRef}</span>
					<span class="salary-note">
						Conversión aproximada; el aviso puede informar sueldo bruto o líquido.
					</span>
				{/if}
			</dd>
		</div>
		{#if lugarModalidad}
			<div class="anden-dato">
				<dt>{lugarModalidadLabel}</dt>
				<dd>{lugarModalidad}</dd>
			</div>
		{/if}
		{#if turnoContrato}
			<div class="anden-dato">
				<dt>{turnoContratoLabel}</dt>
				<dd class:num={Boolean(oferta.shift)}>{turnoContrato}</dd>
			</div>
		{/if}
	</dl>

	{#if hasRequirements}
		<ul class="req-list" aria-label="Requisitos detectados">
			{#if oferta.requirements.driver_license}
				<li
					class="pill"
					class:pill-risk={oferta.requirements.driver_license === 'excluyente'}
					class:pill-warn={oferta.requirements.driver_license === 'deseable'}
				>
					{formatDriverLicense(oferta.requirements.driver_license)}
				</li>
			{/if}
			{#if oferta.requirements.years_experience !== null}
				<li class="pill num">{formatYears(oferta.requirements.years_experience)}</li>
			{/if}
			{#if oferta.requirements.english}
				<li class="pill">Inglés</li>
			{/if}
			{#if oferta.requirements.degree_required}
				<li class="pill">Título técnico/profesional</li>
			{/if}
			{#if oferta.requirements.high_altitude}
				<li class="pill">Altura geográfica</li>
			{/if}
		</ul>
	{/if}

	{#if oferta.filtered && oferta.filter_reason}
		<p class="risk-note">
			<strong>Descartada por filtro:</strong> {oferta.filter_reason}
		</p>
	{/if}
</section>

{#if postulacionesEmpresa.length > 0}
	<section class="aviso-empresa" aria-labelledby="aviso-empresa-titulo">
		<h3 id="aviso-empresa-titulo">Ya postulaste a esta empresa</h3>
		<ul>
			{#each postulacionesEmpresa as previa (previa.id)}
				<li>
					<button type="button" class="aviso-link" onclick={() => onOpenOther(previa.id)}>
						{previa.title}
					</button>
					<span class="aviso-meta">
						{STATUS_LABELS[previa.status] ?? previa.status}, {formatSource(previa.source)},
						<span class="num">{formatAbsoluteDate(previa.applied_at)}</span>
					</span>
				</li>
			{/each}
		</ul>
	</section>
{/if}

<section class="block">
	<h3>Descripción</h3>
	{#if oferta.description}
		<div class="description">{oferta.description}</div>
	{:else if loading}
		<p class="muted">Cargando descripción...</p>
	{:else}
		<p class="muted">Sin descripción disponible.</p>
	{/if}
</section>

<section class="block">
	<h3>Otras fuentes de esta oferta</h3>
	{#if loading}
		<p class="muted">Buscando duplicados...</p>
	{:else if otherSources.length === 0}
		<p class="muted">No se encontraron publicaciones en otras fuentes.</p>
	{:else}
		<ul class="transfers">
			{#each otherSources as other (other.id)}
				<li class="transfer-stop">
					<span class="transfer-node" aria-hidden="true"></span>
					<div class="transfer-info">
						<span class="transfer-source">{formatSource(other.source)}</span>
						<a
							class="transfer-link"
							href={other.url}
							target="_blank"
							rel="noopener noreferrer"
							onclick={(e) => abrirExterno(e, other.url)}
						>
							{other.title}
						</a>
					</div>
				</li>
			{/each}
		</ul>
	{/if}
</section>

<style>
	.anden {
		display: flex;
		flex-direction: column;
		gap: 1rem;
		padding-bottom: 1.25rem;
		border-bottom: 1px solid var(--border);
		min-width: 0;
	}

	.anden-datos {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 9.5rem), 1fr));
		gap: 0.75rem 1.25rem;
		margin: 0;
		padding-top: 0.85rem;
		border-top: 1px solid var(--border);
		min-width: 0;
	}

	.anden-dato {
		min-width: 0;
	}

	.anden-datos dt {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
		margin-bottom: 0.15rem;
	}

	.anden-datos dd {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text);
		overflow-wrap: anywhere;
	}

	.anden-datos dd.salary-value {
		font-size: var(--text-md);
		font-weight: 700;
		color: var(--text);
	}

	.anden-datos dd.salary-muted {
		font-weight: 400;
		color: var(--text-muted);
	}

	.salary-ref,
	.salary-note {
		display: block;
		font-size: var(--text-sm);
		font-weight: 400;
		color: var(--text-muted);
	}

	.salary-note {
		margin-top: 0.15rem;
		font-size: var(--text-xs);
	}

	.risk-note {
		margin: 0;
		padding: 0.45rem 0.7rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}

	.req-list {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-wrap: wrap;
		gap: 0.4rem;
	}

	.pill {
		display: inline-flex;
		align-items: center;
		padding: 0.2rem 0.65rem;
		font-size: var(--text-xs);
		font-weight: 500;
		line-height: 1.3;
		border-radius: var(--radius-pill);
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		color: var(--text);
	}

	.pill-warn {
		background: var(--entrevista-bg);
		border-color: var(--entrevista-border);
		color: var(--entrevista-fg);
	}

	.pill-risk {
		background: var(--risk-bg);
		border-color: var(--risk-border);
		color: var(--risk-fg);
	}

	.aviso-empresa {
		padding: 0.75rem 0.95rem;
		background: var(--postulada-bg);
		border: 1px solid var(--postulada-border);
		border-radius: var(--radius-sm);
		color: var(--postulada-fg);
	}

	.aviso-empresa h3 {
		margin: 0 0 0.4rem;
		font-size: var(--text-sm);
		font-weight: 700;
	}

	.aviso-empresa ul {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 0.4rem;
	}

	.aviso-empresa li {
		display: flex;
		flex-direction: column;
		gap: 0.1rem;
		min-width: 0;
		font-size: var(--text-sm);
	}

	.aviso-link {
		align-self: flex-start;
		padding: 0;
		background: none;
		border: 0;
		font: inherit;
		font-weight: 600;
		color: inherit;
		text-align: left;
		text-decoration: underline;
		text-underline-offset: 0.2em;
		cursor: pointer;
		overflow-wrap: anywhere;
	}

	.aviso-link:hover {
		text-decoration-thickness: 2px;
	}

	.aviso-meta {
		font-size: var(--text-xs);
	}

	.block {
		min-width: 0;
	}

	.block h3 {
		margin: 0 0 0.65rem;
		font-size: var(--text-md);
		font-weight: 700;
		line-height: 1.3;
		color: var(--text);
	}

	.description {
		max-inline-size: 70ch;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
		font-size: var(--text-sm);
		line-height: 1.65;
		color: var(--text);
	}

	.transfers {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
	}

	.transfer-stop {
		position: relative;
		display: grid;
		grid-template-columns: 14px minmax(0, 1fr);
		gap: 0.75rem;
		align-items: start;
		padding-bottom: 0.95rem;
	}

	.transfer-stop:last-child {
		padding-bottom: 0;
	}

	.transfer-stop:not(:last-child)::before {
		content: '';
		position: absolute;
		inset-inline-start: 5.5px;
		inset-block-start: calc(0.2rem + 7px);
		inset-block-end: calc(-0.2rem - 7px);
		inline-size: 3px;
		background: var(--border-strong);
	}

	.transfer-node {
		position: relative;
		z-index: 1;
		margin-top: 0.2rem;
		inline-size: 14px;
		block-size: 14px;
		border-radius: 50%;
		border: 3px solid var(--text);
		background: var(--surface);
	}

	.transfer-info {
		display: flex;
		flex-direction: column;
		gap: 0.12rem;
		min-width: 0;
	}

	.transfer-source {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text);
		line-height: 1.35;
	}

	.transfer-link {
		font-size: var(--text-sm);
		color: var(--accent);
		overflow-wrap: anywhere;
		line-height: 1.4;
	}

	.transfer-link:hover {
		text-decoration-thickness: 2px;
	}

	@media (pointer: coarse) {
		.transfer-link {
			display: inline-block;
			padding-block: 0.25rem;
		}

		.aviso-link {
			min-block-size: 2.75rem;
		}
	}

	.muted {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
	}
</style>
