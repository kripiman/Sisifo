<script lang="ts">
	let { yaPostulaste, nota }: { yaPostulaste: boolean; nota: string } = $props();
</script>

{#if yaPostulaste}
	<span class="marca">
		<svg
			class="icon"
			viewBox="0 0 16 16"
			fill="none"
			stroke="currentColor"
			stroke-width="1.5"
			stroke-linecap="round"
			stroke-linejoin="round"
			aria-hidden="true"
		>
			<path d="m3 8.5 3.25 3.25L13 4.5" />
		</svg>
		<span class="texto">Ya postulaste aquí</span>
	</span>
{/if}
{#if nota}
	<span class="marca" title={nota}>
		<svg
			class="icon"
			viewBox="0 0 16 16"
			fill="none"
			stroke="currentColor"
			stroke-width="1.5"
			stroke-linecap="round"
			stroke-linejoin="round"
			role="img"
			aria-label="Con nota"
		>
			<path d="M3.5 2.5h9a1 1 0 0 1 1 1v6.25L10.25 13H3.5a1 1 0 0 1-1-1V3.5a1 1 0 0 1 1-1Z" />
			<path d="M10 13V9.5h3.5" />
		</svg>
	</span>
{/if}

<style>
	.marca {
		flex: none;
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
		font-size: var(--text-xs);
		font-weight: 400;
		color: var(--text-muted);
	}

	.icon {
		inline-size: 0.95em;
		block-size: 0.95em;
		flex: none;
	}

	@media (max-width: 639px) {
		.texto {
			position: absolute;
			inline-size: 1px;
			block-size: 1px;
			overflow: hidden;
			clip-path: inset(50%);
			white-space: nowrap;
		}
	}
</style>
