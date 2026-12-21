<script lang="ts">
	import { Dialog } from 'bits-ui';
	import { navigate } from '#lib/navigate.ts';
	import {
		ListTodo,
		FolderOpen,
		FileText,
		BookOpen,
		Inbox,
		History,
		ListChecks
	} from '@lucide/svelte';
	import { Search, type SearchHit } from '#lib/api/index.ts';
	import { splitHighlights } from '#lib/highlight.ts';

	let { open = $bindable(false) }: { open?: boolean } = $props();

	let query = $state('');
	let hits = $state<SearchHit[]>([]);
	let selected = $state(0);
	let error = $state('');

	const icons = {
		task: ListTodo,
		project: FolderOpen,
		note: FileText,
		journal: BookOpen,
		inbox: Inbox,
		context: History,
		plan: ListChecks
	};
	const labels = {
		task: 'Task',
		project: 'Project',
		note: 'Note',
		journal: 'Journal',
		inbox: 'Inbox',
		context: 'Where you left off',
		plan: 'Day plan'
	};

	$effect(() => {
		if (open) {
			query = '';
			hits = [];
			error = '';
		}
	});

	// Search as the user types, a moment after they pause.
	$effect(() => {
		const q = query;
		if (!q.trim()) {
			hits = [];
			return;
		}
		const timer = setTimeout(async () => {
			try {
				hits = await Search(q);
				selected = 0;
				error = '';
			} catch (e) {
				error = String(e);
			}
		}, 120);
		return () => clearTimeout(timer);
	});

	const plain = (text: string) =>
		splitHighlights(text)
			.map((p) => p.text)
			.join('');

	function openHit(hit: SearchHit) {
		open = false;
		if (hit.entity === 'task' || hit.entity === 'context') navigate('/tasks', { task: hit.id });
		else if (hit.entity === 'project') navigate('/tasks', { project: hit.id });
		else if (hit.entity === 'inbox') navigate('/tasks', { view: 'inbox' });
		else if (hit.entity === 'note') navigate('/memory', { note: hit.id });
		else navigate('/memory', { tab: 'journal', date: plain(hit.title) });
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.key === 'ArrowDown') {
			e.preventDefault();
			selected = Math.min(selected + 1, hits.length - 1);
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			selected = Math.max(selected - 1, 0);
		} else if (e.key === 'Enter' && hits[selected]) {
			e.preventDefault();
			openHit(hits[selected]);
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Portal>
		<Dialog.Overlay class="fixed inset-0 z-40 bg-black/30" />
		<Dialog.Content
			class="fixed top-[15%] left-1/2 z-50 flex max-h-[70vh] w-[min(40rem,90vw)] -translate-x-1/2 flex-col overflow-hidden rounded-xl border border-border bg-popover text-popover-foreground shadow-lg"
		>
			<Dialog.Title class="sr-only">Search</Dialog.Title>
			<Dialog.Description class="sr-only">
				Search tasks, projects, notes, journal entries and your inbox.
			</Dialog.Description>
			<input
				bind:value={query}
				{onkeydown}
				role="combobox"
				aria-expanded={hits.length > 0}
				aria-controls="search-results"
				aria-label="Search"
				placeholder="Search tasks, notes, projects, journal…"
				class="w-full border-b border-border bg-transparent px-4 py-3 text-base outline-none placeholder:text-muted-foreground"
			/>
			<ul id="search-results" role="listbox" class="overflow-y-auto p-2">
				{#each hits as hit, i (hit.entity + hit.id)}
					{@const Icon = icons[hit.entity]}
					<li role="option" aria-selected={i === selected}>
						<button
							class="flex w-full items-start gap-3 rounded-md px-3 py-2 text-left {i === selected
								? 'bg-muted'
								: 'hover:bg-muted/60'}"
							onmouseenter={() => (selected = i)}
							onclick={() => openHit(hit)}
						>
							<Icon class="mt-0.5 size-4 shrink-0 text-muted-foreground" />
							<span class="flex min-w-0 flex-1 flex-col">
								<span class="truncate text-sm font-medium">
									{#each splitHighlights(hit.title || 'Untitled') as part, j (j)}
										{#if part.match}<mark class="rounded-sm bg-primary/20 text-inherit">
												{part.text}
											</mark>{:else}{part.text}{/if}
									{/each}
								</span>
								{#if hit.snippet}
									<span class="line-clamp-2 text-xs text-muted-foreground">
										{#each splitHighlights(hit.snippet) as part, j (j)}
											{#if part.match}<mark class="rounded-sm bg-primary/20 text-inherit">
													{part.text}
												</mark>{:else}{part.text}{/if}
										{/each}
									</span>
								{/if}
							</span>
							<span class="shrink-0 text-xs text-muted-foreground">{labels[hit.entity]}</span>
						</button>
					</li>
				{/each}
			</ul>
			{#if error}
				<p class="px-4 pb-3 text-sm text-destructive">{error}</p>
			{:else if query.trim() && hits.length === 0}
				<p class="px-4 pb-4 text-sm text-muted-foreground">Nothing found for “{query.trim()}”.</p>
			{:else if !query.trim()}
				<p class="px-4 pb-4 text-sm text-muted-foreground">
					Type to search. ↑↓ to move, Enter to open.
				</p>
			{/if}
		</Dialog.Content>
	</Dialog.Portal>
</Dialog.Root>
