<script lang="ts">
	import EstimatePicker from './EstimatePicker.svelte';
	import { resolve } from '$app/paths';
	import { X, Archive, Trash2, ArrowRight, FileText, Play } from '@lucide/svelte';
	import {
		GetTask,
		UpdateTask,
		SetTaskStatus,
		DeferTask,
		SetTaskArchived,
		DeleteTask,
		RestoreTask,
		TaskHistory,
		LinkedNotes,
		GetResumeCard,
		type ResumeCard as Card,
		type Task,
		type TaskInput,
		type TaskStatus,
		type TaskEvent,
		type Project,
		type Linked,
		type Level
	} from '#lib/api/index.ts';
	import { addDays, dueLabel, longDate } from '#lib/dates.ts';
	import { changes } from '#lib/changes.svelte.ts';
	import { toasts } from '#lib/toast.svelte.ts';
	import { focus } from '#lib/focus.svelte.ts';
	import { formatDuration } from '#lib/format.ts';
	import { navigate } from '#lib/navigate.ts';
	import ResumeCard from '#lib/components/focus/ResumeCard.svelte';
	import TaskReminders from './TaskReminders.svelte';

	let {
		taskId,
		today,
		projects,
		onclose
	}: { taskId: string; today: string; projects: Project[]; onclose: () => void } = $props();

	let task = $state<Task | null>(null);
	let form = $state<TaskInput>({ title: '' });
	let history = $state<TaskEvent[]>([]);
	let notes = $state<Linked[]>([]);
	let card = $state<Card | null>(null);
	let error = $state('');
	let missing = $state(false);

	const statuses: { value: TaskStatus; label: string }[] = [
		{ value: 'todo', label: 'To do' },
		{ value: 'doing', label: 'Doing' },
		{ value: 'waiting', label: 'Waiting' },
		{ value: 'done', label: 'Done' }
	];

	function toForm(t: Task): TaskInput {
		return {
			title: t.title,
			description: t.description,
			priority: t.priority,
			projectId: t.projectId,
			nextAction: t.nextAction,
			estimatedMinutes: t.estimatedMinutes,
			energyLevel: t.energyLevel,
			interestLevel: t.interestLevel,
			dueDate: t.dueDate
		};
	}

	async function loadExtras(id: string) {
		[history, notes, card] = await Promise.all([
			TaskHistory(id),
			LinkedNotes('task', id),
			GetResumeCard(id)
		]);
	}

	/** After the resume card saves a context, which may set the next action. */
	async function reload() {
		if (!task) return;
		const id = task.id;
		task = await GetTask(id);
		form = toForm(task);
		await loadExtras(id);
		changes.bump();
	}

	// Load when the selected task changes.
	$effect(() => {
		const id = taskId;
		missing = false;
		error = '';
		GetTask(id)
			.then((t) => {
				task = t;
				form = toForm(t);
				return loadExtras(id);
			})
			.catch(() => (missing = true));
	});

	async function run(action: () => Promise<Task>) {
		try {
			task = await action();
			error = '';
			changes.bump();
			await loadExtras(task.id);
		} catch (e) {
			error = String(e);
		}
	}

	function save() {
		if (!task) return;
		if (!form.title.trim()) {
			form.title = task.title; // a task always keeps a title
			return;
		}
		const id = task.id;
		return run(() => UpdateTask(id, $state.snapshot(form)));
	}

	async function setStatus(status: TaskStatus) {
		if (!task || task.status === status) return;
		const id = task.id;
		const previous = task.status;
		await run(() => SetTaskStatus(id, status));
		if (status === 'done' && !error) {
			toasts.show('Marked done', () => SetTaskStatus(id, previous));
		}
	}

	function defer(until: string | null) {
		if (!task) return;
		const id = task.id;
		run(() => DeferTask(id, until));
	}

	async function archive() {
		if (!task) return;
		const id = task.id;
		await run(() => SetTaskArchived(id, !task!.archivedAt));
		if (task?.archivedAt) {
			toasts.show('Archived', () => SetTaskArchived(id, false));
			onclose();
		}
	}

	async function remove() {
		if (!task) return;
		const id = task.id;
		try {
			await DeleteTask(id);
			changes.bump();
			toasts.show('Deleted', () => RestoreTask(id));
			onclose();
		} catch (e) {
			error = String(e);
		}
	}

	const numberOrNull = (v: string) => (v === '' ? null : Number(v));
	const orNull = <T extends string>(v: string) => (v === '' ? null : (v as T));

	const eventText: Record<string, (p: Record<string, unknown>) => string> = {
		created: () => 'Created',
		edited: (p) => `Edited ${(p.fields as string[] | undefined)?.join(', ') ?? ''}`,
		status: (p) => `Status: ${p.from} → ${p.to}`,
		deferred: (p) => (p.to ? `Deferred to ${p.to}` : 'Brought back'),
		archived: () => 'Archived',
		unarchived: () => 'Unarchived',
		deleted: () => 'Deleted',
		restored: () => 'Restored',
		focusStarted: () => 'Focus session started',
		focusEnded: (p) => `Focused for ${formatDuration(Number(p.focusedMs) || 0)}`
	};

	const field =
		'w-full rounded-md border border-input bg-background px-2 py-1.5 text-sm outline-none focus-visible:ring-1 focus-visible:ring-ring';
	const label = 'text-xs font-medium text-muted-foreground';
