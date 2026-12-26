<script lang="ts">
	import { conexion } from './conexion.svelte.ts';
	import { descargar, type Descarga } from './externo.ts';
	import {
		fetchDocumentos,
		pesoLegible,
		tipoDocumento,
		urlDocumento,
		type Documento
	} from './documentos.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import ResultadoDescarga from './ResultadoDescarga.svelte';

	interface Props {
		ofertaId: number;
	}

	let { ofertaId }: Props = $props();

	const t = $derived(textos().detalle.documentos);

	let docs = $state<Documento[]>([]);
	let error = $state(false);
	let descarga = $state<Descarga | null>(null);

	$effect(() => {
		void conexion.recuperada;
		const control = new AbortController();
		docs = [];
		error = false;
		descarga = null;
		fetchDocumentos(ofertaId, control.signal)
			.then((lista) => (docs = lista))
			.catch(() => (error = !control.signal.aborted));
		return () => control.abort();
	});
</script>

{#if docs.length > 0 || error}
	<section class="documentos" aria-labelledby="documentos-titulo">
		<h3 id="documentos-titulo">{t.titulo}</h3>
		{#if error}
			<p class="fallo" role="alert">{t.sinCargar}</p>
		{:else}
			<ul>
				{#each docs as doc (`${doc.oferta_id}/${doc.nombre}`)}
					{@const url = urlDocumento(doc, location.origin)}
					<li>
						<a
							class="btn btn-secondary"
							href={url}
							target="_blank"
							rel="noopener"
							title={doc.nombre}
							onclick={(e) => descargar(e, url, (r) => (descarga = r))}
						>
							{tipoDocumento(doc.nombre)}
							<span class="peso">{pesoLegible(doc.bytes)}</span>
						</a>
					</li>
				{/each}
			</ul>
			<ResultadoDescarga {descarga} />
		{/if}
	</section>
{/if}

<style>
	.documentos {
		padding-block: 1rem;
		border-block-end: 1px solid var(--border);
	}

	h3 {
		margin: 0 0 0.625rem;
		font-size: var(--text-sm);
		font-weight: 600;
	}

	ul {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.btn {
		gap: 0.5rem;
		text-decoration: none;
	}

	.peso {
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.fallo {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--risk-fg);
	}
</style>
