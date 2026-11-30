<script lang="ts">
	import { PlusIcon } from "@lucide/svelte";
	import { createConfirm } from "@ui-sdk/svelte/alert-dialog";
	import {
		createDialogController,
		Dialog,
		DialogBackdrop,
		DialogContent,
		DialogTrigger,
		type DialogContentState
	} from "@ui-sdk/svelte/dialog";

	import ConfirmDelete from "#lib/components/ui/ConfirmDelete.svelte";
	import EmptyState from "#lib/components/ui/EmptyState.svelte";
	import {
		Sortable,
		SortableInstructions,
		SortableItem,
		SortableList
	} from "#lib/components/ui/sortable-list.js";
	import ServerForm from "#lib/components/ServerForm.svelte";
	import ServerRow from "#lib/components/ServerRow.svelte";
	import {
		deleteServer,
		reorderServers,
		servers,
		type Server
	} from "#lib/scripts/servers.svelte.js";

	const byId = $derived(new Map(servers.current.map((server) => [server.id, server])));

	const editor = createDialogController<Server | undefined>();
	const confirmDelete = createConfirm<{ label: string }>();

	async function handleDelete(server: Server) {
		if (await confirmDelete({ label: server.label })) {
			deleteServer(server.id);
		}
	}
</script>

<section
	class="section"
	aria-labelledby="servers-heading">
	<div class="section-header">
		<h2 id="servers-heading">Servers</h2>
		<DialogTrigger
			controller={editor}>
			<PlusIcon aria-hidden="true" />
			Add server
		</DialogTrigger>
	</div>

	{#if servers.current.length}
		<Sortable
			value={servers.current.map((server) => server.id)}
			onValueChange={(ids) => reorderServers(ids)}
			label={(id) => byId.get(id)?.label}>
			<SortableList
				class="list surface"
				aria-label="Servers">
				{#snippet children(state)}
					{#each state.order as id (id)}
						{const server = $derived(byId.get(id))}
						{#if server}
							<SortableItem value={id}>
								<ServerRow
									{server}
									{editor}
									onDelete={handleDelete} />
							</SortableItem>
						{/if}
					{/each}
				{/snippet}
			</SortableList>
			<SortableInstructions>
				Press Space on a drag handle to pick the server up, the arrow keys to move it, and Space
				again to drop it. Escape cancels.
			</SortableInstructions>
		</Sortable>
	{:else}
		<EmptyState
			title="No servers yet"
			description="Add a Foundry VTT server by its URL to join it from here." />
	{/if}
</section>

<Dialog controller={editor}>
	<DialogBackdrop />
	<DialogContent>
		{#snippet children(state: DialogContentState<Server | undefined>)}
			<ServerForm
				server={state.payload}
				onSaved={() => editor.close()} />
		{/snippet}
	</DialogContent>
</Dialog>

<ConfirmDelete confirm={confirmDelete} />

<style>
	.section {
		display: grid;
		gap: 0.75rem;
	}

	.section-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
	}

	h2 {
		font-size: 1.125rem;
		font-weight: 500;
		letter-spacing: -0.02em;
	}

	.section :global(.list > li + li) {
		border-top: 1px solid var(--border);
	}

	.section :global([data-slot="sortable-item"]) {
		position: relative;
		background: var(--card);
		transition:
			box-shadow 180ms var(--ease-out),
			border-radius 180ms var(--ease-out);
	}

	.section :global([data-slot="sortable-item"]:first-child) {
		border-start-start-radius: inherit;
		border-start-end-radius: inherit;
	}

	.section :global([data-slot="sortable-item"]:last-child) {
		border-end-start-radius: inherit;
		border-end-end-radius: inherit;
	}

	.section :global([data-slot="sortable-item"][data-moving]) {
		z-index: 1;
		outline: 2px solid var(--primary);
		outline-offset: -2px;
	}

	.section :global([data-slot="sortable-item"][data-dragging]) {
		transform: translate(var(--drag-x, 0), var(--drag-y, 0));
		border-radius: var(--radius-panel);
		box-shadow: 0 8px 24px -8px rgb(0 0 0 / 0.4);
	}
</style>
