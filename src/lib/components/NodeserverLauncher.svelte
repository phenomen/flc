<script lang="ts">
	import { openUrl } from "@tauri-apps/plugin-opener";
	import { PlayIcon, SquareIcon } from "@lucide/svelte";
	import { Button } from "@ui-sdk/svelte/button";
	import {
		ScrollArea,
		ScrollAreaContent,
		ScrollAreaScrollbar,
		ScrollAreaThumb,
		ScrollAreaViewport
	} from "@ui-sdk/svelte/scroll-area";

	import {
		launchNodeserver,
		nodeLauncher,
		nodeStatus,
		stopNodeserver
	} from "#lib/scripts/nodelauncher.svelte.js";

	const { launched, status, stdoutData, stderrData } = $derived(nodeStatus.value);
	const selected = $derived(nodeLauncher.value.id ? nodeLauncher.value : null);
</script>

{#snippet log(label: string, text: string, kind: "out" | "err")}
	<ScrollArea
		class="console"
		data-kind={kind}
		stickToEnd>
		<ScrollAreaViewport
			role="log"
			aria-label={label}>
			<ScrollAreaContent>
				<pre>{text}</pre>
			</ScrollAreaContent>
		</ScrollAreaViewport>
		<ScrollAreaScrollbar orientation="vertical">
			<ScrollAreaThumb />
		</ScrollAreaScrollbar>
	</ScrollArea>
{/snippet}

<section
	class="launcher surface"
	aria-labelledby="launcher-heading"
	data-launched={launched ? "" : undefined}>
	<div class="top">
		<div class="info">
			<h2 id="launcher-heading">
				<span
					class="pip"
					aria-hidden="true"></span>
				{selected ? selected.label : "No server selected"}
			</h2>
			<p class="hint">
				{#if selected}
					Port {selected.port}
				{:else}
					Select a local server below.
				{/if}
				Requires Node.js 24 or newer from
				<button
					type="button"
					class="link"
					onclick={() => openUrl("https://nodejs.org")}>
					nodejs.org
				</button>.
			</p>
		</div>

		{#if launched}
			<Button
				data-variant="destructive"
				data-size="lg"
				onclick={stopNodeserver}>
				<SquareIcon aria-hidden="true" />
				Stop
			</Button>
		{:else}
			<Button
				data-variant="solid"
				data-size="lg"
				disabled={!selected}
				onclick={launchNodeserver}>
				<PlayIcon aria-hidden="true" />
				Launch
			</Button>
		{/if}
	</div>

	{#if status}
		<p
			class="status"
			role="status">
			{status}
		</p>
	{/if}

	{#if launched && stdoutData}
		{@render log("Server output", stdoutData, "out")}
	{/if}

	{#if stderrData}
		{@render log("Server errors", stderrData, "err")}
	{/if}
</section>

<style>
	.launcher {
		display: grid;
		gap: 1rem;
		padding: 1.25rem;
	}

	.top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
	}

	.info {
		display: grid;
		gap: 0.25rem;
		min-width: 0;
	}

	h2 {
		display: flex;
		align-items: center;
		gap: 0.625rem;
		overflow: hidden;
		font-size: 1.125rem;
		font-weight: 500;
		letter-spacing: -0.02em;
		white-space: nowrap;
	}

	.pip {
		flex-shrink: 0;
		width: 0.5rem;
		height: 0.5rem;
		border-radius: 999px;
		background: var(--indicator-idle);
		transition:
			background-color 180ms var(--ease-out),
			box-shadow 180ms var(--ease-out);

		[data-launched] & {
			background: var(--primary);
			box-shadow: 0 0 10px var(--primary);
		}

		@media (prefers-reduced-motion: reduce) {
			transition: none;
		}
	}

	.hint {
		color: var(--muted-foreground);
		font-size: 0.875rem;
	}

	.link {
		color: var(--foreground);
		text-decoration: underline;
		text-decoration-color: var(--border);
		text-underline-offset: 3px;

		&:hover {
			text-decoration-color: currentColor;
		}

		&:focus-visible {
			outline: 2px solid var(--primary);
			outline-offset: 2px;
			border-radius: 2px;
		}
	}

	.status {
		padding: 0.5rem 0.75rem;
		border-radius: var(--radius);
		background: var(--console);
		color: var(--success);
		font-family: var(--font-mono);
		font-size: 0.8125rem;
	}

	.launcher :global(.console[data-slot="scroll-area"]) {
		height: 14rem;
		border: 0;
		background: var(--console);
		color: var(--console-foreground);
		font-family: var(--font-mono);
		font-size: 0.8125rem;
	}

	.launcher :global(.console[data-kind="err"]) {
		color: #f19a8f;
	}

	.launcher :global(.console [data-slot="scroll-area-content"]) {
		padding: 0.75rem;
	}

	.launcher :global(.console [data-slot="scroll-area-thumb"]) {
		background: var(--console-thumb);
	}

	pre {
		font: inherit;
		white-space: pre-wrap;
		word-break: break-word;
	}
</style>
