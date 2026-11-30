<script lang="ts">
	import type { Snippet } from "svelte";

	interface Props {
		variant?: "outline" | "success" | "destructive" | "muted";
		mono?: boolean;
		children: Snippet;
	}

	let { variant = "outline", mono = false, children }: Props = $props();
</script>

<span
	class="badge"
	data-variant={variant}
	data-mono={mono ? "" : undefined}>
	{@render children()}
</span>

<style>
	.badge {
		display: inline-flex;
		align-items: center;
		gap: 0.3125rem;
		height: 1.375rem;
		padding-inline: 0.5rem;
		border: 1px solid var(--border);
		border-radius: 999px;
		background: var(--control);
		color: var(--foreground);
		font-size: 0.75rem;
		font-weight: 500;
		line-height: 1;
		white-space: nowrap;

		& :global(svg) {
			flex-shrink: 0;
			width: 0.8125rem;
			height: 0.8125rem;
			color: var(--muted-foreground);
		}

		&[data-mono] {
			font-family: var(--font-mono);
			font-weight: 400;
		}

		&[data-variant="success"] {
			border-color: color-mix(in oklab, var(--success) 30%, transparent);
			background: color-mix(in oklab, var(--success) 12%, transparent);
			color: var(--success);
		}

		&[data-variant="destructive"] {
			border-color: color-mix(in oklab, var(--destructive) 30%, transparent);
			background: color-mix(in oklab, var(--destructive) 10%, transparent);
			color: var(--destructive);
		}

		&[data-variant="muted"] {
			border-color: transparent;
			background: var(--muted);
			color: var(--muted-foreground);
		}

		&:is([data-variant="success"], [data-variant="destructive"]) :global(svg) {
			color: inherit;
		}
	}
</style>
