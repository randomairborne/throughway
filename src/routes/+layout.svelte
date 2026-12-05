<script lang="ts">
	import favicon from '#lib/assets/favicon.svg';
	import '@fontsource-variable/atkinson-hyperlegible-next';
	import '#lib/assets/app.css';
	import type { LayoutProps } from './$types';
	import { appState } from './main.svelte';
	import { Client } from '#lib/client.ts';
	import { onMount } from 'svelte';

	let { children }: LayoutProps = $props();
	onMount(() => {
		if (!appState.client) {
			const token = window.localStorage.getItem('client');
			if (token) {
				Client.withToken(token).then((a) => (appState.client = a));
			}
		}
	});
	$effect(() => {
		if (appState.client) {
			window.localStorage.setItem('token', appState.client.token);
		}
	});
	export const prerender = true;
</script>

<svelte:head>
	<title>Throughfare</title>
	<link rel="icon" href={favicon} />
</svelte:head>

{@render children()}
