<script lang="ts">
	import { elementos } from './ajustes.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import type { Identidad } from './identidad.svelte.ts';

	let { form, identidad }: { form: FormularioAjustes; identidad: Identidad } = $props();

	const { datos, region } = $derived(identidad);
	const comuna = $derived(datos.comuna.trim());
	/** Las de antes de usar la comuna: valen mientras no haya una reconocida. */
	const guardadas = $derived([
		...new Set(form.borrador?.perfiles.flatMap((p) => elementos(p.ubicaciones)))
	]);
</script>

<div class="zona">
	{#if region}
		<p>Tu región: <strong>{region}</strong></p>
		<label>
			<input type="checkbox" aria-describedby="zona-ayuda" bind:checked={datos.fuera} />
			Disponible para trabajar fuera de mi región
		</label>
		<p class="ayuda" id="zona-ayuda">
			{#if datos.fuera}
				Ves ofertas de todo Chile, presenciales y remotas. Las de tu región suben en prioridad.
			{:else}
				Ves todas las ofertas de tu región y, del resto de Chile, solo las remotas.
			{/if}
		</p>
	{:else}
		<p>
			{#if comuna}
				«{comuna}» no está entre las comunas de Chile: elige una de la lista, en «Tus datos».
			{:else}
				Escribe tu comuna en «Tus datos» para ver lo presencial de tu región y lo remoto del resto.
			{/if}
		</p>
		<p class="ayuda">
			{#if guardadas.length > 0}
				Mientras tanto valen las ubicaciones guardadas: {guardadas.join(', ')}.
			{:else}
				Mientras tanto no se filtra por zona.
			{/if}
		</p>
	{/if}
</div>

<style>
	.zona {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
		min-inline-size: 0;
	}

	p {
		margin: 0;
		font-size: var(--text-sm);
		overflow-wrap: anywhere;
	}

	strong {
		font-weight: 600;
	}

	label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-block-size: 2.75rem;
		font-size: var(--text-sm);
		font-weight: 500;
		cursor: pointer;
	}

	input {
		flex: none;
		inline-size: 1.125rem;
		block-size: 1.125rem;
		margin: 0;
		accent-color: var(--accent);
	}

	.ayuda {
		font-size: var(--text-xs);
		color: var(--text-muted);
	}
</style>
