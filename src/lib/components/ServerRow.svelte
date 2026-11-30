<script lang="ts">
	import { onDestroy, onMount } from "svelte";
	import {
		DicesIcon,
		GripVerticalIcon,
		HexagonIcon,
		KeyRoundIcon,
		LogInIcon,
		RefreshCwIcon,
		SettingsIcon,
		Trash2Icon,
		UsersIcon
	} from "@lucide/svelte";
	import { Button } from "@ui-sdk/svelte/button";
	import { DialogTrigger, type DialogController } from "@ui-sdk/svelte/dialog";

	import { SortableHandle } from "#lib/components/ui/sortable-list.js";
	import Badge from "#lib/components/ui/Badge.svelte";
	import Tip from "#lib/components/ui/Tip.svelte";
	import { getServerStatus, type Server, type ServerStatus } from "#lib/scripts/servers.svelte.js";
	import { openWebview } from "#lib/scripts/webview.svelte.js";

	interface Props {
		server: Server;
		editor: DialogController<Server | undefined>;
		onDelete: (server: Server) => void;
	}

	let { server, editor, onDelete }: Props = $props();

	let status = $state<ServerStatus>();
	let checked = $state(false);
	let copied = $state(false);
	let copiedTimer: ReturnType<typeof setTimeout> | undefined;

	async function copyPassword() {
		if (!server.password) return;
		await navigator.clipboard.writeText(server.password);
		copied = true;
		clearTimeout(copiedTimer);
		copiedTimer = setTimeout(() => (copied = false), 1500);
	}

	onDestroy(() => clearTimeout(copiedTimer));

	const health = $derived(
		!checked ? "checking" : status?.partner || status?.version ? "online" : "offline"
	);

	async function refresh() {
		try {
			status = await getServerStatus(server.url);
		} finally {
			checked = true;
		}
	}

	onMount(refresh);
</script>

<div
	class="row"
	data-state={health}>
	<SortableHandle
		value={server.id}
		class="grip"
		aria-label={`Move ${server.label}`}>
		<GripVerticalIcon aria-hidden="true" />
	</SortableHandle>
	<span
		class="dot"
		aria-hidden="true"></span>

	<div class="info">
		<p class="label">{server.label}</p>
		<div class="meta">
			{#if health === "checking"}
				<Badge variant="muted">Checking…</Badge>
			{:else if status?.partner}
				<Badge variant="success">{status.partner}</Badge>
			{:else if status?.version}
				<Badge variant="success">Online</Badge>
				<Badge mono><HexagonIcon aria-hidden="true" />{status.version}</Badge>
				{#if status.system}
					<Badge><DicesIcon aria-hidden="true" />{status.system.toUpperCase()}</Badge>
				{/if}
				{#if status.users !== undefined}
					<Badge>
						<UsersIcon aria-hidden="true" />{status.users}
						<span class="sr-only">{status.users === 1 ? "player" : "players"}</span>
					</Badge>
				{/if}
			{:else}
				<Badge variant="destructive">Offline</Badge>
				<Button
					class="retry"
					data-variant="ghost"
					data-size="sm"
					pendingAnnouncement="Checking"
					onclick={refresh}>
					<RefreshCwIcon aria-hidden="true" />
					Check again
				</Button>
			{/if}
		</div>
	</div>

	<div class="actions">
		{#if server.password}
			<Tip
				label={copied ? "Copied" : "Copy password"}
				closeOnPress={false}>
				{#snippet children(props)}
					<Button
						{...props}
						class="copy"
						data-copied={copied ? "" : undefined}
						data-variant="ghost"
						data-size="icon"
						onclick={copyPassword}>
						<KeyRoundIcon aria-hidden="true" />
					</Button>
				{/snippet}
			</Tip>
		{/if}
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
		<Button
			data-variant="solid"
			onclick={() => openWebview(server.url, server.id, server.label)}>
			<LogInIcon aria-hidden="true" />
			Join
		</Button>
	</div>
</div>

<style>
	.row {
		display: grid;
		grid-template-columns: auto auto 1fr auto;
		align-items: center;
		gap: 0.875rem;
		padding: 0.75rem 0.75rem 0.75rem 0.375rem;
	}

	.dot {
		width: 0.5rem;
		height: 0.5rem;
		border-radius: 999px;
		background: light-dark(#c9bfb2, #3a342e);
		transition: background-color 180ms var(--ease-out);

		[data-state="online"] & {
			background: var(--success);
			box-shadow: 0 0 8px color-mix(in oklab, var(--success) 60%, transparent);
		}

		[data-state="offline"] & {
			background: var(--destructive);
		}

		@media (prefers-reduced-motion: reduce) {
			transition: none;
			box-shadow: none !important;
		}
	}

	.info {
		display: grid;
		gap: 0.25rem;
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
		flex-wrap: wrap;
		align-items: center;
		gap: 0.375rem;
		min-height: 1.375rem;
		color: var(--muted-foreground);
		font-size: 0.8125rem;
	}

	.meta :global(.retry[data-slot="button"]) {
		height: 1.375rem;
		padding-inline: 0.5rem;
		border-radius: 999px;
		color: var(--muted-foreground);
		font-size: 0.75rem;

		&:hover {
			color: var(--foreground);
		}
	}

	.meta :global(.retry[data-pending] svg) {
		animation: flc-spin 800ms linear infinite;
	}

	.actions {
		display: flex;
		align-items: center;
		gap: 0.25rem;

		& :global(.copy[data-copied]) {
			color: var(--success);
		}

		& :global(.delete[data-slot="button"]:hover) {
			color: var(--destructive);
		}

		& :global([data-variant="solid"]) {
			margin-inline-start: 0.5rem;
		}
	}

	@keyframes -global-flc-spin {
		to {
			rotate: 360deg;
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
