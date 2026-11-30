<script lang="ts">
	import { untrack } from "svelte";
	import { TriangleAlertIcon } from "@lucide/svelte";
	import { Button } from "@ui-sdk/svelte/button";
	import { DialogClose, DialogDescription, DialogTitle } from "@ui-sdk/svelte/dialog";
	import { Field, FieldDescription, FieldError, FieldLabel } from "@ui-sdk/svelte/field";
	import { Input } from "@ui-sdk/svelte/input";
	import {
		PasswordInput,
		PasswordInputControl,
		PasswordInputToggle
	} from "@ui-sdk/svelte/password-input";
	import { Textarea } from "@ui-sdk/svelte/textarea";

	import Alert from "#lib/components/ui/Alert.svelte";
	import { addServer, updateServer, type Server } from "#lib/scripts/servers.svelte.js";

	interface Props {
		server?: Server;
		onSaved: () => void;
	}

	let { server, onSaved }: Props = $props();

	const initial = untrack(() => server);
	let label = $state(initial?.label ?? "");
	let url = $state(initial?.url ?? "");
	let password = $state(initial?.password ?? "");
	let notes = $state(initial?.notes ?? "");
	let error = $state("");

	function handleSubmit(event: SubmitEvent) {
		event.preventDefault();

		const data = { label, url, password, notes, order: initial?.order ?? 0 };
		const result = initial ? updateServer({ ...data, id: initial.id }) : addServer(data);

		if ("error" in result) {
			error = result.error ?? "";
			return;
		}

		onSaved();
	}
</script>

<div class="heading">
	<DialogTitle>{initial ? "Edit server" : "Add server"}</DialogTitle>
	<DialogDescription>
		{initial ? "Customize this server's details" : "Add a Foundry VTT server by URL."}
	</DialogDescription>
</div>

<form
	class="form"
	onsubmit={handleSubmit}>
	<Field>
		<FieldLabel>Name</FieldLabel>
		<Input
			bind:value={label}
			required
			autocomplete="off"
			placeholder="My campaign" />
		<FieldError match="valueMissing">Enter a name for the server.</FieldError>
	</Field>

	<Field>
		<FieldLabel>URL</FieldLabel>
		<Input
			bind:value={url}
			required
			autocomplete="off"
			spellcheck="false"
			placeholder="https://example.com or http://192.168.1.10:30000" />
		<FieldError match="valueMissing">Enter the server's URL.</FieldError>
	</Field>

	<Field>
		<FieldLabel>Password</FieldLabel>
		<PasswordInput
			bind:value={password}
			autoComplete="off">
			<PasswordInputControl spellcheck="false" />
			<PasswordInputToggle aria-label="Show password" />
		</PasswordInput>
		<FieldDescription>Optional</FieldDescription>
	</Field>

	<Field>
		<FieldLabel>Notes</FieldLabel>
		<Textarea
			bind:value={notes}
			autoResize
			rows={2} />
		<FieldDescription>Optional</FieldDescription>
	</Field>

	{#if error}
		<Alert
			variant="destructive"
			icon={TriangleAlertIcon}>
			{error}
		</Alert>
	{/if}

	<div class="dialog-actions">
		<DialogClose>Cancel</DialogClose>
		<Button
			type="submit"
			data-variant="solid">
			{initial ? "Save changes" : "Add server"}
		</Button>
	</div>
</form>

<style>
	.heading {
		display: grid;
		gap: 0.375rem;
	}

	.form {
		display: grid;
		gap: 1rem;
	}

	.form :global([data-slot="textarea"]) {
		min-height: 4rem;
		max-height: 12rem;
	}
</style>
