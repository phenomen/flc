<script lang="ts">
	import {
		AlertDialog,
		AlertDialogBackdrop,
		AlertDialogClose,
		AlertDialogContent,
		AlertDialogDescription,
		AlertDialogTitle,
		type createConfirm
	} from "@ui-sdk/svelte/alert-dialog";
	import type { DialogContentState } from "@ui-sdk/svelte/dialog";

	interface Props {
		confirm: ReturnType<typeof createConfirm<{ label: string }>>;
	}

	let { confirm }: Props = $props();
</script>

<AlertDialog controller={confirm.controller}>
	<AlertDialogBackdrop />
	<AlertDialogContent>
		{#snippet children(state: DialogContentState<{ label: string }>)}
			<div class="stack">
				<AlertDialogTitle>Delete {state.payload?.label}?</AlertDialogTitle>
				<AlertDialogDescription>
					The server is removed from your list. This can't be undone.
				</AlertDialogDescription>
			</div>
			<div class="dialog-actions">
				<AlertDialogClose>Cancel</AlertDialogClose>
				<AlertDialogClose
					data-variant="destructive"
					value="confirm">
					Delete
				</AlertDialogClose>
			</div>
		{/snippet}
	</AlertDialogContent>
</AlertDialog>

<style>
	.stack {
		display: grid;
		gap: 0.375rem;
	}
</style>
