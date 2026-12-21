<script lang="ts">
	// Choose one thing and how long (FR-04.1–04.3).
	import { untrack } from 'svelte';
	import Play from '@lucide/svelte/icons/play';
	import {
		GetResumeCard,
		GetTask,
		ListTasks,
		type ResumeCard as Card,
		type Task
	} from '#lib/api/index.ts';
	import { blocking } from '#lib/blocking.svelte.ts';
	import { changes } from '#lib/changes.svelte.ts';
	import { localToday } from '#lib/dates.ts';
	import { focus } from '#lib/focus.svelte.ts';
	import { dayPlan } from '#lib/plan.svelte.ts';
	import { PRESETS } from '#lib/focus.ts';
	import { estimateLabel } from '#lib/estimates.ts';
	import { attempt } from '#lib/toast.svelte.ts';
	import ResumeCard from './ResumeCard.svelte';

	let { taskId = null }: { taskId?: string | null } = $props();

	const SOMETHING_ELSE = '';
	let tasks = $state<Task[]>([]);
	// Every other open task (Upcoming and Backlog), behind "Choose another task".
	let others = $state<Task[]>([]);
	let showOthers = $state(false);
	let filter = $state('');
	const matching = $derived.by(() => {
		const q = filter.trim().toLowerCase();
		return q ? others.filter((t) => t.title.toLowerCase().includes(q)) : others;
	});
	let selected = $state<string>(SOMETHING_ELSE);
	let objective = $state('');
	let minutes = $state<number | null>(25);
	let chosen = $state(false);
	let custom = $state(false);
	let customMinutes = $state(30);
	// Until a length is picked: the chosen task's estimate if it has one, else
	// 25 minutes, or the shortest session on a low-energy day (FR-03.6).
	$effect(() => {
		if (chosen) return;
		const id = selected;
		const estimate = [...tasks, ...others].find((t) => t.id === id)?.estimatedMinutes;
		if (estimate && estimate > 0) {
			const preset = PRESETS.some((p) => p.minutes === estimate);
			custom = !preset;
			if (preset) minutes = estimate;
			else customMinutes = Math.min(estimate, 600);
		} else {
			custom = false;
			minutes = dayPlan.low ? 10 : 25;
		}
	});
	let blockSites = $state(false);
	let card = $state<Card | null>(null);
	let starting = $state(false);

	const canBlock = $derived(
		blocking.enabled &&
			blocking.phase === 'ready' &&
			blocking.enabledCount > 0 &&
			!blocking.isBlocking
	);
	const plannedMinutes = $derived(custom ? customMinutes : minutes);
	const ready = $derived(selected !== SOMETHING_ELSE || objective.trim() !== '');

	// Today's tasks first, plus the one asked for if it isn't among them; the
	// rest of the open tasks can be chosen too.
	$effect(() => {
		void changes.version;
		const wanted = taskId;
		(async () => {
			const day = localToday();
			const [today, upcoming, backlog] = await Promise.all(
				(['today', 'upcoming', 'backlog'] as const).map(
					async (view) => (await attempt(() => ListTasks(view, day))) ?? []
				)
			);
			const rest = [...upcoming, ...backlog].filter((t) => t.id !== wanted);
			if (wanted && !today.some((t) => t.id === wanted)) {
				const task = await attempt(() => GetTask(wanted));
				if (task) today.unshift(task);
			}
			others = rest;
			// Nothing today: show everything rather than an empty list.
			if (!today.length) showOthers = true;
			// The day's priorities first, in their order.
			const order = untrack(() => dayPlan.taskIds);
			const rank = (t: Task) => (order.includes(t.id) ? order.indexOf(t.id) : order.length);
			tasks = today.sort((a, b) => rank(a) - rank(b));
			if (wanted) selected = wanted;
			else if (untrack(() => selected) === SOMETHING_ELSE && today.length) selected = today[0].id;
		})();
	});

	$effect(() => {
		const id = selected;
		card = null;
		if (id) attempt(() => GetResumeCard(id)).then((c) => (card = c ?? null));
	});

	async function start() {
		if (!ready || starting) return;
		starting = true;
		await attempt(() =>
			focus.start({
				taskId: selected || null,
				objective: selected ? null : objective,
				plannedMinutes,
				blockSites: canBlock && blockSites
			})
		);
		starting = false;
	}

	const choice =
		'rounded-md border px-3 py-1.5 text-sm transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none';
	const on = 'border-primary bg-primary text-primary-foreground';
	const off = 'border-border bg-background hover:bg-muted';
</script>

<form
	class="flex flex-col gap-6"
	onsubmit={(e) => {
		e.preventDefault();
		start();
	}}
