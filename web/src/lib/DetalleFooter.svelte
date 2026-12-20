<script lang="ts">
	import type { Listing } from './api.ts';
	import { formatAbsoluteDate, formatOrigin, formatRelativeDate, formatSource } from './format.ts';
	import ListaEmpresa from './ListaEmpresa.svelte';

	interface Props {
		oferta: Listing;
		empresaListable: boolean;
		onEmpresaChanged: () => void;
	}

	let { oferta, empresaListable, onEmpresaChanged }: Props = $props();
</script>

<footer class="sheet-footer">
	<dl class="meta-footer">
		<div>
			<dt>Fuente</dt>
			<dd>
				{formatSource(oferta.source)}{oferta.is_original ? ' (original)' : ''}
			</dd>
		</div>
		<div>
			<dt>Origen</dt>
			<dd>{formatOrigin(oferta.origin)}</dd>
		</div>
		{#if oferta.posted_at}
			<div>
				<dt>Publicada</dt>
				<dd class="num" title={formatAbsoluteDate(oferta.posted_at)}>
					{formatRelativeDate(oferta.posted_at)} ({formatAbsoluteDate(oferta.posted_at)})
				</dd>
			</div>
		{/if}
		{#if oferta.expires_at}
			<div>
				<dt>Vence</dt>
				<dd class="num">{formatAbsoluteDate(oferta.expires_at)}</dd>
			</div>
		{/if}
		{#if oferta.applied_at}
			<div>
				<dt>Postulada</dt>
				<dd class="num">{formatAbsoluteDate(oferta.applied_at)}</dd>
			</div>
		{/if}
		{#if oferta.first_seen}
			<div>
				<dt>Detectada</dt>
				<dd class="num">{formatAbsoluteDate(oferta.first_seen)}</dd>
			</div>
		{/if}
		{#if oferta.last_seen}
			<div>
				<dt>Última vista</dt>
				<dd class="num">{formatAbsoluteDate(oferta.last_seen)}</dd>
			</div>
		{/if}
		{#if oferta.matched_keywords.length > 0}
			<div class="meta-wide">
				<dt>Palabras clave</dt>
				<dd>{oferta.matched_keywords.join(', ')}</dd>
			</div>
		{/if}
	</dl>

	{#if empresaListable && oferta.company}
		<section class="footer-empresa" aria-labelledby="empresa-titulo">
			<h3 id="empresa-titulo">Empresa</h3>
			<ListaEmpresa empresa={oferta.company} onChanged={onEmpresaChanged} />
		</section>
	{/if}
</footer>

<style>
	.sheet-footer {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
		padding-top: 1.25rem;
		border-top: 1px solid var(--border);
		min-width: 0;
	}

	.meta-footer {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr));
		gap: 0.75rem 1.25rem;
		margin: 0;
		min-width: 0;
	}

	.meta-footer > div {
		min-width: 0;
	}

	.meta-footer dt {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
		margin-bottom: 0.15rem;
	}

	.meta-footer dd {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text);
		overflow-wrap: anywhere;
	}

	.meta-wide {
		grid-column: 1 / -1;
	}

	.footer-empresa {
		display: flex;
		flex-direction: column;
		gap: 0.55rem;
		padding-top: 1rem;
		border-top: 1px solid var(--border);
		min-width: 0;
	}

	.footer-empresa h3 {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 700;
		color: var(--text);
	}
</style>
