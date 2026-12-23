<script lang="ts" module>
	export interface ItemMenu {
		etiqueta: string;
		peligro?: boolean;
		href?: string;
		alElegir?: () => void;
	}
</script>

<script lang="ts">
	import { tick } from 'svelte';
	import { abrirExterno } from './externo.ts';
	import { capaMientras } from './historial.svelte.ts';

	let {
		etiqueta,
		grupos,
		ocupado = false
	}: { etiqueta: string; grupos: ItemMenu[][]; ocupado?: boolean } = $props();

	const menuId = $props.id();

	let abierto = $state(false);
	let arriba = $state(false);
	let disparador: HTMLButtonElement | null = $state(null);
	let menu: HTMLElement | null = $state(null);

	const visibles = $derived(grupos.filter((g) => g.length > 0));

	function items(): HTMLElement[] {
		return menu ? [...menu.querySelectorAll<HTMLElement>('[role="menuitem"]')] : [];
	}

	async function abrir(): Promise<void> {
		abierto = true;
		arriba = false;
		await tick();
		if (disparador && menu) {
			const caja = disparador.getBoundingClientRect();
			const alto = menu.offsetHeight + 8;
			arriba = caja.bottom + alto > window.innerHeight && caja.top > alto;
		}
		items()[0]?.focus();
	}

	function cerrar(devolverFoco: boolean): void {
		if (!abierto) return;
		abierto = false;
		if (devolverFoco) disparador?.focus();
	}

	capaMientras(
		() => abierto,
		() => cerrar(true)
	);

	function elegir(item: ItemMenu): void {
		cerrar(true);
		item.alElegir?.();
	}

	function elegirEnlace(event: MouseEvent, item: ItemMenu & { href: string }): void {
		abrirExterno(event, item.href);
		cerrar(true);
	}

	function teclaMenu(event: KeyboardEvent): void {
		const lista = items();
		const actual = lista.indexOf(document.activeElement as HTMLElement);
		let siguiente: number;
		if (event.key === 'ArrowDown') siguiente = (actual + 1) % lista.length;
		else if (event.key === 'ArrowUp') siguiente = (actual - 1 + lista.length) % lista.length;
		else if (event.key === 'Home') siguiente = 0;
		else if (event.key === 'End') siguiente = lista.length - 1;
		else if (event.key === 'Tab') {
			cerrar(false);
			return;
		} else {
			// Los atajos de la lista (p, d, v, j, k...) no deben actuar con el menú abierto.
			if (event.key.length === 1) event.stopPropagation();
			return;
		}
		event.preventDefault();
		lista[siguiente]?.focus();
	}
</script>

<svelte:window
	onpointerdown={(e) => {
		if (!abierto || !(e.target instanceof Node)) return;
		if (menu?.contains(e.target) || disparador?.contains(e.target)) return;
		cerrar(false);
	}}
	onkeydown={(e) => {
		if (abierto && e.key === 'Escape') cerrar(true);
	}}
/>

<div class="menu-wrap">
	<button
		type="button"
		class="btn btn-ghost btn-icon"
		bind:this={disparador}
		aria-label={etiqueta}
		aria-haspopup="menu"
		aria-expanded={abierto}
		aria-controls={abierto ? menuId : undefined}
		aria-busy={ocupado}
		onclick={() => (abierto ? cerrar(false) : void abrir())}
	>
		<svg
			width="16"
			height="16"
			viewBox="0 0 16 16"
			fill="currentColor"
			stroke="currentColor"
			stroke-width="1.5"
			aria-hidden="true"
		>
			<circle cx="3" cy="8" r="0.75" />
			<circle cx="8" cy="8" r="0.75" />
			<circle cx="13" cy="8" r="0.75" />
		</svg>
	</button>

	{#if abierto}
		<div
			id={menuId}
			class="menu"
			class:arriba
			role="menu"
			aria-label={etiqueta}
			tabindex="-1"
			bind:this={menu}
			onkeydown={teclaMenu}
		>
			{#each visibles as grupo, g (g)}
				{#if g > 0}
					<div class="sep" role="separator"></div>
				{/if}
				{#each grupo as item (item.etiqueta)}
					{#if item.href}
						<a
							class="btn btn-ghost item"
							role="menuitem"
							tabindex="-1"
							href={item.href}
							target="_blank"
							rel="noopener noreferrer"
							onclick={(e) => elegirEnlace(e, { ...item, href: item.href ?? '' })}
						>
							{item.etiqueta}
						</a>
					{:else}
						<button
							type="button"
							class="btn btn-ghost item"
							class:peligro={item.peligro}
							role="menuitem"
							tabindex="-1"
							onclick={() => elegir(item)}
						>
							{item.etiqueta}
						</button>
					{/if}
				{/each}
			{/each}
		</div>
	{/if}
</div>

<style>
	.menu-wrap {
		position: relative;
		flex: none;
	}

	.menu {
		position: absolute;
		z-index: 20;
		inset-block-start: calc(100% + 0.25rem);
		inset-inline-end: 0;
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
		min-inline-size: 11.5rem;
		padding: 0.25rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		box-shadow: 0 8px 24px -8px color-mix(in oklch, var(--text) 35%, transparent);
		animation: desplegar var(--dur-3) var(--ease-out);
	}

	.menu.arriba {
		--desde: 12px;
		inset-block-start: auto;
		inset-block-end: calc(100% + 0.25rem);
	}

	.item {
		justify-content: flex-start;
		color: var(--text);
	}

	.item.peligro {
		color: var(--risk-fg);
	}

	.item.peligro:hover {
		background: var(--risk-bg);
		color: var(--risk-fg);
	}

	.sep {
		block-size: 1px;
		margin-block: 0.125rem;
		background: var(--border);
	}
</style>
