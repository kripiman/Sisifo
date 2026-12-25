<script lang="ts">
	import type { Listing } from './api.ts';
	import { formatAbsoluteDate, formatOrigin, formatRelativeDate, formatSource } from './format.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import ListaEmpresa from './ListaEmpresa.svelte';

	interface Props {
		oferta: Listing;
		empresaNorm: string | null;
		onEmpresaChanged: () => void;
	}

	let { oferta, empresaNorm, onEmpresaChanged }: Props = $props();

	const t = $derived(textos().detalle.pie);
</script>

<footer class="sheet-footer">
	<dl class="meta-footer">
		<div>
			<dt>{t.fuente}</dt>
			<dd>
				{oferta.is_original
					? t.fuenteOriginal(formatSource(oferta.source))
					: formatSource(oferta.source)}
			</dd>
		</div>
		<div>
			<dt>{t.origen}</dt>
			<dd>{formatOrigin(oferta.origin)}</dd>
		</div>
		{#if oferta.posted_at}
			<div>
				<dt>{t.publicada}</dt>
				<dd class="num" title={formatAbsoluteDate(oferta.posted_at)}>
					{formatRelativeDate(oferta.posted_at)} ({formatAbsoluteDate(oferta.posted_at)})
				</dd>
			</div>
		{/if}
		{#if oferta.expires_at}
			<div>
				<dt>{t.vence}</dt>
				<dd class="num">{formatAbsoluteDate(oferta.expires_at)}</dd>
			</div>
		{/if}
		{#if oferta.applied_at}
			<div>
				<dt>{t.postulada}</dt>
				<dd class="num">{formatAbsoluteDate(oferta.applied_at)}</dd>
			</div>
		{/if}
		{#if oferta.first_seen}
			<div>
				<dt>{t.detectada}</dt>
				<dd class="num">{formatAbsoluteDate(oferta.first_seen)}</dd>
			</div>
		{/if}
		{#if oferta.last_seen}
			<div>
				<dt>{t.ultimaDeteccion}</dt>
				<dd class="num">{formatAbsoluteDate(oferta.last_seen)}</dd>
			</div>
		{/if}
		{#if oferta.matched_keywords.length > 0}
			<div class="meta-wide">
				<dt>{t.palabrasClave}</dt>
				<dd>{oferta.matched_keywords.join(', ')}</dd>
			</div>
		{/if}
	</dl>

	{#if empresaNorm && oferta.company}
		<section class="footer-empresa" aria-labelledby="empresa-titulo">
			<h3 id="empresa-titulo">{t.empresa}</h3>
			<ListaEmpresa empresa={oferta.company} {empresaNorm} onChanged={onEmpresaChanged} />
		</section>
	{/if}
</footer>

<style>
	.sheet-footer {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}

	.meta-footer {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr));
		gap: 0.75rem 1rem;
		margin: 0;
		padding-block: 1rem;
		min-width: 0;
	}

	.meta-footer > div {
		min-width: 0;
	}

	.meta-footer dt {
		font-size: var(--text-xs);
		color: var(--text-muted);
		margin-block-end: 0.125rem;
	}

	.meta-footer dd {
		margin: 0;
		font-size: var(--text-sm);
		overflow-wrap: anywhere;
	}

	.meta-wide {
		grid-column: 1 / -1;
	}

	.footer-empresa {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		padding-block: 1rem;
		border-block-start: 1px solid var(--border);
		min-width: 0;
	}

	.footer-empresa h3 {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text);
	}
</style>
