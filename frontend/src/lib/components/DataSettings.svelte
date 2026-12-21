<script lang="ts">
	import { Download, RefreshCw } from '@lucide/svelte';
	import { ExportData, PickFolder, RebuildSearchIndex } from '#lib/api/index.ts';
	import { isMobile } from '#lib/platform.ts';

	let exportMessage = $state('');
	let exportError = $state(false);
	let rebuildMessage = $state('');
	let busy = $state(false);

	async function exportAll() {
		const dir = await PickFolder('Choose where to save your export');
		if (!dir) return;
		busy = true;
		try {
			const path = await ExportData(dir);
			exportMessage = `Exported to ${path}`;
			exportError = false;
		} catch (e) {
			exportMessage = String(e);
			exportError = true;
		} finally {
			busy = false;
		}
	}

	async function rebuild() {
		busy = true;
		try {
			await RebuildSearchIndex();
			rebuildMessage = 'Search index rebuilt.';
		} catch (e) {
			rebuildMessage = String(e);
		} finally {
			busy = false;
		}
	}

	const button =
		'inline-flex w-fit items-center gap-2 rounded-md border border-input px-3 py-1.5 text-sm hover:bg-muted disabled:opacity-50';
</script>

<section class="flex flex-col gap-4">
	<h2 class="text-sm font-semibold">Your data</h2>
	<div class="flex flex-col gap-2">
		{#if isMobile}
			<!-- Android has no folder picker for the dialog plugin. -->
			<p class="text-sm text-muted-foreground">
				Everything stays on this phone. Exporting from Android isn’t available yet.
			</p>
		{:else}
			<p class="text-sm text-muted-foreground">
				Everything stays on this computer. Export a copy at any time: notes and journal entries as
				Markdown files, and everything as JSON.
			</p>
			<button class={button} disabled={busy} onclick={exportAll}>
				<Download class="size-4" /> Export…
			</button>
		{/if}
		{#if exportMessage}
			<p
				class="text-sm break-all {exportError ? 'text-destructive' : 'text-muted-foreground'}"
				role="status"
			>
				{exportMessage}
			</p>
		{/if}
	</div>
	<div class="flex flex-col gap-2">
		<p class="text-sm text-muted-foreground">
			If search ever misses something you know is there, rebuild its index from your data.
		</p>
		<button class={button} disabled={busy} onclick={rebuild}>
			<RefreshCw class="size-4" /> Rebuild search index
		</button>
		{#if rebuildMessage}
			<p class="text-sm text-muted-foreground" role="status">{rebuildMessage}</p>
		{/if}
	</div>
</section>
