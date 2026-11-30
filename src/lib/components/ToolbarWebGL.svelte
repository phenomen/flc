<script lang="ts">
	import { CpuIcon } from "@lucide/svelte";
	import { Button } from "@ui-sdk/svelte/button";

	import Tip from "#lib/components/ui/Tip.svelte";

	function detectWebGL() {
		const gl = document.createElement("canvas").getContext("webgl2", {
			powerPreference: "high-performance"
		});

		return {
			webgl: Boolean(gl),
			highPerformance: gl?.getContextAttributes()?.powerPreference === "high-performance"
		};
	}

	const { webgl, highPerformance } = detectWebGL();
	const status = webgl && highPerformance ? "ok" : webgl ? "partial" : "missing";
</script>

<Tip
	label="Graphics"
	description={[
		webgl ? "WebGL2 is available." : "WebGL2 is not available.",
		highPerformance
			? "A high-performance GPU is available."
			: "A high-performance GPU is not available."
	].join(" ")}>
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

		&[data-status="ok"] {
			color: var(--success);
		}

		&[data-status="partial"] {
			color: var(--primary);
		}

		&[data-status="missing"] {
			color: var(--destructive);
		}
	}
</style>
