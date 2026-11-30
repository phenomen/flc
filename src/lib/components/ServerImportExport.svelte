<script lang="ts">
	import { FileCodeCornerIcon, FileDownIcon, FileUpIcon, TriangleAlertIcon } from "@lucide/svelte";
	import { Button } from "@ui-sdk/svelte/button";
	import {
		Dialog,
		DialogBackdrop,
		DialogClose,
		DialogContent,
		DialogDescription,
		DialogTitle,
		DialogTrigger
	} from "@ui-sdk/svelte/dialog";

	import Alert from "#lib/components/ui/Alert.svelte";
	import Tip from "#lib/components/ui/Tip.svelte";
	import {
		applyServerList,
		exportServerList,
		importServerList,
		type ImportMode,
		type ServerList
	} from "#lib/scripts/server-list.svelte.js";

	let open = $state(false);
	let error = $state("");
	let pending = $state<ServerList | null>(null);

	function plural(count: number, word: string) {
		return `${count} ${word}${count === 1 ? "" : "s"}`;
	}

	function reset() {
		error = "";
		pending = null;
	}

	async function handleExport() {
		error = "";
		const result = await exportServerList();

		if (result.success) {
			open = false;
			return;
		}

		if (!("cancelled" in result)) error = result.error;
	}

	async function handleImportPick() {
		error = "";
		const result = await importServerList();

		if (result.success) {
			pending = result.data;
			return;
		}

		if (!("cancelled" in result)) error = result.error;
	}

	function handleImport(mode: ImportMode) {
		if (!pending) return;
		applyServerList(pending, mode);
		open = false;
	}
</script>

<Dialog
	bind:open
	onOpenChangeComplete={(isOpen) => !isOpen && reset()}>
	<Tip label="Import or export servers">
		{#snippet children(props)}
			<DialogTrigger
				{...props}
				data-variant="ghost"
				data-size="icon">
				<FileCodeCornerIcon aria-hidden="true" />
			</DialogTrigger>
		{/snippet}
	</Tip>
	<DialogBackdrop />
	<DialogContent>
		{#if pending}
			<div class="heading">
				<DialogTitle>Import servers</DialogTitle>
				<DialogDescription>
					This file has {plural(pending.servers.length, "remote server")} and
					{plural(pending.nodeservers.length, "local server")}.
				</DialogDescription>
			</div>

			<div class="choices">
				<Button
					class="choice"
					onclick={() => handleImport("append")}>
					<span class="choice-title">Append</span>
					<span class="choice-description">Keep your current servers and add these</span>
				</Button>
				<Button
					class="choice"
					data-variant="destructive"
					onclick={() => handleImport("replace")}>
					<span class="choice-title">Replace</span>
					<span class="choice-description">Overwrite your current servers</span>
				</Button>
			</div>
		{:else}
			<div class="heading">
				<DialogTitle>Import or export servers</DialogTitle>
				<DialogDescription>Save your server list to a file, or load one.</DialogDescription>
			</div>

			<div class="choices">
				<Button
					class="choice"
					onclick={handleImportPick}>
					<span class="choice-title"><FileDownIcon aria-hidden="true" /> Import from JSON</span>
					<span class="choice-description">Load servers from a file into FLC</span>
				</Button>
				<Button
					class="choice"
					onclick={handleExport}>
					<span class="choice-title"><FileUpIcon aria-hidden="true" /> Export to JSON</span>
					<span class="choice-description">Save your current servers to a file</span>
				</Button>
			</div>
		{/if}

		{#if error}
			<Alert
				variant="destructive"
				icon={TriangleAlertIcon}
				title="Something went wrong">
				{error}
			</Alert>
		{/if}

		<div class="dialog-actions">
			<DialogClose>{pending ? "Cancel" : "Close"}</DialogClose>
		</div>
	</DialogContent>
</Dialog>

<style>
	.heading {
		display: grid;
		gap: 0.375rem;
	}

	.choices {
		display: grid;
		gap: 0.5rem;
	}

	.choices :global(.choice[data-slot="button"]) {
		flex-direction: column;
		align-items: flex-start;
		gap: 0.125rem;
		height: auto;
		padding: 0.75rem 1rem;
		text-align: start;
		white-space: normal;
	}

	.choice-title {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;

		& :global(svg) {
			width: 1rem;
			height: 1rem;
		}
	}

	.choice-description {
		color: var(--muted-foreground);
		font-weight: 400;
	}

	.choices :global([data-variant="destructive"] .choice-description) {
		color: inherit;
		opacity: 0.85;
	}

	.choices :global([data-pending]) {
		cursor: progress;
	}
</style>
