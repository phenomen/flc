<script lang="ts">
	import { MonitorIcon, MoonIcon, SunIcon, SunriseIcon, SunsetIcon } from "@lucide/svelte";
	import {
		Menu,
		MenuContent,
		MenuItemIcon,
		MenuItemIndicator,
		MenuRadioGroup,
		MenuRadioItem,
		MenuSeparator,
		MenuTrigger
	} from "@ui-sdk/svelte/menu";
	import { usePreference } from "@ui-sdk/svelte/preferences";

	import Tip from "#lib/components/ui/Tip.svelte";
	import { colorScheme, isTheme, systemColorScheme, type Theme } from "#lib/stores/color-scheme.js";

	const scheme = usePreference(colorScheme);
	const system = usePreference(systemColorScheme);

	const active = $derived(
		scheme.current.value === "system"
			? system.current.system === "dark"
				? "dark"
				: "light"
			: scheme.current.value
	);

	const themes: { value: Theme; label: string; icon: typeof SunIcon }[] = [
		{ value: "sunrise", label: "Sunrise", icon: SunriseIcon },
		{ value: "light", label: "Morning", icon: SunIcon },
		{ value: "sunset", label: "Sunset", icon: SunsetIcon },
		{ value: "dark", label: "Midnight", icon: MoonIcon }
	];
</script>

<Menu>
	<Tip label="Theme">
		{#snippet children(props)}
			<MenuTrigger
				{...props}
				data-variant="ghost"
				data-size="icon">
				{#if active === "dark"}
					<MoonIcon aria-hidden="true" />
				{:else if active === "sunset"}
					<SunsetIcon aria-hidden="true" />
				{:else if active === "sunrise"}
					<SunriseIcon aria-hidden="true" />
				{:else}
					<SunIcon aria-hidden="true" />
				{/if}
			</MenuTrigger>
		{/snippet}
	</Tip>
	<MenuContent
		side="bottom"
		align="end"
		class="theme-menu">
		<MenuRadioGroup
			value={scheme.current.value}
			onValueChange={(value, details) => {
				if (isTheme(value)) colorScheme.set(value, { reason: "press", event: details.event });
			}}>
			{#each themes as option (option.value)}
				{const Icon = $derived(option.icon)}
				<MenuRadioItem
					value={option.value}
					closeOnSelect>
					<MenuItemIndicator />
					<MenuItemIcon>
						<Icon aria-hidden="true" />
					</MenuItemIcon>
					{option.label}
				</MenuRadioItem>
			{/each}
			<MenuSeparator />
			<MenuRadioItem
				value="system"
				closeOnSelect>
				<MenuItemIndicator />
				<MenuItemIcon>
					<MonitorIcon aria-hidden="true" />
				</MenuItemIcon>
				System
			</MenuRadioItem>
		</MenuRadioGroup>
	</MenuContent>
</Menu>

<style>
	:global(.theme-menu[data-slot="menu-content"]) {
		min-width: 9rem;
	}

	:global(.theme-menu [data-slot="menu-item-icon"]) {
		color: var(--muted-foreground);
	}

	:global(
		.theme-menu
			[data-slot="menu-radio-item"]:is([data-checked], [data-highlighted])
			[data-slot="menu-item-icon"]
	) {
		color: var(--foreground);
	}
</style>
