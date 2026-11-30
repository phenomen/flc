<script lang="ts">
	import ServerGrid from "#lib/components/ServerGrid.svelte";
	import NodeserverGrid from "#lib/components/NodeserverGrid.svelte";
	import NodeserverLauncher from "#lib/components/NodeserverLauncher.svelte";
	import * as Tabs from "#lib/components/ui/tabs/index.js";
	import ServerAdd from "#lib/components/ServerAdd.svelte";
	import NodeserverAdd from "#lib/components/NodeserverAdd.svelte";
</script>

<main class="container mx-auto grid max-w-3xl gap-2 py-2">
	<Tabs.Content
		value="join"
		class="space-y-4">
		<ServerAdd />
		<ServerGrid />
	</Tabs.Content>
	<Tabs.Content
		value="launch"
		class="space-y-4">
		<NodeserverAdd />
		<NodeserverLauncher />
		<NodeserverGrid />
	</Tabs.Content>
</main>
