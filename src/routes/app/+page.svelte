<script lang="ts">
	import { appState } from '../main.svelte';
	import Login from './Login.svelte';
</script>

{#if appState.client === null}
	<Login />
{:else}
	{appState.client.profile.display_name}
	{appState.client.profile.handle}
	{appState.client.profile.id}
{/if}
