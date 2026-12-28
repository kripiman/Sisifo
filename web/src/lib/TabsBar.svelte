<script lang="ts">
	import { formatNumber } from './format.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import { TABS, type TabId } from './urlState.ts';

	let {
		activeTab,
		conteo,
		onselect
	}: {
		activeTab: TabId;
		conteo: (tab: TabId) => number | null;
		onselect: (tab: TabId) => void;
	} = $props();

	const t = $derived(textos().listado);
	let tablistEl: HTMLDivElement | null = $state(null);

	// En móvil la pestaña activa puede quedar fuera de la franja desplazable al cargar;
	// los contadores llegan después y cambian el ancho, por eso se leen aquí.
	$effect(() => {
		for (const tab of TABS) conteo(tab.id);
		const lista = tablistEl;
		const activa = lista?.querySelector<HTMLButtonElement>(`#tab-${activeTab}`);
		if (!lista || !activa) return;
		const frame = requestAnimationFrame(() => {
			const fin = activa.offsetLeft + activa.offsetWidth;
			if (fin > lista.scrollLeft + lista.clientWidth) lista.scrollLeft = fin - lista.clientWidth;
			else if (activa.offsetLeft < lista.scrollLeft) lista.scrollLeft = activa.offsetLeft;
		});
		return () => cancelAnimationFrame(frame);
	});

	function selectTab(tab: TabId, idx: number): void {
		if (activeTab !== tab) {
			const tabs = tablistEl?.querySelectorAll<HTMLButtonElement>('[role="tab"]');
			tabs?.[idx]?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
		}
		onselect(tab);
	}

	/** Con `focusgroup` las flechas y el orden del foco los pone el navegador. */
	const conFocusgroup = 'focusGroup' in HTMLElement.prototype;

	function handleTabKeydown(event: KeyboardEvent, idx: number): void {
		if (conFocusgroup) return;
		let next: number;
		if (event.key === 'ArrowRight') next = (idx + 1) % TABS.length;
		else if (event.key === 'ArrowLeft') next = (idx - 1 + TABS.length) % TABS.length;
		else if (event.key === 'Home') next = 0;
		else if (event.key === 'End') next = TABS.length - 1;
		else return;

		event.preventDefault();
		const tabs = tablistEl?.querySelectorAll<HTMLButtonElement>('[role="tab"]');
		tabs?.[next]?.focus();
	}
</script>

<div class="tabs-bar">
	<div
		class="tablist tablist-scroll"
		bind:this={tablistEl}
		role="tablist"
		focusgroup="tablist nomemory"
		aria-label={t.secciones}
	>
		{#each TABS as tab, idx (tab.id)}
			{@const selected = activeTab === tab.id}
			{@const count = conteo(tab.id)}
			{#if tab.branch}
				<span class="tab-sep" aria-hidden="true"></span>
			{/if}
			<button
				type="button"
				id={`tab-${tab.id}`}
				role="tab"
				class="tab"
				aria-selected={selected}
				focusgroupstart={selected ? true : undefined}
				tabindex={selected || conFocusgroup ? 0 : -1}
				onclick={() => selectTab(tab.id, idx)}
				onkeydown={(e) => handleTabKeydown(e, idx)}
			>
				<span>{t.pestanas[tab.id]}</span>
				{#if count !== null}
					<span class="tab-count num">{formatNumber(count)}</span>
				{/if}
			</button>
		{/each}
	</div>
</div>

<style>
	.tablist {
		position: relative;
		display: flex;
		align-items: stretch;
		gap: 0.25rem;
		overflow-x: auto;
		scrollbar-width: none;
		scroll-snap-type: inline proximity;
		scroll-padding-inline: 2rem;
		border-block-end: 1px solid var(--border);
	}

	.tab-sep {
		margin-inline-start: auto;
		align-self: center;
		inline-size: 1px;
		block-size: 1.25rem;
		background: var(--border);
		flex: none;
	}

	.tablist::before {
		content: '';
		position: absolute;
		position-anchor: --radar-active-tab;
		inset-block-start: calc(anchor(self-end) - 3px);
		inset-inline-start: anchor(self-start);
		inset-inline-end: anchor(self-end);
		border-block-end: 3px solid var(--marca);
		pointer-events: none;
		transition:
			inset var(--dur-3) var(--ease-out),
			border-color var(--dur-3) ease;
	}

	.tab {
		position: relative;
		flex: none;
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		block-size: 2.5rem;
		padding: 0 0.75rem;
		background: transparent;
		border: 0;
		border-radius: var(--radius-sm) var(--radius-sm) 0 0;
		font-family: var(--font-titular);
		font-size: 1.6rem;
		font-synthesis: none;
		font-weight: 400;
		line-height: 1;
		color: var(--text-muted);
		cursor: pointer;
		white-space: nowrap;
		scroll-snap-align: start;
		transition: color var(--dur-1) ease;
	}

	.tab:hover {
		color: var(--text);
	}

	.tab:focus-visible {
		outline-offset: -2px;
	}

	.tab[aria-selected='true'] {
		anchor-name: --radar-active-tab;
		color: var(--text);
	}

	@supports not (position-anchor: --radar-active-tab) {
		.tablist::before {
			content: none;
		}

		.tab[aria-selected='true']::after {
			content: '';
			position: absolute;
			inset-inline: 0;
			inset-block-end: 0;
			border-block-end: 3px solid var(--marca);
		}
	}

	.tab-count {
		display: inline-grid;
		place-items: center;
		min-inline-size: 1.25rem;
		block-size: 1.125rem;
		padding-inline: 0.375rem;
		border-radius: var(--radius-pill);
		background: var(--surface-subtle);
		font-family: var(--font-sans);
		font-size: var(--text-xs);
		font-weight: 500;
		line-height: 1;
		color: var(--text-muted);
	}

	.tab[aria-selected='true'] .tab-count {
		color: var(--text);
	}

	@media (max-width: 639px) {
		.tab {
			padding-inline: 0.625rem;
			gap: 0.375rem;
		}
	}

	@media (pointer: coarse) {
		.tab {
			min-block-size: 2.75rem;
		}
	}
</style>
