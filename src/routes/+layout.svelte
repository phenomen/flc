<script lang="ts">
	import "../app.css";
	import "@ui-sdk/core/web.css";

	import { onMount } from "svelte";
	import { Preferences } from "@ui-sdk/svelte/preferences";
	import { Tabs } from "@ui-sdk/svelte/tabs";

	import { colorScheme } from "#lib/stores/color-scheme.js";
	import { registerShortcuts } from "#lib/scripts/shortcuts.svelte.js";
	import Header from "#lib/components/Header.svelte";
	import Updater from "#lib/components/Updater.svelte";

	let { children } = $props();

	onMount(async () => {
		await registerShortcuts();
	});
</script>

<Preferences preferences={[colorScheme]}>
	<Tabs
		defaultValue="join"
		class="app">
		<Header />
		{@render children?.()}
	</Tabs>

	<Updater />
</Preferences>

<style>
	:global(.app[data-slot="tabs"]) {
		min-height: 100svh;
	}
</style>
