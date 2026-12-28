<script lang="ts">
	import '@fontsource-variable/league-gothic/wdth.css';
	import '@fontsource-variable/overpass/wght.css';
	import '../app.css';
	import '../marca.css';
	import favicon from '#lib/assets/favicon.svg';
	import { iniciarIdioma, textos } from '#lib/i18n/idioma.svelte.ts';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();

	iniciarIdioma();
</script>

<svelte:head>
	<title>{textos().comun.app}</title>
	<link rel="icon" href={favicon} />
</svelte:head>

{@render children()}
