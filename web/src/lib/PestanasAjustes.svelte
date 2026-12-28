<script lang="ts">
	import { textos } from './i18n/idioma.svelte.ts';

	let {
		pestanas,
		activa,
		onelegir
	}: {
		pestanas: { id: string; titulo: string }[];
		activa: string;
		onelegir: (id: string) => void;
	} = $props();

	let lista: HTMLDivElement | null = $state(null);
	const t = $derived(textos().claves.pestanas);

	/** Con `focusgroup` las flechas y el orden del foco los pone el navegador. */
	const conFocusgroup = 'focusGroup' in HTMLElement.prototype;

	const botones = (): HTMLButtonElement[] => [
		...(lista?.querySelectorAll<HTMLButtonElement>('[role="tab"]') ?? [])
	];

	function tecla(event: KeyboardEvent, i: number): void {
		if (conFocusgroup) return;
		const total = pestanas.length;
		let destino: number;
		if (event.key === 'ArrowRight') destino = (i + 1) % total;
		else if (event.key === 'ArrowLeft') destino = (i - 1 + total) % total;
		else if (event.key === 'Home') destino = 0;
		else if (event.key === 'End') destino = total - 1;
		else return;
		event.preventDefault();
		botones()[destino]?.focus();
	}

	function elegir(id: string, i: number): void {
		botones()[i]?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
		onelegir(id);
	}
</script>

<div
	class="tablist tablist-scroll"
	bind:this={lista}
	role="tablist"
	focusgroup="tablist nomemory"
	aria-label={t.secciones}
>
	{#each pestanas as { id, titulo }, i (id)}
		{@const elegida = id === activa}
		<button
			type="button"
			id="ajustes-tab-{id}"
			role="tab"
			class="tab"
			aria-selected={elegida}
			focusgroupstart={elegida ? true : undefined}
			tabindex={elegida || conFocusgroup ? 0 : -1}
			onclick={() => elegir(id, i)}
			onkeydown={(e) => tecla(e, i)}
		>
			{titulo}
		</button>
	{/each}
</div>

<style>
	.tablist {
		display: flex;
		flex: none;
		gap: 0.25rem;
		padding-inline: 0.75rem;
		overflow-x: auto;
		scrollbar-width: none;
		scroll-padding-inline: 2rem;
	}

	.tab {
		position: relative;
		flex: none;
		min-block-size: 2.5rem;
		padding: 0 0.75rem;
		background: transparent;
		border: 0;
		border-radius: var(--radius-sm) var(--radius-sm) 0 0;
		color: var(--text-muted);
		font-family: var(--font-titular);
		font-size: 1.5rem;
		font-synthesis: none;
		font-weight: 400;
		line-height: 1;
		white-space: nowrap;
		cursor: pointer;
		transition: color var(--dur-1) ease;
	}

	.tab:hover,
	.tab[aria-selected='true'] {
		color: var(--text);
	}

	.tab:focus-visible {
		outline-offset: -2px;
	}

	.tab[aria-selected='true']::after {
		content: '';
		position: absolute;
		inset-inline: 0;
		inset-block-end: 0;
		border-block-end: 3px solid var(--marca);
	}

	@media (pointer: coarse) {
		.tab {
			min-block-size: 2.9334rem;
		}
	}

	@media (max-width: 600px) {
		.tablist {
			padding-inline: 0.25rem;
		}

		.tab {
			padding-inline: 0.625rem;
		}
	}
</style>
