<script lang="ts">
	import { TabsPanel } from "@ui-sdk/svelte/tabs";

	import ServerList from "#lib/components/ServerList.svelte";
	import NodeserverList from "#lib/components/NodeserverList.svelte";
	import NodeserverLauncher from "#lib/components/NodeserverLauncher.svelte";
</script>

<main class="page">
	<TabsPanel
		value="join"
		class="panel">
		<ServerList />
	</TabsPanel>
	<TabsPanel
		value="launch"
		class="panel">
		<NodeserverLauncher />
		<NodeserverList />
	</TabsPanel>
</main>

<style>
	.page {
		width: 100%;
		max-width: 48rem;
		margin-inline: auto;
		padding: 1.5rem 1rem 4rem;
	}

	.page :global(.panel[data-slot="tabs-panel"]) {
		display: grid;
		gap: 1.5rem;
		padding: 0;
		font-size: 1rem;
	}

	.page :global(.panel[data-slot="tabs-panel"][hidden]) {
		display: none;
	}
</style>
