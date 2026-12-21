<script lang="ts">
	import { navigate } from '#lib/navigate.ts';
	import { page } from '$app/state';
	import { Plus } from '@lucide/svelte';
	import { ListNotes, CreateNote, type Note } from '#lib/api/index.ts';
	import { changes } from '#lib/changes.svelte.ts';
	import { localToday } from '#lib/dates.ts';
	import { attempt, toasts } from '#lib/toast.svelte.ts';
	import NoteEditor from '#lib/components/memory/NoteEditor.svelte';
	import Journal from '#lib/components/memory/Journal.svelte';

	const params = $derived(page.url.searchParams);
	const tab = $derived(params.get('tab') === 'journal' ? 'journal' : 'notes');
	const noteId = $derived(params.get('note'));
	const date = $derived(params.get('date') ?? localToday());

	let notes = $state<Note[]>([]);

	const go = (query: Record<string, string>) => navigate('/memory', query);

	$effect(() => {
		void changes.version;
		ListNotes()
			.then((n) => (notes = n))
			.catch((e) => toasts.error(String(e)));
	});

	async function newNote() {
		const note = await attempt(() => CreateNote({ title: '', body: '' }));
		if (note) {
			changes.bump();
			go({ note: note.id });
		}
	}

	const preview = (body: string) =>
		body
			.replace(/[#*`>_-]/g, '')
			.trim()
			.split('\n')[0];
	const tabs = [
		{ key: 'notes', label: 'Notes' },
		{ key: 'journal', label: 'Journal' }
	];
</script>

<svelte:head>
	<title>{tab === 'journal' ? 'Journal' : 'Notes'} · Memory · Chitta</title>
</svelte:head>

<div class="flex min-h-0 flex-1 flex-col">
	<div class="flex items-center gap-6 border-b border-border/50 px-4 pt-4 md:px-6">
		<h1 class="pb-3 text-lg font-semibold">Memory</h1>
		<nav aria-label="Memory sections" class="flex gap-1">
			{#each tabs as t (t.key)}
				<button
					aria-current={tab === t.key ? 'page' : undefined}
					onclick={() => go(t.key === 'journal' ? { tab: 'journal' } : {})}
					class="-mb-px border-b-2 px-3 pb-3 text-sm font-medium transition-colors {tab === t.key
						? 'border-primary text-foreground'
						: 'border-transparent text-muted-foreground hover:text-foreground'}"
				>
					{t.label}
				</button>
			{/each}
		</nav>
	</div>

	{#if tab === 'journal'}
		<Journal {date} ondate={(d) => go({ tab: 'journal', date: d })} />
	{:else}
		<div class="flex min-h-0 flex-1">
			<aside
				aria-label="Notes"
				class="w-full shrink-0 flex-col gap-1 overflow-y-auto p-3 md:flex md:w-64 md:border-r md:border-border/50 {noteId
					? 'hidden'
					: 'flex'}"
			>
				<button
					onclick={newNote}
					class="mb-2 flex h-8 items-center gap-2 rounded-md px-2 text-sm text-muted-foreground hover:bg-muted/50 hover:text-foreground"
				>
					<Plus class="size-4" /> New note
				</button>
				{#each notes as note (note.id)}
					<button
						aria-current={noteId === note.id ? 'page' : undefined}
						onclick={() => go({ note: note.id })}
						class="flex flex-col rounded-md px-2 py-1.5 text-left {noteId === note.id
							? 'bg-muted'
							: 'hover:bg-muted/50'}"
					>
						<span class="truncate text-sm font-medium">{note.title || 'Untitled'}</span>
						<span class="truncate text-xs text-muted-foreground">
							{preview(note.body) || new Date(note.updatedAt).toLocaleDateString()}
						</span>
					</button>
				{:else}
					<p class="px-2 text-xs text-muted-foreground">
						No notes yet. Write one here, or capture a thought with the Capture button.
					</p>
				{/each}
			</aside>
			{#if noteId}
				<NoteEditor {noteId} ondeleted={() => go({})} />
			{:else}
				<p class="hidden p-6 text-sm text-muted-foreground md:block">
					Pick a note, or start a new one.
				</p>
			{/if}
		</div>
	{/if}
</div>
