<script lang="ts">
	import type { Listing, OtherSource, PostulacionEmpresa } from './api.ts';
	import { abrirExterno } from './externo.ts';
	import { esTurno } from './filaDatos.ts';
	import { formatAbsoluteDate, formatDriverLicense, formatSource, formatYears } from './format.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import { textoServidor } from './i18n/servidor.ts';

	let {
		oferta,
		postulacionesEmpresa,
		otherSources,
		loading,
		onOpenOther
	}: {
		oferta: Listing;
		postulacionesEmpresa: PostulacionEmpresa[];
		/** `null`: no se pudieron leer. */
		otherSources: OtherSource[] | null;
		loading: boolean;
		onOpenOther: (id: number) => void;
	} = $props();

	const { detalle, comun } = $derived(textos());
	const t = $derived(detalle.meta);

	const turnoContrato = $derived.by(() => {
		const partes = [oferta.shift?.trim(), oferta.contract_type?.trim()].filter((v): v is string =>
			Boolean(v)
		);
		return partes.length > 0 ? partes.join(', ') : null;
	});
	const turnoContratoLabel = $derived.by(() => {
		if (!oferta.shift) return t.contrato;
		if (esTurno(oferta.shift)) return oferta.contract_type ? t.turnoYContrato : t.turno;
		return oferta.contract_type ? t.jornadaYContrato : t.jornada;
	});
	const hasRequirements = $derived(
		Boolean(
			oferta.requirements.driver_license ||
			oferta.requirements.years_experience !== null ||
			oferta.requirements.english ||
			oferta.requirements.degree_required ||
			oferta.requirements.high_altitude
		)
	);
	const motivoFiltro = $derived(
		oferta.filtered && oferta.filter_reason ? textoServidor(oferta.filter_reason) : null
	);
	const sinVerificar = $derived(oferta.verificada === false);
	const hayResumen = $derived(
		Boolean(turnoContrato || hasRequirements || motivoFiltro || sinVerificar)
	);
</script>

{#if hayResumen}
	<section class="seccion" aria-label={t.resumen}>
		{#if turnoContrato}
			<dl class="dato">
				<dt>{turnoContratoLabel}</dt>
				<dd class:num={Boolean(oferta.shift)}>{turnoContrato}</dd>
			</dl>
		{/if}

		{#if hasRequirements}
			<ul class="requisitos" aria-label={t.requisitos}>
				{#if oferta.requirements.driver_license}
					<li class:riesgo={oferta.requirements.driver_license === 'excluyente'}>
						{formatDriverLicense(oferta.requirements.driver_license)}
					</li>
				{/if}
				{#if oferta.requirements.years_experience !== null}
					<li class="num">{formatYears(oferta.requirements.years_experience)}</li>
				{/if}
				{#if oferta.requirements.english}
					<li>{t.ingles}</li>
				{/if}
				{#if oferta.requirements.degree_required}
					<li>{t.tituloProfesional}</li>
				{/if}
				{#if oferta.requirements.high_altitude}
					<li>{t.alturaGeografica}</li>
				{/if}
			</ul>
		{/if}

		{#if motivoFiltro}
			<p class="aviso-riesgo">
				<strong>{t.descartadaPorFiltro}</strong>
				{motivoFiltro}
			</p>
		{/if}

		{#if sinVerificar}
			<p class="aviso-riesgo">
				<strong>{t.sinVerificar.titulo}</strong>
				{t.sinVerificar.texto}
			</p>
		{/if}
	</section>
{/if}

{#if postulacionesEmpresa.length > 0}
	<section class="seccion" aria-labelledby="aviso-empresa-titulo">
		<h3 id="aviso-empresa-titulo">{t.yaPostulaste}</h3>
		<ul class="lista">
			{#each postulacionesEmpresa as previa (previa.id)}
				<li>
					<button type="button" class="enlace" onclick={() => onOpenOther(previa.id)}>
						{previa.title}
					</button>
					<span class="aviso-meta">
						{comun.estados[previa.status] ?? previa.status}, {formatSource(previa.source)},
						<span class="num">{formatAbsoluteDate(previa.applied_at)}</span>
					</span>
				</li>
			{/each}
		</ul>
	</section>
{/if}

<section class="seccion">
	<h3>{t.descripcion}</h3>
	{#if oferta.description}
		<div class="descripcion">{oferta.description}</div>
	{:else if loading}
		<p class="muted">{t.cargandoDescripcion}</p>
	{:else}
		<p class="muted">{t.sinDescripcion}</p>
	{/if}
</section>

<section class="seccion">
	<h3>{t.otrasFuentes}</h3>
	{#if loading}
		<p class="muted">{t.buscandoOtras}</p>
	{:else if otherSources === null}
		<p class="muted">{t.errorOtras}</p>
	{:else if otherSources.length === 0}
		<p class="muted">{t.sinOtras}</p>
	{:else}
		<ul class="lista">
			{#each otherSources as other (other.id)}
				<li>
					<span class="fuente">{formatSource(other.source)}</span>
					<a
						class="enlace"
						href={other.url}
						target="_blank"
						rel="noopener noreferrer"
						onclick={(e) => abrirExterno(e, other.url)}
					>
						{other.title}
					</a>
				</li>
			{/each}
		</ul>
	{/if}
</section>

<style>
	.seccion {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		min-width: 0;
		padding-block: 1rem;
		border-block-end: 1px solid var(--border);
	}

	h3 {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 600;
		line-height: 1.3;
		color: var(--text);
	}

	.dato {
		display: flex;
		flex-wrap: wrap;
		gap: 0 0.5rem;
		margin: 0;
		font-size: var(--text-sm);
	}

	.dato dt {
		color: var(--text-muted);
	}

	.dato dd {
		margin: 0;
		font-weight: 500;
		overflow-wrap: anywhere;
	}

	.requisitos {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 1rem;
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: var(--text-sm);
	}

	.requisitos .riesgo {
		color: var(--risk-fg);
		font-weight: 600;
	}

	.aviso-riesgo {
		margin: 0;
		padding: 0.5rem 0.75rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		font-size: var(--text-sm);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}

	.lista {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.lista li {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
		min-width: 0;
		font-size: var(--text-sm);
	}

	.fuente {
		font-weight: 600;
	}

	.enlace {
		align-self: flex-start;
		padding: 0;
		background: none;
		border: 0;
		font: inherit;
		color: var(--accent);
		text-align: start;
		text-decoration: underline;
		text-underline-offset: 0.2em;
		text-decoration-thickness: 1px;
		cursor: pointer;
		overflow-wrap: anywhere;
	}

	.enlace:hover {
		text-decoration-thickness: 2px;
	}

	.aviso-meta {
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.descripcion {
		max-inline-size: 70ch;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
		font-size: var(--text-md);
		line-height: 1.55;
	}

	.muted {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
	}

	@media (pointer: coarse) {
		.enlace {
			display: inline-block;
			padding-block: 0.5rem;
		}
	}
</style>
