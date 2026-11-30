<script lang="ts">
	import { onMount } from "svelte";
	import { check, type Update } from "@tauri-apps/plugin-updater";
	import { openUrl } from "@tauri-apps/plugin-opener";
	import { Button } from "@ui-sdk/svelte/button";
	import { Progress, ProgressIndicator, ProgressTrack } from "@ui-sdk/svelte/progress";

	let update = $state<Update | null>(null);
	let phase = $state<"available" | "downloading" | "installing" | "done">("available");
	let downloaded = $state(0);
	let total = $state(0);

	async function installUpdate() {
		phase = "downloading";

		await update?.downloadAndInstall((event) => {
			switch (event.event) {
				case "Started":
					total = event.data.contentLength ?? 0;
					break;
				case "Progress":
					downloaded += event.data.chunkLength;
					break;
				case "Finished":
					phase = "installing";
					break;
			}
		});

		phase = "done";
	}

	onMount(async () => {
		update = await check();
	});
</script>

{#if update}
	<footer class="updater">
		{#if phase === "available"}
			<p>FLC {update.version} is available.</p>
			<Button
				data-variant="solid"
				data-size="sm"
				onclick={installUpdate}>
				Update
			</Button>
			<Button
				data-variant="ghost"
				data-size="sm"
				onclick={() => openUrl("https://github.com/phenomen/flc/blob/main/CHANGELOG.md")}>
				Changelog
			</Button>
		{:else if phase === "downloading"}
			<p>Downloading FLC {update.version}…</p>
			<Progress
				class="progress"
				aria-label="Download progress"
				value={total ? downloaded : null}
				max={total || 100}>
				<ProgressTrack>
					<ProgressIndicator />
				</ProgressTrack>
			</Progress>
		{:else if phase === "installing"}
			<p>Installing…</p>
		{:else}
			<p>Update installed. Restart FLC to finish.</p>
		{/if}
	</footer>
{/if}

<style>
	.updater {
		position: fixed;
		inset-inline: 0;
		bottom: 0;
		z-index: 10;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.75rem;
		height: 3rem;
		padding-inline: 1rem;
		border-top: 1px solid var(--border);
		background: var(--rail);
		font-size: 0.875rem;
	}

	.updater :global(.progress[data-slot="progress"]) {
		width: 12rem;
		min-width: 0;
	}
</style>
