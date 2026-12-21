<script lang="ts">
	import { onDestroy } from 'svelte';
	import { ChevronLeft, ChevronRight } from '@lucide/svelte';
	import {
		GetJournal,
		GetPlan,
		SaveJournal,
		ListJournal,
		type Note,
		type Plan
	} from '#lib/api/index.ts';
	import { createAutosave } from '#lib/autosave.svelte.ts';
	import { changes } from '#lib/changes.svelte.ts';
	import { addDays, localToday, longDate } from '#lib/dates.ts';

	let { date, ondate }: { date: string; ondate: (date: string) => void } = $props();

	let body = $state('');
	let loadedDate = $state<string | null>(null);
	let recent = $state<Note[]>([]);
	/** That day's plan, shown under the entry. */
	let plan = $state<Plan | null>(null);
	const today = localToday();

	const autosave = createAutosave(async () => {
		if (!loadedDate) return;
		await SaveJournal(loadedDate, body);
		changes.bump();
		recent = await ListJournal(14);
	});

	$effect(() => {
		const d = date;
		autosave.flush().then(async () => {
			const entry = await GetJournal(d).catch(() => null);
			body = entry?.body ?? '';
			loadedDate = d;
			plan = await GetPlan(d).catch(() => null);
			recent = await ListJournal(14).catch(() => []);
		});
	});

	onDestroy(() => autosave.flush());

	const firstLine = (text: string) => text.trim().split('\n')[0];
</script>

<div class="flex min-h-0 flex-1">
	<div class="flex min-w-0 flex-1 flex-col gap-3 p-4 md:p-6">
		<div class="flex items-center gap-2">
			<button
				aria-label="Previous day"
				class="rounded-md p-1 text-muted-foreground hover:bg-muted hover:text-foreground"
				onclick={() => ondate(addDays(date, -1))}
			>
				<ChevronLeft class="size-4" />
			</button>
			<h2 class="text-xl font-semibold">{date === today ? 'Today' : longDate(date)}</h2>
			<button
				aria-label="Next day"
				disabled={date >= today}
				class="rounded-md p-1 text-muted-foreground hover:bg-muted hover:text-foreground disabled:opacity-30"
				onclick={() => ondate(addDays(date, 1))}
			>
				<ChevronRight class="size-4" />
			</button>
			{#if date !== today}
				<button class="text-sm text-primary hover:underline" onclick={() => ondate(today)}>
					Back to today
				</button>
			{/if}
			<span class="ml-auto text-xs text-muted-foreground" role="status">
				{autosave.state === 'saved' ? 'Saved' : autosave.state === 'saving' ? 'Saving…' : ''}
			</span>
		</div>
		<textarea
			bind:value={body}
			oninput={autosave.touch}
			onblur={autosave.flush}
			aria-label="Journal entry for {longDate(date)}"
			placeholder="What happened, what you noticed, what's on your mind. A line is enough."
			class="min-h-60 flex-1 resize-none bg-transparent text-sm leading-relaxed outline-none placeholder:text-muted-foreground"
		></textarea>
		{#if plan && (plan.items.length || plan.planningNote || plan.reflection)}
			<section
				aria-label="Plan for {longDate(date)}"
				class="flex flex-col gap-2 border-t border-border/50 pt-3 text-sm"
			>
				{#if plan.items.length}
					<h3 class="text-xs font-medium text-muted-foreground">Priorities</h3>
					<ul class="flex flex-col gap-0.5">
						{#each plan.items as item (item.task.id)}
							<li class={item.task.status === 'done' ? 'text-muted-foreground line-through' : ''}>
								{item.task.title}
							</li>
						{/each}
					</ul>
				{/if}
				{#if plan.planningNote}
					<h3 class="text-xs font-medium text-muted-foreground">Note for the day</h3>
					<p class="whitespace-pre-wrap">{plan.planningNote}</p>
				{/if}
				{#if plan.reflection}
					<h3 class="text-xs font-medium text-muted-foreground">Reflection</h3>
					<p class="whitespace-pre-wrap">{plan.reflection}</p>
				{/if}
			</section>
		{/if}
	</div>
	<aside
		aria-label="Recent entries"
		class="hidden w-60 shrink-0 flex-col gap-1 overflow-y-auto border-l border-border/50 p-3 md:flex"
	>
		<span class="px-2 pb-1 text-xs font-medium text-muted-foreground">Recent entries</span>
		{#each recent as entry (entry.id)}
			<button
				onclick={() => ondate(entry.journalDate!)}
				class="flex flex-col rounded-md px-2 py-1.5 text-left hover:bg-muted/50 {entry.journalDate ===
				date
					? 'bg-muted'
					: ''}"
			>
				<span class="text-sm font-medium">{longDate(entry.journalDate!)}</span>
				<span class="truncate text-xs text-muted-foreground">{firstLine(entry.body)}</span>
			</button>
		{:else}
			<p class="px-2 text-xs text-muted-foreground">Your entries will show here.</p>
		{/each}
	</aside>
</div>
