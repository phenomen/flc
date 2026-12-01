<script lang="ts">
	import { CpuIcon } from "@lucide/svelte";
	import { Button } from "@ui-sdk/svelte/button";

	import Tip from "#lib/components/ui/Tip.svelte";

	type Status = "hardware" | "software" | "missing";

	// Renderers that draw on the CPU: Chromium's SwiftShader, Mesa's llvmpipe/softpipe/lavapipe,
	// and Windows' fallback driver.
	const SOFTWARE_RENDERER = /swiftshader|llvmpipe|softpipe|lavapipe|software|basic render driver/i;

	function getRenderer(gl: WebGL2RenderingContext) {
		const info = gl.getExtension("WEBGL_debug_renderer_info");
		const renderer = gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER);
		return typeof renderer === "string" ? renderer : "";
	}

	function createContext(failIfMajorPerformanceCaveat: boolean) {
		return document.createElement("canvas").getContext("webgl2", {
			powerPreference: "high-performance",
			failIfMajorPerformanceCaveat
		});
	}

	function detectGraphics(): { status: Status; renderer: string } {
		// The browser refuses a context with this flag when it would render in software.
		const accelerated = createContext(true);
		const gl = accelerated ?? createContext(false);
		if (!gl) return { status: "missing", renderer: "" };

		const renderer = getRenderer(gl);
		gl.getExtension("WEBGL_lose_context")?.loseContext();

		const software = !accelerated || SOFTWARE_RENDERER.test(renderer);
		return { status: software ? "software" : "hardware", renderer };
	}

	const { status, renderer } = detectGraphics();

	const summary = {
		hardware: "Hardware acceleration is on.",
		software: "Software rendering is on. Foundry VTT will be slow.",
		missing: "Neither hardware nor software rendering is available. Foundry VTT will not work."
	}[status];
</script>

<Tip
	label="Graphics"
	description={renderer ? `${summary} Renderer: ${renderer}` : summary}>
	{#snippet children(props)}
		<Button
			{...props}
			class="webgl"
			data-status={status}
			data-variant="ghost"
			data-size="icon">
			<CpuIcon aria-hidden="true" />
		</Button>
	{/snippet}
</Tip>

<style>
	:global(.webgl[data-slot="button"]) {
		cursor: help;

		&[data-status="hardware"] {
			color: var(--success);
		}

		&[data-status="software"] {
			color: var(--primary);
		}

		&[data-status="missing"] {
			color: var(--destructive);
		}
	}
</style>
