<script lang="ts">
	import { HatGlassesIcon } from "@lucide/svelte";
	import { Toggle } from "@ui-sdk/svelte/toggle";

	import Tip from "#lib/components/ui/Tip.svelte";
	import { incognito } from "#lib/scripts/settings.svelte.js";
</script>

<Tip
	label="Incognito mode"
	description="New Foundry windows open with a fresh, unshared cache, so you can sign in as different users on the same server. For example, a normal window for the GM and an incognito one for a player.">
	{#snippet children(props)}
		<Toggle
			{...props}
			data-variant="ghost"
			data-size="icon"
			bind:pressed={incognito.current}>
			<HatGlassesIcon aria-hidden="true" />
		</Toggle>
	{/snippet}
</Tip>
