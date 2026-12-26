<!-- La ladera sale cortada a la derecha y abajo: esos lados van contra un borde. -->
<div class="sisifo" aria-hidden="true"><span></span></div>

<style>
	.sisifo {
		--grabado: var(--text);

		position: relative;
		inline-size: 100%;
		aspect-ratio: 960 / 641;
		pointer-events: none;
	}

	.sisifo::before,
	.sisifo::after,
	span {
		content: '';
		position: absolute;
		inset: 0;
		forced-color-adjust: none;
	}

	/* Cada tema tiene sus líneas: teñir un solo juego daría un negativo. */
	.sisifo::before {
		background: light-dark(var(--grabado), transparent);
		mask: url('./assets/sisifo-claro.webp') center / contain no-repeat;
	}

	.sisifo::after {
		background: light-dark(transparent, var(--grabado));
		mask: url('./assets/sisifo-oscuro.webp') center / contain no-repeat;
	}

	span {
		background: var(--marca);
		mask: url('./assets/sisifo-corbata.webp') center / contain no-repeat;
	}

	@media (forced-colors: active) {
		.sisifo {
			--grabado: CanvasText;
		}
	}
</style>
