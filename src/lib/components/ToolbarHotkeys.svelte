<script lang="ts">
	import { KeyboardIcon } from "@lucide/svelte";
	import {
		Popover,
		PopoverContent,
		PopoverDescription,
		PopoverTitle,
		PopoverTrigger
	} from "@ui-sdk/svelte/popover";

	import Tip from "#lib/components/ui/Tip.svelte";

	const hotkeys = [
		{ action: "Toggle fullscreen", key: "F11" },
		{ action: "Zoom in", key: "+" },
		{ action: "Zoom out", key: "-" },
		{ action: "Reset zoom", key: "0" }
	];
</script>

<Popover>
	<Tip label="Hotkeys">
		{#snippet children(props)}
			<PopoverTrigger
				{...props}
				data-variant="ghost"
				data-size="icon">
				<KeyboardIcon aria-hidden="true" />
			</PopoverTrigger>
		{/snippet}
	</Tip>
	<PopoverContent
		side="bottom"
		align="end"
		class="hotkeys">
		<PopoverTitle>Hotkeys</PopoverTitle>
		<PopoverDescription>In a Foundry VTT window</PopoverDescription>
		<dl>
			{#each hotkeys as hotkey (hotkey.action)}
				<div class="row">
					<dt>{hotkey.action}</dt>
					<dd><kbd>Ctrl/⌘</kbd> <kbd>{hotkey.key}</kbd></dd>
				</div>
			{/each}
		</dl>
	</PopoverContent>
</Popover>

<style>
	:global(.hotkeys[data-slot="popover-content"]) {
		width: 16rem;
	}

	dl {
		display: grid;
		gap: 0.375rem;
		margin-top: 0.25rem;
	}

	.row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		font-size: 0.8125rem;
	}

	dd {
		display: flex;
		gap: 0.25rem;
	}

	kbd {
		min-width: 1.5rem;
		background: var(--control);
		font-family: var(--font-mono);
		text-align: center;
	}
</style>
