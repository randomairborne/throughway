<script lang="ts">
	import { create_user, login } from '#lib/client.ts';
	import { appState } from '../main.svelte';
	function fixUpFormField(data: FormData, key: string) {
		return (data.get(key) ?? '').toString();
	}

	let createForm = $state<HTMLFormElement>();
	async function onusercreate(e: SubmitEvent) {
		e.preventDefault();
		const formData = new FormData(createForm);
		console.log(formData);
		try {
			appState.client = await create_user({
				handle: fixUpFormField(formData, 'handle'),
				email: fixUpFormField(formData, 'email'),
				password: fixUpFormField(formData, 'password').normalize()
			});
		} catch (e) {
			alert(e);
		}
	}
	let loginForm = $state<HTMLFormElement>();
	async function onlogin(e: SubmitEvent) {
		e.preventDefault();
		var formData = new FormData(loginForm);
		try {
			appState.client = await login({
				email: fixUpFormField(formData, 'email'),
				password: fixUpFormField(formData, 'password').normalize()
			});
		} catch (e) {
			alert(e);
		}
	}
	let loggingIn: boolean = $state(true);
</script>

<main>
	<h1>Welcome</h1>

	{#if loggingIn}
		<form onsubmit={onusercreate} bind:this={createForm}>
			<label>
				Email
				<input name="email" type="email" required />
			</label>
			<label>
				Handle
				<input name="handle" type="text" required minlength="4" pattern="[a-z0-9]*" />
			</label>
			<label>
				Password
				<input name="password" type="password" required minlength="8" />
			</label>
			<button>Sign Up</button>
			<button
				onclick={() => {
					loggingIn = false;
				}}
			>
				Already cool? Log In
			</button>
		</form>
	{:else}
		<form onsubmit={onlogin} bind:this={loginForm}>
			<label>
				Email
				<input name="email" type="email" required />
			</label>
			<label>
				Password
				<input name="password" type="password" required minlength="8" />
			</label>
			<button>Log In</button>
			<button
				onclick={(e) => {
					loggingIn = true;
				}}
			>
				Not a member? Sign Up
			</button>
		</form>
	{/if}
</main>

<style>
	input,
	button {
		font-size: 2.5ch;
		padding: 0.75ch;
		width: 100%;
	}
	main,
	form {
		display: flex;
		flex-direction: column;
		align-items: center;
	}
	label {
		display: flex;
		flex-direction: column;
	}
	label,
	button {
		margin-top: 1ch;
	}
</style>
