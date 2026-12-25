<script lang="ts">
	import { onMount } from 'svelte';
	import { complemento } from './complemento.svelte.ts';
	import { recuperarFoco } from './foco.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	const t = $derived(textos().ajustes.portales);
	/** Del botón y, cuando ya no está, del aviso que lo reemplaza. */
	const id = $props.id();

	onMount(() => void complemento.leer());

	function agregar(): void {
		void complemento.agregar().then(() => recuperarFoco(id));
	}
</script>

{#if complemento.estado === 'falta'}
	<div class="portales">
		<p>{t.falta}</p>
		<button
			{id}
			type="button"
			class="btn btn-secondary"
			aria-busy={complemento.agregando}
			disabled={complemento.agregando}
			onclick={agregar}
		>
			{complemento.agregando ? t.agregando : t.agregar}
		</button>
		{#if complemento.error}
			<p class="error" role="alert">{complemento.error}</p>
		{/if}
	</div>
{:else if complemento.estado === 'sin_version'}
	<p>{t.sinVersion}</p>
{:else if complemento.agregado}
	<p {id} role="status" tabindex="-1">{t.agregado}</p>
{/if}

<style>
	.portales {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 0.5rem;
	}

	p {
		margin: 0;
		color: var(--text-muted);
		font-size: var(--text-sm);
	}

	.error {
		color: var(--risk-fg);
	}
</style>
