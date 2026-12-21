<script lang="ts">
	// End-of-session review of parked thoughts (FR-05.3): each goes to the
	// inbox or is let go. Links are shown as text and never opened.
	import { ListDistractions, ReviewDistraction, type Distraction } from '#lib/api/index.ts';
	import { changes } from '#lib/changes.svelte.ts';
	import { attempt } from '#lib/toast.svelte.ts';

	let { sessionId }: { sessionId: string } = $props();

	let items = $state<Distraction[]>([]);
	const open = $derived(items.filter((d) => !d.reviewedAt));

	$effect(() => {
		const id = sessionId;
		attempt(() => ListDistractions(id)).then((list) => {
			if (list) items = list;
		});
	});

	async function review(item: Distraction, toInbox: boolean) {
		const updated = await attempt(() => ReviewDistraction(item.id, toInbox));
		if (!updated) return;
		items = items.map((d) => (d.id === updated.id ? updated : d));
		if (toInbox) changes.bump();
	}

	async function sendAll() {
		for (const item of open) await review(item, true);
	}
</script>

{#if items.length}
	<section class="flex flex-col gap-2" aria-labelledby="parked-heading">
		<div class="flex items-center gap-2">
			<h3 id="parked-heading" class="text-sm font-semibold">Thoughts you parked</h3>
			{#if open.length > 1}
				<button
					class="ml-auto text-xs text-muted-foreground hover:text-foreground"
					onclick={sendAll}
				>
					Send all to inbox
				</button>
			{/if}
		</div>
		<ul class="flex flex-col divide-y divide-border rounded-md border border-border">
			{#each items as item (item.id)}
				<li class="flex items-center gap-2 px-3 py-2 text-sm">
					<span class="min-w-0 flex-1 break-words {item.reviewedAt ? 'text-muted-foreground' : ''}">
						{item.text}
					</span>
					{#if item.reviewedAt}
						<span class="text-xs text-muted-foreground">
							{item.inboxItemId ? 'In your inbox' : 'Let go'}
						</span>
					{:else}
						<button
							class="rounded-md px-2 py-1 text-xs font-medium hover:bg-muted"
							onclick={() => review(item, true)}
						>
							To inbox
						</button>
						<button
							class="rounded-md px-2 py-1 text-xs text-muted-foreground hover:bg-muted hover:text-foreground"
							onclick={() => review(item, false)}
						>
							Let it go
						</button>
					{/if}
				</li>
			{/each}
		</ul>
	</section>
{/if}
