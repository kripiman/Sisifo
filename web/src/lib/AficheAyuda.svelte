<script lang="ts">
	import Lamina from './Lamina.svelte';
	import { CAMPO_DE_LAMINA, type NombreLamina } from './laminas.ts';

	let {
		id,
		lamina,
		titulo,
		texto,
		larga = false,
		ilustrada = true,
		siempre = false
	}: {
		/** El título queda en `id-titulo` y el texto, en `id-ayuda`. */
		id?: string;
		lamina: NombreLamina;
		titulo: string;
		texto: string;
		/** En angosto, el texto rodea la lámina. */
		larga?: boolean;
		/** En un panel que siempre está montado, la lámina espera a que se lo mire. */
		ilustrada?: boolean;
		/** La lámina se anima cada vez que aparece, no una vez por sesión. */
		siempre?: boolean;
	} = $props();
</script>

<div class={['afiche', { larga }, CAMPO_DE_LAMINA[lamina]]}>
	{#if ilustrada}
		<div class="arte"><Lamina nombre={lamina} {siempre} /></div>
	{/if}
	<div>
		<h3 class="titular" id={id && `${id}-titulo`}>{titulo}</h3>
		<p id={id && `${id}-ayuda`}>{texto}</p>
	</div>
</div>

<style>
	.afiche {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: center;
		gap: 0.5rem 1rem;
		padding: 1rem;
		background: var(--surface);
		border: 1px solid var(--filete);
		border-radius: var(--radius);
		overflow: clip;
	}

	.arte {
		grid-column: 2;
		grid-row: 1;
	}

	.arte :global(.lamina) {
		inline-size: min(10.5rem, 34vw);
	}

	/* Más preciso que la regla de `Ventana` para sus `h3`. */
	.afiche .titular {
		font-size: min(2rem, 10vw);
	}

	p {
		margin: 0.5rem 0 0;
		font-size: var(--text-sm);
		line-height: 1.45;
		overflow-wrap: anywhere;
	}

	/* Un teléfono con la letra muy grande: el texto necesita todo el ancho. */
	@media (max-width: 17rem) {
		.afiche {
			grid-template-columns: minmax(0, 1fr);
		}

		.arte {
			grid-area: 2 / 1;
			justify-self: center;
		}
	}

	@media (min-width: 17.01rem) and (max-width: 640px) {
		.larga {
			display: flow-root;
		}

		.larga .arte {
			float: inline-end;
			margin: 0 -0.25rem 0.25rem 0.75rem;
		}

		.larga .arte :global(.lamina) {
			inline-size: min(9rem, 40vw);
		}
	}
</style>
