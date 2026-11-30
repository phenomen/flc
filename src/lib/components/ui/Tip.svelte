<script lang="ts">
	import type { Snippet } from "svelte";
	import { Tooltip, TooltipContent, TooltipTrigger } from "@ui-sdk/svelte/tooltip";

	interface Props {
		label: string;
		description?: string;
		side?: "top" | "bottom" | "left" | "right";
		closeOnPress?: boolean;
		children: Snippet<[Record<string, unknown>]>;
	}

	let { label, description, side = "bottom", closeOnPress = true, children }: Props = $props();
</script>

<Tooltip
	type="label"
	{closeOnPress}>
	<TooltipTrigger>
		{#snippet render({ props })}
			{@render children(props)}
		{/snippet}
	</TooltipTrigger>
	<TooltipContent {side}>
		{#if description}
			<strong class="tip-title">{label}</strong>
			<span>{description}</span>
		{:else}
			{label}
		{/if}
	</TooltipContent>
</Tooltip>

<style>
	.tip-title {
		display: block;
		font-weight: 600;
	}
</style>
