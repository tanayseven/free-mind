<script lang="ts">
	import { resolve } from '$app/paths';
	import { onDestroy } from 'svelte';
	import { Trash2, X, ListTodo, FolderOpen } from '@lucide/svelte';
	import {
		GetNote,
		UpdateNote,
		DeleteNote,
		RestoreNote,
		NoteLinks,
		LinkNote,
		UnlinkNote,
		type Linked,
		type LinkTarget
	} from '#lib/api/index.ts';
	import { createAutosave } from '#lib/autosave.svelte.ts';
	import { changes } from '#lib/changes.svelte.ts';
	import { toasts } from '#lib/toast.svelte.ts';
	import Markdown from './Markdown.svelte';
	import LinkPicker from './LinkPicker.svelte';

	let { noteId, ondeleted }: { noteId: string; ondeleted: () => void } = $props();

	let title = $state('');
	let body = $state('');
	let links = $state<Linked[]>([]);
	let preview = $state(false);
	let missing = $state(false);
	let loadedId = $state<string | null>(null);

	const autosave = createAutosave(async () => {
		if (!loadedId) return;
		await UpdateNote(loadedId, { title, body });
		changes.bump();
	});

	$effect(() => {
		const id = noteId;
		// Save the note being left before showing the next one.
		autosave.flush().then(async () => {
			try {
				const note = await GetNote(id);
				title = note.title;
				body = note.body;
				links = await NoteLinks(id);
				loadedId = id;
				missing = false;
				preview = note.body.trim() !== '';
			} catch {
				missing = true;
				loadedId = null;
			}
		});
	});

	onDestroy(() => autosave.flush());

	async function link(entity: LinkTarget, id: string) {
		if (!loadedId) return;
		try {
			await LinkNote(loadedId, entity, id);
			links = await NoteLinks(loadedId);
		} catch (e) {
			toasts.error(String(e));
		}
	}

	async function unlink(item: Linked) {
		if (!loadedId || item.entity === 'note') return;
		await UnlinkNote(loadedId, item.entity, item.id);
		links = await NoteLinks(loadedId);
	}

	async function remove() {
		if (!loadedId) return;
		const id = loadedId;
		await autosave.flush();
		try {
			await DeleteNote(id);
			changes.bump();
			toasts.show('Note deleted', () => RestoreNote(id));
			ondeleted();
		} catch (e) {
			toasts.error(String(e));
		}
	}

	const saveText = $derived(
		{
			idle: '',
			pending: 'Editing…',
			saving: 'Saving…',
			saved: 'Saved',
			error: "Couldn't save. Keep this window open and try again."
		}[autosave.state]
	);
</script>

{#if missing}
	<p class="p-6 text-sm text-muted-foreground">This note no longer exists.</p>
{:else if loadedId}
	<div class="flex min-h-0 flex-1 flex-col gap-3 p-4 md:p-6">
		<a href={resolve('memory')} class="w-fit text-sm text-primary hover:underline md:hidden">
			← All notes
		</a>

		<div class="flex items-center gap-3">
			<input
				bind:value={title}
				oninput={autosave.touch}
				onblur={autosave.flush}
				placeholder="Untitled"
				aria-label="Title"
				class="min-w-0 flex-1 bg-transparent text-xl font-semibold outline-none placeholder:text-muted-foreground"
			/>
			<span
				class="text-xs {autosave.state === 'error' ? 'text-destructive' : 'text-muted-foreground'}"
				role="status"
			>
				{saveText}
			</span>

			<div role="radiogroup" aria-label="Mode" class="inline-flex gap-1 rounded-lg bg-muted p-1">
				{#each [false, true] as p (p)}
					<button
						role="radio"
						aria-checked={preview === p}
						onclick={() => (preview = p)}
						class="rounded-md px-2 py-0.5 text-xs font-medium {preview === p
							? 'bg-background shadow-sm'
							: 'text-muted-foreground'}"
					>
						{p ? 'Preview' : 'Edit'}
					</button>
				{/each}
			</div>
			<button
				aria-label="Delete note"
				class="text-muted-foreground hover:text-foreground"
				onclick={remove}
			>
				<Trash2 class="size-4" />
			</button>
		</div>

		{#if preview}
			<button
				class="min-h-40 flex-1 cursor-text overflow-y-auto text-left"
				aria-label="Edit note"
				onclick={() => (preview = false)}
			>
				{#if body.trim()}
					<Markdown source={body} />
				{:else}
					<span class="text-sm text-muted-foreground">Empty note. Click to write.</span>
				{/if}
			</button>
		{:else}
			<textarea
				bind:value={body}
				oninput={autosave.touch}
				onblur={autosave.flush}
				aria-label="Note"
				placeholder="Write in Markdown: # headings, - lists, **bold**, `code`…"
				class="min-h-40 flex-1 resize-none bg-transparent font-mono text-sm leading-relaxed outline-none placeholder:text-muted-foreground"
			></textarea>
		{/if}

		<div class="flex flex-col gap-2 border-t border-border/50 pt-3">
			<span class="text-xs font-medium text-muted-foreground">Linked to</span>
			{#if links.length}
				<ul class="flex flex-wrap gap-2">
					{#each links as l (l.entity + l.id)}
						<li class="flex items-center gap-1 rounded-md bg-muted px-2 py-1 text-sm">
							{#if l.entity === 'task'}<ListTodo class="size-3.5" />{:else}<FolderOpen
									class="size-3.5"
								/>{/if}
							<a
								class="hover:underline"
								href="{resolve('tasks')}?{l.entity === 'task' ? 'task' : 'project'}={l.id}"
							>
								{l.title}
							</a>

							<button
								aria-label="Unlink {l.title}"
								class="text-muted-foreground hover:text-foreground"
								onclick={() => unlink(l)}
							>
								<X class="size-3.5" />
							</button>
						</li>
					{/each}
				</ul>
			{/if}
			<div class="max-w-sm">
				<LinkPicker onpick={link} exclude={links.map((l) => l.id)} />
			</div>
		</div>
	</div>
{/if}
