import { createColorScheme, createLocalStorage, createPreference } from "@ui-sdk/core";

export const THEMES = ["system", "sunrise", "light", "sunset", "dark"] as const;
export type Theme = (typeof THEMES)[number];

export function isTheme(value: string): value is Theme {
	return (THEMES as readonly string[]).includes(value);
}

export const colorScheme = createPreference({
	values: THEMES,
	defaultValue: "system",
	attribute: "data-color-scheme",
	storage: createLocalStorage("color-scheme"),
	global: true
});

export const systemColorScheme = createColorScheme();
