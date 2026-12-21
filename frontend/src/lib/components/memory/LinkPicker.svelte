<script lang="ts">
	import { Search, type SearchHit, type LinkTarget } from '#lib/api/index.ts';
	import { splitHighlights } from '#lib/highlight.ts';

	let {
		onpick,
		exclude = []
	}: { onpick: (entity: LinkTarget, id: string) => void; exclude?: string[] } = $props();

	let query = $state('');
	let hits = $state<SearchHit[]>([]);

	$effect(() => {
		const q = query;
		if (!q.trim()) {
			hits = [];
			return;
		}
		const timer = setTimeout(async () => {
			const all = await Search(q, 20).catch(() => []);
			hits = all
				.filter((h) => h.entity === 'task' || h.entity === 'project')
				.filter((h) => !exclude.includes(h.id))
				.slice(0, 6);
		}, 120);
		return () => clearTimeout(timer);
	});

	const plain = (text: string) =>
		splitHighlights(text)
			.map((p) => p.text)
			.join('');
</script>

<div class="relative">
	<input
		bind:value={query}
		aria-label="Link to a task or project"
		placeholder="Link to a task or project…"
		class="w-full rounded-md border border-input bg-background px-2 py-1 text-sm outline-none focus-visible:ring-1 focus-visible:ring-ring"
	/>
	{#if hits.length}
		<ul
			class="absolute z-10 mt-1 w-full overflow-hidden rounded-md border border-border bg-popover shadow-md"
		>
			{#each hits as hit (hit.id)}
				<li>
					<button
						class="flex w-full items-center justify-between gap-2 px-3 py-1.5 text-left text-sm hover:bg-muted"
						onclick={() => {
							onpick(hit.entity as LinkTarget, hit.id);
							query = '';
						}}
					>
						<span class="truncate">{plain(hit.title)}</span>
						<span class="text-xs text-muted-foreground">
							{hit.entity === 'task' ? 'Task' : 'Project'}
						</span>
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</div>
