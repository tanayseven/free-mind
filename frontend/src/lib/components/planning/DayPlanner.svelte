<script lang="ts">
	// Plan my day (FR-03.1–03.6): pick a few priorities from what's still open
	// and what Chitta suggests, with an optional energy level and a short note.
	// No timetable, and no pressure to fill the day.
	import Plus from '@lucide/svelte/icons/plus';
	import {
		CarryOver,
		MAX_PRIORITIES,
		SuggestTasks,
		type CarryOver as Carried,
		type Suggestion
	} from '#lib/api/index.ts';
	import { changes } from '#lib/changes.svelte.ts';
	import { dayPlan } from '#lib/plan.svelte.ts';
	import { carriedLabel, reasonText } from '#lib/planning.ts';
	import { attempt } from '#lib/toast.svelte.ts';
	import EnergyPicker from './EnergyPicker.svelte';
	import Priorities from './Priorities.svelte';

	let { ondone }: { ondone: () => void } = $props();

	/** Suggestions shown at once; "Not today" swaps one for the next. */
	const SHOWN = 4;
	let suggestions = $state<Suggestion[]>([]);
	let carried = $state<Carried | null>(null);
	let skipped = $state<string[]>([]);
	let note = $state(dayPlan.plan?.planningNote ?? '');

	const count = $derived(dayPlan.plan?.items.length ?? 0);
	const full = $derived(count >= MAX_PRIORITIES);
	const shown = $derived(suggestions.filter((s) => !skipped.includes(s.task.id)).slice(0, SHOWN));

	// Reload when the energy or the plan changes.
	$effect(() => {
		void changes.version;
		const date = dayPlan.date;
		const energy = dayPlan.energy;
		SuggestTasks(date, energy, 20)
			.then((s) => (suggestions = s))
			.catch(() => {});
		CarryOver(date)
			.then((c) => (carried = c))
			.catch(() => {});
	});

	function saveNote() {
		if (note.trim() !== (dayPlan.plan?.planningNote ?? '')) attempt(() => dayPlan.setNote(note));
	}

	const addButton =
		'inline-flex h-7 shrink-0 items-center gap-1 rounded-md border border-border px-2 text-xs font-medium hover:bg-muted disabled:opacity-50';
</script>

<section class="flex flex-col gap-5 rounded-lg border border-border p-4" aria-label="Plan my day">
	<div class="flex flex-col gap-1">
		<h2 class="text-base font-semibold">Plan my day</h2>
		<p class="text-sm text-muted-foreground">
			Pick {dayPlan.low ? 'one or two small things' : 'up to three things that matter today'}.
			Anything else can wait.
		</p>
	</div>

	<EnergyPicker />

	{#if count}
		<div class="flex flex-col gap-2">
			<h3 class="text-sm font-semibold">Today ({count} of {MAX_PRIORITIES})</h3>
			<Priorities />
			{#if count >= 3 && !full}
				<p class="text-xs text-muted-foreground">That's plenty for one day.</p>
			{/if}
		</div>
	{/if}

	{#if carried}
		<div class="flex flex-col gap-2">
			<h3 class="text-sm font-semibold">Still open</h3>
			<ul class="flex flex-col gap-1">
				{#each carried.tasks as task (task.id)}
					<li class="flex items-center gap-3 rounded-md bg-muted/40 px-3 py-2">
						<div class="flex min-w-0 flex-1 flex-col">
							<span class="text-sm">{task.title}</span>
							<span class="text-xs text-muted-foreground">
								{carriedLabel(carried.fromDate, dayPlan.date)}
							</span>
						</div>
						<button
							class={addButton}
							disabled={full}
							aria-label="Add {task.title} to today"
							onclick={() => attempt(() => dayPlan.add(task.id, carried!.fromDate))}
						>
							<Plus class="size-3" /> Today
						</button>
					</li>
				{/each}
			</ul>
		</div>
	{/if}

	<div class="flex flex-col gap-2">
		<h3 class="text-sm font-semibold">Suggestions</h3>
		{#if shown.length}
			<ul class="flex flex-col gap-1">
				{#each shown as s (s.task.id)}
					<li class="flex items-center gap-3 rounded-md px-3 py-2 hover:bg-muted/40">
						<div class="flex min-w-0 flex-1 flex-col">
							<span class="text-sm">{s.task.title}</span>
							{#if s.task.nextAction}
								<span class="text-xs text-muted-foreground">Next: {s.task.nextAction}</span>
							{/if}
							{#if s.reasons.length}
								<span class="text-xs text-muted-foreground">
									{s.reasons.map((r) => reasonText(r, s.task, dayPlan.date)).join(' · ')}
								</span>
							{/if}
						</div>
						<button
							class="shrink-0 text-xs text-muted-foreground hover:text-foreground"
							aria-label="Not today: {s.task.title}"
							onclick={() => (skipped = [...skipped, s.task.id])}
						>
							Not today
						</button>
						<button
							class={addButton}
							disabled={full}
							aria-label="Add {s.task.title} to today"
							onclick={() => attempt(() => dayPlan.add(s.task.id))}
						>
							<Plus class="size-3" /> Today
						</button>
					</li>
				{/each}
			</ul>
		{:else}
			<p class="text-sm text-muted-foreground">
				{dayPlan.low
					? 'Nothing small enough right now. A task with a written next action or a short estimate will show up here.'
					: 'Nothing else to suggest. Your inbox may have things to sort.'}
			</p>
		{/if}
	</div>

	<label class="flex flex-col gap-1 text-sm">
		<span class="font-semibold">Note for today</span>
		<textarea
			bind:value={note}
			onblur={saveNote}
			rows="2"
			placeholder="Optional. Anything to keep in mind today?"
			class="w-full resize-y rounded-md border border-input bg-background p-2 text-sm outline-none placeholder:text-muted-foreground focus-visible:ring-1 focus-visible:ring-ring"
		></textarea>
	</label>

	<button
		class="inline-flex h-9 w-fit items-center rounded-md bg-primary px-5 text-sm font-medium text-primary-foreground hover:bg-primary/90"
		onclick={() => {
			saveNote();
			ondone();
		}}
	>
		Done planning
	</button>
</section>
