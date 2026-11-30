<script lang="ts">
	import { untrack } from "svelte";
	import { open as openDialog } from "@tauri-apps/plugin-dialog";
	import { FolderOpenIcon, TriangleAlertIcon } from "@lucide/svelte";
	import { Button } from "@ui-sdk/svelte/button";
	import { DialogClose, DialogDescription, DialogTitle } from "@ui-sdk/svelte/dialog";
	import { Field, FieldDescription, FieldError, FieldLabel } from "@ui-sdk/svelte/field";
	import { Input, InputGroup } from "@ui-sdk/svelte/input";
	import { NumberInput, NumberInputControl, NumberInputGroup } from "@ui-sdk/svelte/number-input";
	import { Textarea } from "@ui-sdk/svelte/textarea";

	import Alert from "#lib/components/ui/Alert.svelte";
	import { addServer, updateServer, type Nodeserver } from "#lib/scripts/nodeservers.svelte.js";

	interface Props {
		server?: Nodeserver;
		onSaved: () => void;
	}

	let { server, onSaved }: Props = $props();

	const initial = untrack(() => server);
	let label = $state(initial?.label ?? "");
	let foundryPath = $state(initial?.foundryPath ?? "");
	let dataPath = $state(initial?.dataPath ?? "");
	let port = $state<number | null>(initial?.port ?? 30000);
	let args = $state(initial?.args ?? "");
	let notes = $state(initial?.notes ?? "");
	let error = $state("");

	async function browseFoundryPath() {
		const path = await openDialog({
			directory: false,
			multiple: false,
			filters: [{ name: "main.js", extensions: ["js"] }]
		});
		if (path) foundryPath = path;
	}

	async function browseDataPath() {
		const path = await openDialog({ directory: true, multiple: false });
		if (path) dataPath = path;
	}

	function handleSubmit(event: SubmitEvent) {
		event.preventDefault();

		const data = {
			label,
			foundryPath,
			dataPath,
			port: port ?? 0,
			args,
			notes,
			order: initial?.order ?? 0
		};
		const result = initial ? updateServer({ ...data, id: initial.id }) : addServer(data);

		if ("error" in result) {
			error = result.error ?? "";
			return;
		}

		onSaved();
	}
</script>

<div class="heading">
	<DialogTitle>{initial ? "Edit local server" : "Add local server"}</DialogTitle>
	<DialogDescription>
		Point FLC at a Foundry VTT installation to run it with Node.js.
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
		<FieldLabel>Path to main.js</FieldLabel>
		<InputGroup>
			<Input
				bind:value={foundryPath}
				required
				autocomplete="off"
				spellcheck="false"
				placeholder="…/resources/app/main.js" />
			<Button
				data-variant="ghost"
				data-size="sm"
				onclick={browseFoundryPath}>
				<FolderOpenIcon aria-hidden="true" />
				Browse
			</Button>
		</InputGroup>
		<FieldDescription>In the Foundry VTT installation folder.</FieldDescription>
		<FieldError match="valueMissing">Choose the main.js file.</FieldError>
	</Field>

	<Field>
		<FieldLabel>User data folder</FieldLabel>
		<InputGroup>
			<Input
				bind:value={dataPath}
				autocomplete="off"
				spellcheck="false"
				placeholder="Default location" />
			<Button
				data-variant="ghost"
				data-size="sm"
				onclick={browseDataPath}>
				<FolderOpenIcon aria-hidden="true" />
				Browse
			</Button>
		</InputGroup>
		<FieldDescription>Optional.</FieldDescription>
	</Field>

	<div class="pair">
		<Field>
			<FieldLabel>Port</FieldLabel>
			<NumberInput
				bind:value={port}
				required
				min={1}
				max={65535}
				format={{ useGrouping: false }}>
				<NumberInputGroup>
					<NumberInputControl />
				</NumberInputGroup>
			</NumberInput>
		</Field>

		<Field>
			<FieldLabel>Arguments</FieldLabel>
			<Input
				bind:value={args}
				autocomplete="off"
				spellcheck="false"
				placeholder="Optional" />
		</Field>
	</div>

	<Field>
		<FieldLabel>Notes</FieldLabel>
		<Textarea
			bind:value={notes}
			autoResize
			rows={2}
			placeholder="Passwords, schedule, anything else" />
		<FieldDescription>Optional. Only stored on this computer.</FieldDescription>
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

	.pair {
		display: grid;
		grid-template-columns: 8rem 1fr;
		gap: 0.75rem;
	}

	.form :global([data-slot="number-input-control"]) {
		width: 100%;
		margin: 0;
		border-radius: var(--radius);
		font-family: var(--font-mono);
	}

	.form :global([data-slot="number-input-group"]) {
		display: flex;
	}

	.form :global([data-slot="input-group"]) {
		padding-inline-end: 0.25rem;
	}

	.form :global([data-slot="textarea"]) {
		min-height: 4rem;
		max-height: 12rem;
	}
</style>
