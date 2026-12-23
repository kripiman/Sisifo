<script lang="ts">
	import { tick } from 'svelte';
	import { capaMientras } from './historial.svelte.ts';
	import { esquemaActual, toggleTheme, type ColorScheme } from './theme.ts';

	let {
		barraOculta,
		ontoggleBarra,
		onperfil,
		onajustes,
		onclaves
	}: {
		barraOculta: boolean;
		ontoggleBarra: () => void;
		onperfil: () => void;
		onajustes: () => void;
		onclaves: () => void;
	} = $props();

	const MENU_ID = 'menu-opciones';

	let abierto = $state(false);
	let esquema = $state<ColorScheme>('light');
	let disparador: HTMLButtonElement | null = $state(null);
	let menu: HTMLElement | null = $state(null);

	const temaDestino = $derived(esquema === 'dark' ? 'Tema claro' : 'Tema oscuro');

	function items(): HTMLButtonElement[] {
		return menu ? [...menu.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')] : [];
	}

	async function abrir(): Promise<void> {
		esquema = esquemaActual();
		abierto = true;
		await tick();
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

	function elegir(accion: () => void): void {
		cerrar(true);
		accion();
	}

	function teclaMenu(event: KeyboardEvent): void {
		const lista = items();
		const actual = lista.indexOf(document.activeElement as HTMLButtonElement);
		let siguiente: number;
		if (event.key === 'ArrowDown') siguiente = (actual + 1) % lista.length;
		else if (event.key === 'ArrowUp') siguiente = (actual - 1 + lista.length) % lista.length;
		else if (event.key === 'Home') siguiente = 0;
		else if (event.key === 'End') siguiente = lista.length - 1;
		else if (event.key === 'Tab') {
			cerrar(false);
			return;
		} else return;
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
		if (abierto && e.key === 'Escape') {
			cerrar(true);
		}
	}}
/>

<div class="menu-wrap">
	<button
		type="button"
		class="btn btn-ghost btn-icon"
		bind:this={disparador}
		aria-label="Más opciones"
		aria-haspopup="menu"
		aria-expanded={abierto}
		aria-controls={MENU_ID}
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
			id={MENU_ID}
			class="menu"
			role="menu"
			aria-label="Más opciones"
			tabindex="-1"
			bind:this={menu}
			onkeydown={teclaMenu}
		>
			<button
				type="button"
				class="btn btn-ghost item"
				role="menuitem"
				tabindex="-1"
				onclick={() => elegir(onperfil)}
			>
				Tu perfil
			</button>
			<button
				type="button"
				class="btn btn-ghost item"
				role="menuitem"
				tabindex="-1"
				onclick={() => elegir(onajustes)}
			>
				Ajustes
			</button>
			<button
				type="button"
				class="btn btn-ghost item"
				role="menuitem"
				tabindex="-1"
				onclick={() => elegir(onclaves)}
			>
				Claves
			</button>
			<button
				type="button"
				class="btn btn-ghost item"
				role="menuitem"
				tabindex="-1"
				onclick={() => elegir(toggleTheme)}
			>
				{temaDestino}
			</button>
			<button
				type="button"
				class="btn btn-ghost item"
				role="menuitem"
				tabindex="-1"
				onclick={() => elegir(ontoggleBarra)}
			>
				{barraOculta ? 'Mostrar barra' : 'Ocultar barra'}
			</button>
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
		min-inline-size: 11rem;
		padding: 0.25rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		box-shadow: 0 8px 24px -8px color-mix(in oklch, var(--text) 35%, transparent);
		animation: desplegar var(--dur-3) var(--ease-out);
	}

	.item {
		justify-content: flex-start;
		color: var(--text);
	}
</style>
