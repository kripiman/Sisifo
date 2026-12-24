<script lang="ts">
	interface Props {
		movimiento: 'gira' | 'vuelta' | 'fijo';
		alTerminar: () => void;
	}

	let { movimiento, alTerminar }: Props = $props();
</script>

<svg class={movimiento} aria-hidden="true">
	<rect class="contorno" pathLength="1" onanimationend={alTerminar} />
	{#if movimiento === 'gira'}
		<rect class="luz" pathLength="1" />
	{/if}
</svg>

<style>
	svg {
		position: absolute;
		inset: 0;
		z-index: 1;
		inline-size: 100%;
		block-size: 100%;
		overflow: visible;
		pointer-events: none;
	}

	rect {
		x: 1px;
		y: 1px;
		width: calc(100% - 2px);
		height: calc(100% - 2px);
		rx: calc(var(--radius) - 1px);
		fill: none;
		stroke: var(--text);
		stroke-width: 2;
	}

	/* No consulta `prefers-reduced-motion` a propósito, como la ola del tema y el cajón. */
	.vuelta .contorno {
		stroke-dasharray: 1;
		animation: trazar 1.1s var(--ease-in-out);
	}

	.gira .contorno {
		stroke-opacity: 0.3;
	}

	.luz {
		stroke-dasharray: 0.3 0.7;
		stroke-linecap: round;
		animation: girar 2.6s linear infinite;
	}

	@keyframes trazar {
		from {
			stroke-dashoffset: 1;
		}
	}

	@keyframes girar {
		to {
			stroke-dashoffset: -1;
		}
	}

	/* La fila ya lleva el contorno del sistema. */
	@media (forced-colors: active) {
		svg {
			display: none;
		}
	}
</style>
