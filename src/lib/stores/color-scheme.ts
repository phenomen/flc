import { createColorScheme, createLocalStorage } from "@ui-sdk/core";

export const colorScheme = createColorScheme({
	defaultValue: "system",
	storage: createLocalStorage("color-scheme"),
	global: true
});
