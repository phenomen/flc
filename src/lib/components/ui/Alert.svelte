<script lang="ts">
	import type { Component, Snippet } from "svelte";

	interface Props {
		variant?: "default" | "destructive";
		title?: string;
		icon?: Component<{ "class"?: string; "aria-hidden"?: boolean | "true" }>;
		children?: Snippet;
	}

	let { variant = "default", title, icon: Icon, children }: Props = $props();
</script>

<div
	role={variant === "destructive" ? "alert" : "status"}
	class="alert"
	data-variant={variant}
	data-has-icon={Icon ? "" : undefined}>
	{#if Icon}
		<Icon
			class="alert-icon"
			aria-hidden="true" />
	{/if}
	{#if title}
		<div class="alert-title">{title}</div>
	{/if}
	{#if children}
		<div class="alert-description">{@render children()}</div>
	{/if}
</div>

<style>
	.alert {
		display: grid;
		gap: 0.125rem;
		width: 100%;
		border: 1px solid var(--border);
		border-radius: var(--radius);
		background: var(--card);
		color: var(--card-foreground);
		padding: 0.5rem 0.75rem;
		font-size: 0.875rem;

		&[data-has-icon] {
			grid-template-columns: auto 1fr;
			column-gap: 0.5rem;
		}

		&[data-variant="destructive"] {
			border-color: color-mix(in oklab, var(--destructive) 35%, var(--background));
			background: color-mix(in oklab, var(--destructive) 8%, var(--background));
			color: var(--destructive);

			& .alert-description {
				color: inherit;
			}
		}
	}

	.alert :global(.alert-icon) {
		grid-row: span 2;
		width: 1rem;
		height: 1rem;
		translate: 0 0.1875rem;
	}

	.alert-title {
		grid-column-start: -2;
		font-weight: 500;
	}

	.alert-description {
		grid-column-start: -2;
		color: var(--muted-foreground);
		white-space: pre-wrap;
		text-wrap: pretty;
	}
</style>