</script>

<aside
	aria-label="Task details"
	class="flex w-full shrink-0 flex-col gap-4 overflow-y-auto p-4 md:w-[22rem] md:border-l md:border-border/50 md:p-5"
>
	<div class="flex items-center justify-between">
		<span class={label}>Task</span>
		<button
			aria-label="Close"
			class="text-muted-foreground hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
			onclick={onclose}
		>
			<X class="size-4" />
		</button>
	</div>

	{#if missing}
		<p class="text-sm text-muted-foreground">This task no longer exists.</p>
	{:else if task}
		<input
			bind:value={form.title}
			onblur={save}
			aria-label="Title"
			class="w-full bg-transparent text-lg font-semibold outline-none"
		/>

		<label class="flex flex-col gap-1 rounded-md bg-primary/5 p-3">
			<span class="flex items-center gap-1 text-xs font-medium text-primary">
				<ArrowRight class="size-3.5" /> Next action
			</span>
			<input
				bind:value={form.nextAction}
				onblur={save}
				placeholder="The smallest step you could take next"
				class="w-full bg-transparent text-sm outline-none placeholder:text-muted-foreground"
			/>
		</label>

		{#if card}
			<ResumeCard {card} onchanged={reload} />
		{:else if task.status !== 'done'}
			<button
				class="inline-flex h-8 w-fit items-center gap-1.5 rounded-md border border-border px-3 text-sm font-medium hover:bg-muted disabled:opacity-60"
				disabled={focus.session !== null}
				title={focus.session ? 'Finish the current session first' : undefined}
				onclick={() => navigate('/focus', { task: task!.id })}
			>
				<Play class="size-3.5" /> Focus on this
			</button>
		{/if}

		<div role="radiogroup" aria-label="Status" class="inline-flex gap-1 rounded-lg bg-muted p-1">
			{#each statuses as s (s.value)}
				<button
					role="radio"
					aria-checked={task.status === s.value}
					onclick={() => setStatus(s.value)}
					class="flex-1 rounded-md px-2 py-1 text-xs font-medium transition-colors {task.status ===
					s.value
						? 'bg-background text-foreground shadow-sm'
						: 'text-muted-foreground hover:text-foreground'}"
				>
					{s.label}
				</button>
			{/each}
		</div>

		<div class="grid grid-cols-2 gap-3">
			<label class="col-span-2 flex flex-col gap-1">
				<span class={label}>Project</span>
				<select
					class={field}
					value={form.projectId ?? ''}
					onchange={(e) => {
						form.projectId = orNull(e.currentTarget.value);
						save();
					}}
				>
					<option value="">No project</option>
					{#each projects as p (p.id)}
						<option value={p.id}>{p.name}</option>
					{/each}
				</select>
			</label>
			<label class="flex flex-col gap-1">
				<span class={label}>Due</span>
				<input
					type="date"
					class={field}
					value={form.dueDate ?? ''}
					onchange={(e) => {
						form.dueDate = orNull(e.currentTarget.value);
						save();
					}}
				/>
			</label>
			<label class="flex flex-col gap-1">
				<span class={label}>Priority</span>
				<select
					class={field}
					value={form.priority ?? ''}
					onchange={(e) => {
						form.priority = orNull<Level>(e.currentTarget.value);
						save();
					}}
				>
					<option value="">None</option>
					<option value="high">High</option>
					<option value="medium">Medium</option>
					<option value="low">Low</option>
				</select>
			</label>
			<div class="col-span-2 flex flex-col gap-1">
				<span class={label}>Time it needs</span>
				<EstimatePicker
					value={form.estimatedMinutes ?? null}
					onchange={(minutes) => {
						form.estimatedMinutes = minutes;
						save();
					}}
				/>
			</div>
			<label class="col-span-2 flex flex-col gap-1">
				<span class={label}>Energy needed</span>
				<select
					class={field}
					value={form.energyLevel ?? ''}
					onchange={(e) => {
						form.energyLevel = orNull<Level>(e.currentTarget.value);
						save();
					}}
				>
					<option value="">Not set</option>
					<option value="low">Low</option>
					<option value="medium">Medium</option>
					<option value="high">High</option>
				</select>
			</label>
			<label class="col-span-2 flex flex-col gap-1">
				<span class={label}>Interest</span>
				<select
					class={field}
					value={form.interestLevel ?? ''}
					onchange={(e) => {
						form.interestLevel = numberOrNull(e.currentTarget.value);
						save();
					}}
				>
					<option value="">Not set</option>
					<option value="1">1 · not interesting</option>
					<option value="2">2</option>
					<option value="3">3</option>
					<option value="4">4</option>
					<option value="5">5 · very interesting</option>
				</select>
			</label>
		</div>

		<div class="flex flex-col gap-1">
			<span class={label}>Not now</span>
			{#if task.deferredUntil && task.deferredUntil > today}
				<p class="text-sm">Hidden until {longDate(task.deferredUntil)}.</p>
				<button class="w-fit text-sm text-primary hover:underline" onclick={() => defer(null)}>
					Bring it back now
				</button>
			{:else}
				<div class="flex flex-wrap gap-2">
					<button
						class="rounded-md border border-input px-2 py-1 text-xs hover:bg-muted"
						onclick={() => defer(addDays(today, 1))}
					>
						Tomorrow
					</button>
					<button
						class="rounded-md border border-input px-2 py-1 text-xs hover:bg-muted"
						onclick={() => defer(addDays(today, 7))}
					>
						Next week
					</button>
					<input
						type="date"
						aria-label="Defer until"
						min={addDays(today, 1)}
						class="rounded-md border border-input bg-background px-2 py-0.5 text-xs"
						onchange={(e) => e.currentTarget.value && defer(e.currentTarget.value)}
					/>
				</div>
			{/if}
			{#if task.dueDate && task.status !== 'done'}
				{@const due = dueLabel(task.dueDate, today)}
				<p class="text-xs {due.past ? 'text-attention' : 'text-muted-foreground'}">{due.text}</p>
			{/if}
		</div>

		{#key task.id}
			<TaskReminders taskId={task.id} />
		{/key}

		<label class="flex flex-col gap-1">
			<span class={label}>Notes on this task</span>
			<textarea
				bind:value={form.description}
				onblur={save}
				rows="5"
				placeholder="Context, links, anything you'd otherwise have to remember"
				class="{field} resize-y"></textarea>
		</label>

		{#if notes.length}
			<div class="flex flex-col gap-1">
				<span class={label}>Linked notes</span>
				{#each notes as n (n.id)}
					<a
						href="{resolve('memory')}?note={n.id}"
						class="flex items-center gap-2 text-sm text-primary hover:underline"
					>
						<FileText class="size-3.5" />
						{n.title || 'Untitled'}
					</a>
				{/each}
			</div>
		{/if}

		{#if error}
			<p class="text-sm text-destructive" role="alert">{error}</p>
		{/if}

		<div class="flex gap-2">
			<button
				class="inline-flex items-center gap-1.5 rounded-md border border-input px-3 py-1.5 text-sm hover:bg-muted"
				onclick={archive}
			>
				<Archive class="size-4" />
				{task.archivedAt ? 'Unarchive' : 'Archive'}
			</button>
			<button
				class="inline-flex items-center gap-1.5 rounded-md border border-input px-3 py-1.5 text-sm hover:bg-muted"
				onclick={remove}
			>
				<Trash2 class="size-4" /> Delete
			</button>
		</div>

		<details class="text-sm">
			<summary class="cursor-pointer text-xs font-medium text-muted-foreground">History</summary>
			<ol class="mt-2 flex flex-col gap-1">
				{#each history as event, i (i)}
					<li class="flex justify-between gap-2 text-xs text-muted-foreground">
						<span>{eventText[event.kind]?.(event.payload) ?? event.kind}</span>
						<time datetime={event.at}>{new Date(event.at).toLocaleString()}</time>
					</li>
				{/each}
			</ol>
		</details>
	{/if}
</aside>
