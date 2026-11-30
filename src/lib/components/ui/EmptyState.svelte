<script lang="ts">
	interface Props {
		title: string;
		description: string;
	}

	let { title, description }: Props = $props();
</script>

<div class="empty">
	<p class="empty-title">{title}</p>
	<p class="empty-description">{description}</p>
</div>

<style>
	.empty {
		display: grid;
		gap: 0.25rem;
		padding: 2.5rem 1.5rem;
		border: 1px dashed var(--border);
		border-radius: var(--radius-panel);
		text-align: center;
	}

	.empty-title {
		font-weight: 500;
	}

	.empty-description {
		color: var(--muted-foreground);
		font-size: 0.875rem;
	}
</style>
