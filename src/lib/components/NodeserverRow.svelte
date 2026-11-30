<script lang="ts">
	import { CheckIcon, GripVerticalIcon, SettingsIcon, Trash2Icon } from "@lucide/svelte";
	import { Button } from "@ui-sdk/svelte/button";
	import { Toggle } from "@ui-sdk/svelte/toggle";
	import { DialogTrigger, type DialogController } from "@ui-sdk/svelte/dialog";

	import { SortableHandle } from "#lib/components/ui/sortable-list.js";
	import Tip from "#lib/components/ui/Tip.svelte";
	import { nodeLauncher } from "#lib/scripts/nodelauncher.svelte.js";
	import type { Nodeserver } from "#lib/scripts/nodeservers.svelte.js";

	interface Props {
		server: Nodeserver;
		editor: DialogController<Nodeserver | undefined>;
		onDelete: (server: Nodeserver) => void;
	}

	let { server, editor, onDelete }: Props = $props();

	const selected = $derived(nodeLauncher.value.id === server.id);
</script>

<div
	class="row"
	data-selected={selected ? "" : undefined}>
	<SortableHandle
		value={server.id}
		class="grip"
		aria-label={`Move ${server.label}`}>
		<GripVerticalIcon aria-hidden="true" />
	</SortableHandle>
	<div class="info">
		<p class="label">{server.label}</p>
		<p class="meta">
			<span class="path">{server.foundryPath}</span>
			<span class="port">:{server.port}</span>
		</p>
	</div>

	<div class="actions">
		<Tip label={`Edit ${server.label}`}>
			{#snippet children(props)}
				<DialogTrigger
					{...props}
					controller={editor}
					payload={server}
					data-variant="ghost"
					data-size="icon">
					<SettingsIcon aria-hidden="true" />
				</DialogTrigger>
			{/snippet}
		</Tip>
		<Tip label={`Delete ${server.label}`}>
			{#snippet children(props)}
				<Button
					{...props}
					class="delete"
					data-variant="ghost"
					data-size="icon"
					onclick={() => onDelete(server)}>
					<Trash2Icon aria-hidden="true" />
				</Button>
			{/snippet}
		</Tip>
		<Toggle
			class="select"
			pressed={selected}
			onPressedChange={(pressed, details) =>
				pressed ? (nodeLauncher.value = server) : details.cancel()}>
			{#if selected}
				<CheckIcon aria-hidden="true" />
			{/if}
			{selected ? "Selected" : "Select"}
		</Toggle>
	</div>
</div>

<style>
	.row {
		display: grid;
		grid-template-columns: auto 1fr auto;
		align-items: center;
		gap: 0.875rem;
		padding: 0.75rem 0.75rem 0.75rem 0.375rem;
		box-shadow: inset 2px 0 0 transparent;
		transition: box-shadow 180ms var(--ease-out);

		&[data-selected] {
			box-shadow: inset 2px 0 0 var(--primary);
			background: color-mix(in oklab, var(--primary) 5%, transparent);
		}
	}

	.info {
		display: grid;
		gap: 0.125rem;
		min-width: 0;
	}

	.label {
		overflow: hidden;
		font-weight: 500;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.meta {
		display: flex;
		min-width: 0;
		color: var(--muted-foreground);
		font-family: var(--font-mono);
		font-size: 0.75rem;
	}

	.path {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.port {
		flex-shrink: 0;
	}

	.actions {
		display: flex;
		align-items: center;
		gap: 0.25rem;

		& :global(.delete[data-slot="button"]:hover) {
			color: var(--destructive);
		}

		& :global(.select[data-slot="toggle"]) {
			min-width: 6.5rem;
			margin-inline-start: 0.5rem;
		}
	}
	.row :global(.grip[data-slot="sortable-handle"]) {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 1.5rem;
		height: 2rem;
		border-radius: calc(var(--radius) - 2px);
		color: var(--muted-foreground);
		cursor: grab;
		touch-action: none;

		&:hover {
			background: var(--accent);
			color: var(--foreground);
		}

		&:focus-visible {
			outline: 2px solid var(--primary);
			outline-offset: 0;
		}
	}

	.row :global(.grip[data-moving]) {
		color: var(--primary);
	}

	:global([data-dragging]) .row :global(.grip) {
		cursor: grabbing;
	}
</style>
