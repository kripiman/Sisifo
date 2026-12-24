<script lang="ts">
	import { iniciales } from './identidad.svelte.ts';

	/** `null` mientras no se sabe; vacío si falta. */
	let { nombre }: { nombre: string | null } = $props();

	const letras = $derived(iniciales(nombre ?? ''));
</script>

<span class="marco" aria-hidden="true">
	<span class="avatar">
		{#if letras}
			{letras}
		{:else}
			<svg viewBox="0 0 24 24">
				<circle cx="12" cy="9" r="3.4" />
				<path d="M5.4 19.4a6.8 6.8 0 0 1 13.2 0" />
			</svg>
		{/if}
	</span>
	{#if nombre === ''}<span class="punto"></span>{/if}
</span>

<style>
	.marco {
		position: relative;
		display: grid;
		place-items: center;
	}

	.avatar {
		display: grid;
		place-items: center;
		inline-size: 30px;
		block-size: 30px;
		background: var(--surface-subtle);
		border: 1px solid var(--border-strong);
		border-radius: 50%;
		color: var(--text);
		font-size: 12px;
		font-weight: 600;
		line-height: 1;
	}

	svg {
		inline-size: 20px;
		block-size: 20px;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.75;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.punto {
		position: absolute;
		inset-block-end: -1px;
		inset-inline-end: -1px;
		inline-size: 10px;
		block-size: 10px;
		background: var(--line-entrevista);
		border: 2px solid var(--surface);
		border-radius: 50%;
	}
</style>
