<script lang="ts">
	let { nombre }: { nombre: string } = $props();
</script>

<span class="logotipo">
	<svg viewBox="0 0 16 16" aria-hidden="true">
		<path
			fill="currentColor"
			d="M10.55 2.09L7.47 1.65L5.72 2.62L3.93 4.79L3.87 7.51L5.18 10.15L7.63 11.47L10.6 11.1L12.67 8.9L13.34 6.82L12.8 3.79ZM10 5L6 5L6 4L10 4ZM12 6L12 7L6 7L6 6ZM9 8L9 9L6 9L6 8Z"
		/>
		<path class="ladera" d="M0 15.59L16 9.77V16H0Z" />
	</svg>
	<span class="letras" aria-hidden="true"></span>
	<span class="sr-only">{nombre}</span>
</span>

<style>
	.logotipo {
		position: relative;
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
	}

	svg {
		inline-size: 1.75rem;
		block-size: 1.75rem;
	}

	.ladera {
		fill: var(--marca);
	}

	.letras {
		position: relative;
		block-size: 2rem;
		aspect-ratio: 1000 / 537;
	}

	.letras::before,
	.letras::after {
		content: '';
		position: absolute;
		inset: 0;
		forced-color-adjust: none;
	}

	.letras::before {
		background: currentColor;
		mask: url('./assets/logotipo-letras.svg') center / contain no-repeat;
	}

	.letras::after {
		background: var(--marca);
		mask: url('./assets/logotipo-tilde.svg') center / contain no-repeat;
	}
</style>
