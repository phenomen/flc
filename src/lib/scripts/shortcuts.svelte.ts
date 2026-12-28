import { getAllWindows } from "@tauri-apps/api/window";
import { register, unregister } from "@tauri-apps/plugin-global-shortcut";

async function toggleFullscreen() {
	const windows = await getAllWindows();
	const foundryWindows = windows.filter((window) => window.label.includes("foundry"));

	for (const window of foundryWindows) {
		const fullscreen = await window.isFullscreen();
		await window.setFullscreen(!fullscreen);
	}
}

export async function registerShortcuts() {
	try {
		await unregister("CommandOrControl+F11").catch(() => {});

		await register("CommandOrControl+F11", (event) => {
			if (event.state === "Pressed") {
				toggleFullscreen().catch((error: unknown) => {
					console.warn("Failed to toggle fullscreen:", error);
				});
			}
		});
	} catch (error) {
		console.warn("Failed to register global shortcuts:", error);
	}
}
