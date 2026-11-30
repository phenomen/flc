<script lang="ts">
	import { MoonIcon, SunIcon } from "@lucide/svelte";
	import { Button } from "@ui-sdk/svelte/button";
	import { usePreference } from "@ui-sdk/svelte/preferences";

	import Tip from "#lib/components/ui/Tip.svelte";
	import { colorScheme } from "#lib/stores/color-scheme.js";

	const scheme = usePreference(colorScheme);
	const dark = $derived(scheme.current.resolved === "dark");
</script>

<Tip label="Toggle theme">
	{#snippet children(props)}
		<Button
			{...props}
			data-variant="ghost"
			data-size="icon"
			onclick={(event) => colorScheme.set(dark ? "light" : "dark", { reason: "press", event })}>
			{#if dark}
				<MoonIcon aria-hidden="true" />
			{:else}
				<SunIcon aria-hidden="true" />
			{/if}
		</Button>
	{/snippet}
</Tip>
