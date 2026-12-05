import type { Client } from '#lib/client.ts';

export let appState: { client: Client | null } = $state({
	client: null
});

export const prerender = true;
