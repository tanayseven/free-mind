<script lang="ts">
	import { ListTodo, FileText, FolderOpen, Archive } from '@lucide/svelte';
	import type { InboxItem, InboxTarget } from '#lib/api/index.ts';

	let {
		items,
		onprocess
	}: {
		items: InboxItem[];
		onprocess: (item: InboxItem, target: InboxTarget) => void;
	} = $props();

	const actions: { target: InboxTarget; label: string; key: string; icon: typeof ListTodo }[] = [
		{ target: 'task', label: 'Task', key: 't', icon: ListTodo },
		{ target: 'note', label: 'Note', key: 'n', icon: FileText },
		{ target: 'project', label: 'Project', key: 'p', icon: FolderOpen },
		{ target: 'archive', label: 'Archive', key: 'a', icon: Archive }
	];

	const kindLabel: Record<string, string> = {
		task: 'Task',
		note: 'Note',
		idea: 'Idea',
		question: 'Question',
		reminder: 'Reminder'
	};

	function captured(at: string): string {
		return new Date(at).toLocaleString(undefined, {
			day: 'numeric',
			month: 'short',
			hour: 'numeric',
			minute: '2-digit'
		});
	}

	// With a row focused, a single key sorts it.
	function onkeydown(e: KeyboardEvent, item: InboxItem) {
		if (e.metaKey || e.ctrlKey || e.altKey) return;
		const action = actions.find((a) => a.key === e.key.toLowerCase());
		if (action) {
			e.preventDefault();
			onprocess(item, action.target);
		}
	}
</script>

{#if items.length === 0}
	<p class="px-3 py-8 text-sm text-muted-foreground">
		Nothing to sort. Anything you capture lands here first.
	</p>
{:else}
	<p class="px-3 pb-2 text-xs text-muted-foreground">
		Sort each item when you're ready. With a row selected: <kbd>t</kbd> task, <kbd>n</kbd> note,
		<kbd>p</kbd> project, <kbd>a</kbd> archive.
	</p>
	<ul class="flex flex-col gap-1">
		{#each items as item (item.id)}
			<!-- Each row takes focus so one key can sort it; the buttons inside do the same by mouse. -->
			<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
			<li
				tabindex="0"
				aria-label={item.title}
				onkeydown={(e) => onkeydown(e, item)}
				class="flex items-start gap-3 rounded-md px-3 py-2 hover:bg-muted/50 focus-visible:bg-muted focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
			>
				<div class="flex min-w-0 flex-1 flex-col gap-0.5">
					<span class="text-sm font-medium">{item.title}</span>
					{#if item.body}
						<span class="line-clamp-2 text-sm whitespace-pre-line text-muted-foreground">
							{item.body}
						</span>
					{/if}
					<span class="text-xs text-muted-foreground">
						{kindLabel[item.kind]} · {captured(item.createdAt)}
					</span>
				</div>
				<div class="flex shrink-0 gap-1">
					{#each actions as a (a.target)}
						<button
							title="{a.label} ({a.key})"
							aria-label={a.target === 'archive'
								? `Archive “${item.title}”`
								: `Make “${item.title}” a ${a.label.toLowerCase()}`}
							onclick={() => onprocess(item, a.target)}
							class="inline-flex h-7 items-center gap-1 rounded-md px-2 text-xs text-muted-foreground hover:bg-background hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
						>
							<a.icon class="size-3.5" />
							{a.label}
						</button>
					{/each}
				</div>
			</li>
		{/each}
	</ul>
{/if}
