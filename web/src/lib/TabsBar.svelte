<script lang="ts">
	import { formatNumber } from './format.ts';
	import { TABS, type EstacionViaje, type TabId } from './urlState.ts';

	let {
		activeTab,
		activeEstacion,
		conteo,
		onselect
	}: {
		activeTab: TabId;
		activeEstacion: EstacionViaje;
		conteo: (tab: TabId) => number | null;
		onselect: (tab: TabId) => void;
	} = $props();

	let tablistEl: HTMLDivElement | null = $state(null);

	function selectTab(tab: TabId, idx: number): void {
		if (activeTab !== tab) {
			const tabs = tablistEl?.querySelectorAll<HTMLButtonElement>('[role="tab"]');
			tabs?.[idx]?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
		}
		onselect(tab);
	}

	function handleTabKeydown(event: KeyboardEvent, idx: number): void {
		if ('focusGroup' in HTMLElement.prototype) return;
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
		data-active={activeTab}
		data-estacion={activeTab === 'en-viaje' ? activeEstacion : ''}
		bind:this={tablistEl}
		role="tablist"
		focusgroup="tablist nomemory"
		aria-label="Secciones de ofertas"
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
				data-tab={tab.id}
				aria-selected={selected}
				focusgroupstart={selected ? true : undefined}
				tabindex={selected ? 0 : -1}
				onclick={() => selectTab(tab.id, idx)}
				onkeydown={(e) => handleTabKeydown(e, idx)}
			>
				<span class="tab-badge" aria-hidden="true">{tab.code}</span>
				<span>{tab.label}</span>
				{#if count !== null}
					<span class="tab-count num">{formatNumber(count)}</span>
				{/if}
			</button>
		{/each}
	</div>
</div>

<style>
	.tabs-bar {
		border-bottom: 1px solid var(--border);
	}

	.tablist {
		position: relative;
		display: flex;
		align-items: center;
		overflow-x: auto;
		scrollbar-width: none;
		scroll-snap-type: inline proximity;
		scroll-padding-inline: 2rem;
		gap: 0.4rem;
		padding: 0.25rem 0 0.55rem;
	}

	.tablist[data-active='nuevas'] {
		--active-line: var(--line-nueva);
	}

	.tablist[data-active='en-viaje'] {
		--active-line: var(--line-postulada);
	}

	.tablist[data-active='en-viaje'][data-estacion='vista'] {
		--active-line: var(--line-vista);
	}

	.tablist[data-active='en-viaje'][data-estacion='entrevista'] {
		--active-line: var(--line-entrevista);
	}

	.tablist[data-active='en-viaje'][data-estacion='oferta'] {
		--active-line: var(--line-oferta);
	}

	.tablist[data-active='cerradas'] {
		--active-line: var(--line-cerrada);
	}

	.tablist[data-active='todas'] {
		--active-line: var(--text-muted);
	}

	.tablist[data-active='filtradas'] {
		--active-line: var(--line-descartada);
	}

	.tab-sep {
		margin-inline-start: auto;
		align-self: center;
		inline-size: 1px;
		block-size: 1.4rem;
		background: var(--border);
		flex: none;
	}

	.tablist::before {
		content: '';
		position: absolute;
		position-anchor: --radar-active-tab;
		inset-block-start: calc(anchor(self-end) + 0.25rem);
		inset-inline-start: anchor(self-start);
		inset-inline-end: anchor(self-end);
		border-block-end: 3px solid var(--active-line, var(--accent));
		pointer-events: none;
		transition: border-color var(--dur-2) ease;
	}

	@media (prefers-reduced-motion: no-preference) {
		.tablist::before {
			transition:
				inset var(--dur-2) var(--ease-out),
				border-color var(--dur-2) ease;
		}
	}

	.tab {
		position: relative;
		flex: none;
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.45rem 0.9rem;
		background: transparent;
		border: 0;
		border-radius: var(--radius-pill);
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-muted);
		cursor: pointer;
		white-space: nowrap;
		scroll-snap-align: start;
		transition:
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.tab[data-tab='nuevas'] {
		--tab-line: var(--line-nueva);
		--tab-badge-bg: var(--badge-nueva-bg);
		--tab-badge-fg: var(--badge-nueva-fg);
	}

	.tab[data-tab='en-viaje'] {
		--tab-line: var(--line-postulada);
		--tab-badge-bg: var(--badge-postulada-bg);
		--tab-badge-fg: var(--badge-postulada-fg);
	}

	.tab[data-tab='cerradas'] {
		--tab-line: var(--line-cerrada);
		--tab-badge-bg: var(--badge-cerrada-bg);
		--tab-badge-fg: var(--badge-cerrada-fg);
	}

	.tab[data-tab='todas'] {
		--tab-line: var(--text-muted);
		--tab-badge-bg: var(--badge-todas-bg);
		--tab-badge-fg: var(--badge-todas-fg);
	}

	.tab[data-tab='filtradas'] {
		--tab-line: var(--line-descartada);
		--tab-badge-bg: var(--badge-descartada-bg);
		--tab-badge-fg: var(--badge-descartada-fg);
	}

	.tab:hover {
		color: var(--text);
		background: color-mix(in oklch, var(--surface) 60%, transparent);
	}

	.tab[aria-selected='true'] {
		anchor-name: --radar-active-tab;
		color: var(--text);
		background: var(--surface);
	}

	@supports not (position-anchor: --radar-active-tab) {
		.tablist::before {
			content: none;
		}

		.tab[aria-selected='true']::after {
			content: '';
			position: absolute;
			inset-inline: 0;
			inset-block-end: -0.45rem;
			border-block-end: 3px solid var(--tab-line, var(--accent));
		}
	}

	.tab-badge {
		inline-size: 20px;
		block-size: 20px;
		border-radius: 50%;
		display: inline-grid;
		place-items: center;
		background: var(--tab-badge-bg);
		color: var(--tab-badge-fg);
		font-size: 0.72rem;
		font-weight: 800;
		line-height: 1;
		flex: none;
	}

	.tab-count {
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.tab[aria-selected='true'] .tab-count {
		color: var(--text);
	}

	@media (max-width: 639px) {
		.tablist {
			flex-wrap: wrap;
			overflow-x: visible;
			mask: none;
			animation: none;
			gap: 0.45rem 0.35rem;
			padding: 0.25rem 0 0.6rem;
		}

		.tab {
			padding: 0.35rem 0.65rem;
			gap: 0.35rem;
			font-size: var(--text-xs);
		}

		.tab-sep {
			margin-inline-start: 0.15rem;
			block-size: 1.15rem;
		}
	}

	@media (pointer: coarse) {
		.tab {
			min-block-size: 2.75rem;
		}
	}
</style>