>
	<fieldset class="flex flex-col gap-2">
		<legend class="mb-2 text-sm font-semibold">What will you work on?</legend>
		{#snippet option(task: Task)}
			<label
				class="flex cursor-pointer items-start gap-3 rounded-md border px-3 py-2 {selected ===
				task.id
					? 'border-primary bg-primary/5'
					: 'border-border hover:bg-muted/50'}"
			>
				<input type="radio" bind:group={selected} value={task.id} class="mt-1 accent-primary" />
				<span class="flex min-w-0 flex-col">
					<span class="text-sm font-medium">{task.title}</span>
					{#if task.nextAction}
						<span class="text-xs text-muted-foreground">Next: {task.nextAction}</span>
					{/if}
					{#if estimateLabel(task.estimatedMinutes)}
						<span class="text-xs text-muted-foreground">
							{estimateLabel(task.estimatedMinutes)} estimated
						</span>
					{/if}
				</span>
			</label>
		{/snippet}
		{#each tasks as task (task.id)}
			{@render option(task)}
		{/each}
		{#if others.length}
			{#if showOthers}
				{#if tasks.length}
					<p class="mt-2 text-xs font-medium text-muted-foreground">Other tasks</p>
				{/if}
				{#if others.length > 6}
					<input
						bind:value={filter}
						type="search"
						placeholder="Find a task"
						aria-label="Find a task"
						class="h-9 rounded-md border border-input bg-background px-3 text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring"
					/>
				{/if}
				<div class="flex max-h-72 flex-col gap-2 overflow-y-auto">
					{#each matching as task (task.id)}
						{@render option(task)}
					{:else}
						<p class="px-1 text-sm text-muted-foreground">No task matches “{filter.trim()}”.</p>
					{/each}
				</div>
			{:else}
				<button
					type="button"
					class="w-fit text-sm font-medium text-primary underline-offset-4 hover:underline"
					onclick={() => (showOthers = true)}
				>
					Choose another task ({others.length})
				</button>
			{/if}
		{/if}
		<label
			class="flex cursor-pointer items-center gap-3 rounded-md border px-3 py-2 {selected ===
			SOMETHING_ELSE
				? 'border-primary bg-primary/5'
				: 'border-border hover:bg-muted/50'}"
		>
			<input type="radio" bind:group={selected} value={SOMETHING_ELSE} class="accent-primary" />
			<input
				bind:value={objective}
				onfocus={() => (selected = SOMETHING_ELSE)}
				placeholder={tasks.length ? 'Something else…' : 'What will you focus on?'}
				aria-label="Something else to focus on"
				class="min-w-0 flex-1 bg-transparent text-sm outline-none placeholder:text-muted-foreground"
			/>
		</label>
	</fieldset>

	{#if card}
		<ResumeCard {card} showFocus={false} onchanged={() => changes.bump()} />
	{/if}

	<fieldset class="flex flex-col gap-2">
		<legend class="mb-2 text-sm font-semibold">For how long?</legend>
		<div class="flex flex-wrap gap-2" role="radiogroup" aria-label="Session length">
			{#each PRESETS as preset (preset.label)}
				<button
					type="button"
					role="radio"
					aria-checked={!custom && minutes === preset.minutes}
					title={preset.hint}
					class="{choice} {!custom && minutes === preset.minutes ? on : off}"
					onclick={() => {
						custom = false;
						chosen = true;
						minutes = preset.minutes;
					}}
				>
					{preset.label}
				</button>
			{/each}
			<button
				type="button"
				role="radio"
				aria-checked={custom}
				class="{choice} {custom ? on : off}"
				onclick={() => {
					custom = true;
					chosen = true;
				}}
			>
				Custom
			</button>
		</div>
		{#if custom}
			<label class="flex items-center gap-2 text-sm">
				<input
					type="number"
					min="1"
					max="600"
					bind:value={customMinutes}
					oninput={() => (chosen = true)}
					class="h-8 w-20 rounded-md border border-input bg-background px-2 text-sm"
				/>
				minutes
			</label>
		{/if}
	</fieldset>

	{#if canBlock}
		<label class="flex items-center gap-2 text-sm">
			<input type="checkbox" bind:checked={blockSites} class="accent-primary" />
			Block distracting websites until the session ends
		</label>
	{/if}

	<button
		type="submit"
		disabled={!ready || starting}
		class="inline-flex h-10 w-fit items-center gap-2 rounded-md bg-primary px-6 text-sm font-medium text-primary-foreground hover:bg-primary/90 disabled:opacity-60"
	>
		<Play class="size-4" /> Start focusing
	</button>
</form>
