<script lang="ts">
	import { getVersion } from "@tauri-apps/api/app";
	import { openUrl } from "@tauri-apps/plugin-opener";
	import { TabsIndicator, TabsList, TabsTab } from "@ui-sdk/svelte/tabs";

	import Badge from "#lib/components/ui/Badge.svelte";
	import ToolbarIncognito from "#lib/components/ToolbarIncognito.svelte";
	import ServerImportExport from "#lib/components/ServerImportExport.svelte";
	import ToolbarLightSwitch from "#lib/components/ToolbarLightSwitch.svelte";
	import ToolbarHotkeys from "#lib/components/ToolbarHotkeys.svelte";
	import ToolbarWebGL from "#lib/components/ToolbarWebGL.svelte";
</script>

<header class="header">
	<div class="inner">
		<button
			type="button"
			class="brand"
			aria-label="Open the FLC website"
			onclick={() => openUrl("https://foundry.ruleplaying.com/flc")}>
			<svg
				class="logo"
				viewBox="0 0 500 500"
				aria-hidden="true">
				<path
					class="logo-hex"
					d="M250,11.438l206.601,119.281l0,238.562l-206.601,119.281l-206.601,-119.281l0,-238.562l206.601,-119.281Z" />
				<path
					class="logo-bolt"
					d="M281.552,124.449c3.623,2.017 5.418,6.278 4.331,10.28l-24.035,88.115l87.693,0c4.964,0 9.049,4.085 9.049,9.049c0,2.293 -0.872,4.502 -2.437,6.178l-126.689,135.737c-1.711,1.838 -4.111,2.882 -6.622,2.882c-4.964,0 -9.049,-4.085 -9.049,-9.049c0,-0.811 0.109,-1.617 0.324,-2.399l24.035,-88.103l-87.693,0c-4.964,0 -9.049,-4.085 -9.049,-9.049c0,-2.293 0.872,-4.502 2.437,-6.178l126.689,-135.738c2.83,-3.027 7.395,-3.743 11.016,-1.725Z" />
			</svg>
			<span class="name">FLC</span>
			<svelte:boundary>
				<Badge mono>{await getVersion()}</Badge>
				{#snippet pending()}{/snippet}
				{#snippet failed()}{/snippet}
			</svelte:boundary>
		</button>

		<TabsList
			aria-label="Mode"
			class="tabs">
			<TabsTab value="join">Join Server</TabsTab>
			<TabsTab value="launch">Launch Server</TabsTab>
			<TabsIndicator />
		</TabsList>

		<div class="actions">
			<ToolbarIncognito />
			<ServerImportExport />
			<ToolbarLightSwitch />
			<ToolbarHotkeys />
			<ToolbarWebGL />
		</div>
	</div>
</header>

<style>
	.header {
		position: sticky;
		top: 0;
		z-index: 10;
		border-bottom: 1px solid var(--border);
		background: color-mix(in oklab, var(--rail) 92%, transparent);
		backdrop-filter: blur(8px);
	}

	.inner {
		display: grid;
		grid-template-columns: 1fr auto 1fr;
		align-items: center;
		gap: 1rem;
		max-width: 48rem;
		height: 3.5rem;
		margin-inline: auto;
		padding-inline: 1rem;
	}

	.brand {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		justify-self: start;
		border-radius: var(--radius);

		&:focus-visible {
			outline: 2px solid var(--primary);
			outline-offset: 2px;
		}
	}

	.logo {
		width: 1.75rem;
		height: 1.75rem;
	}

	.logo-hex {
		fill: var(--primary);
	}

	.logo-bolt {
		fill: var(--background);
	}

	.name {
		font-size: 1.125rem;
		font-weight: 600;
		letter-spacing: -0.02em;
	}

	.header :global(.tabs[data-slot="tabs-list"]) {
		position: relative;
		align-self: stretch;
		gap: 0.25rem;
		border-bottom: 0;
	}

	.header :global([data-slot="tabs-tab"]) {
		height: 100%;
		margin-bottom: 0;
		padding-inline: 1rem;
		border-bottom: 0;
	}

	.header :global([data-slot="tabs-tab"][data-selected]) {
		color: var(--foreground);
	}

	.header :global([data-slot="tabs-indicator"]) {
		position: absolute;
		bottom: -1px;
		left: var(--active-tab-left);
		width: var(--active-tab-width);
		height: 2px;
		border-radius: 2px 2px 0 0;
		background: var(--primary);
		transition:
			left 200ms var(--ease-out),
			width 200ms var(--ease-out);
	}

	.header :global([data-slot="tabs-indicator"]:not([data-visible])) {
		display: none;
	}

	.header :global([data-slot="tabs-indicator"][data-activation-direction="none"]) {
		transition: none;
	}

	.actions {
		display: flex;
		align-items: center;
		justify-self: end;
		gap: 0.25rem;
	}
</style>
