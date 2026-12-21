<script lang="ts">
	// Reminders for a task (FR-08.2). Each fires once; if Chitta is closed at
	// that time, it fires when Chitta next starts.
	import Bell from '@lucide/svelte/icons/bell';
	import X from '@lucide/svelte/icons/x';
	import { CreateReminder, DeleteReminder, TaskReminders, type Reminder } from '#lib/api/index.ts';
	import { toLocalDate } from '#lib/dates.ts';
	import { attempt } from '#lib/toast.svelte.ts';

	let { taskId }: { taskId: string } = $props();

	let reminders = $state<Reminder[]>([]);
	let adding = $state(false);
	let when = $state('');

	$effect(() => {
		const id = taskId;
		TaskReminders(id)
			.then((r) => (reminders = r))
			.catch(() => {});
	});

	/** An hour from now, on the hour: a sensible first guess. */
	function defaultTime(): string {
		const n = new Date();
		const d = new Date(n.getFullYear(), n.getMonth(), n.getDate(), n.getHours() + 1);
		return `${toLocalDate(d)}T${String(d.getHours()).padStart(2, '0')}:00`;
	}

	async function add() {
		if (!when) return;
		// datetime-local is local time; send it with the offset.
		const at = new Date(when);
		if (Number.isNaN(at.getTime())) return;
		const created = await attempt(() => CreateReminder(taskId, at.toISOString()));
		if (!created) return;
		reminders = [...reminders, created].sort((a, b) => a.fireAt.localeCompare(b.fireAt));
		adding = false;
	}

	async function remove(r: Reminder) {
		const ok = await attempt(() => DeleteReminder(r.id));
		if (ok !== undefined) reminders = reminders.filter((x) => x.id !== r.id);
	}

	const format = (iso: string) =>
		new Date(iso).toLocaleString(undefined, {
			weekday: 'short',
			day: 'numeric',
			month: 'short',
			hour: 'numeric',
			minute: '2-digit'
		});
</script>

<div class="flex flex-col gap-1">
	<span class="text-xs font-medium text-muted-foreground">Reminders</span>
	{#each reminders as r (r.id)}
		<div class="flex items-center gap-2 text-sm">
			<Bell class="size-3.5 text-muted-foreground" />
			<span class={r.deliveredAt ? 'text-muted-foreground' : ''}>{format(r.fireAt)}</span>
			{#if r.deliveredAt}<span class="text-xs text-muted-foreground">(sent)</span>{/if}
			<button
				class="ml-auto text-muted-foreground hover:text-foreground"
				aria-label="Remove the reminder for {format(r.fireAt)}"
				onclick={() => remove(r)}
			>
				<X class="size-3.5" />
			</button>
		</div>
	{/each}
	{#if adding}
		<form
			class="flex items-center gap-2"
			onsubmit={(e) => {
				e.preventDefault();
				add();
			}}
		>
			<input
				type="datetime-local"
				bind:value={when}
				aria-label="Remind me at"
				class="h-8 min-w-0 flex-1 rounded-md border border-input bg-background px-2 text-sm"
			/>
			<button
				type="submit"
				class="h-8 rounded-md bg-primary px-3 text-xs font-medium text-primary-foreground hover:bg-primary/90"
			>
				Add
			</button>
			<button
				type="button"
				class="h-8 px-2 text-xs text-muted-foreground hover:text-foreground"
				onclick={() => (adding = false)}
			>
				Cancel
			</button>
		</form>
	{:else}
		<button
			class="w-fit text-xs text-primary hover:underline"
			onclick={() => {
				when = defaultTime();
				adding = true;
			}}
		>
			Remind me…
		</button>
	{/if}
</div>
