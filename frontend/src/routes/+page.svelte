<script lang="ts">
	import { untrack } from 'svelte';
	import { resolve } from '$app/paths';
	import { ShieldCheck, Inbox, Sun, Target, ListChecks } from '@lucide/svelte';
	import {
		RecentResumeCards,
		TaskCounts,
		type ResumeCard as Card,
		type TaskCounts as Counts
	} from '#lib/api/index.ts';
	import { blocking } from '#lib/blocking.svelte.ts';
	import { changes } from '#lib/changes.svelte.ts';
	import { localToday, longDate } from '#lib/dates.ts';
	import { focus } from '#lib/focus.svelte.ts';
	import { isMobile } from '#lib/platform.ts';
	import { sessionLabel } from '#lib/focus.ts';
	import BlockingSummary from '#lib/components/shell/BlockingSummary.svelte';
	import ResumeCard from '#lib/components/focus/ResumeCard.svelte';
	import { dayPlan } from '#lib/plan.svelte.ts';
	import DayPlanner from '#lib/components/planning/DayPlanner.svelte';
	import EnergyPicker from '#lib/components/planning/EnergyPicker.svelte';
	import Priorities from '#lib/components/planning/Priorities.svelte';
	import Reflection from '#lib/components/planning/Reflection.svelte';

	let counts = $state<Counts | null>(null);
	let cards = $state<Card[]>([]);
	const today = localToday();

	$effect(() => {
		void changes.version;
		TaskCounts(today)
			.then((c) => (counts = c))
			.catch(() => {}); // not running inside Tauri (tests)
		RecentResumeCards(3)
			.then((c) => (cards = c))
			.catch(() => {});
		untrack(() => dayPlan.load());
	});

	let planning = $state(false);
	const planned = $derived((dayPlan.plan?.items.length ?? 0) > 0);
	// Checked each minute, so the reflection appears at its time.
	let now = $state(new Date());
	$effect(() => {
		const tick = setInterval(() => (now = new Date()), 60_000);
		return () => clearInterval(tick);
	});
	const reflect = $derived(!planning && dayPlan.wantsReflection(now));

	// The task in the open session has its own card at the top. A low-energy
	// day shows one card at most, and hides the secondary panels (FR-03.6).
	const resumable = $derived(
		cards.filter((c) => c.taskId !== focus.session?.taskId).slice(0, dayPlan.low ? 1 : 3)
	);

	const card = 'flex items-start gap-3 rounded-lg border border-border/60 p-4';
	const link =
		'w-fit text-sm font-medium text-primary hover:underline focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none';
</script>

<svelte:head>
	<title>Chitta</title>
	<meta name="description" content="Focus, planning and memory for people with ADHD" />
</svelte:head>

<div class="mx-auto flex w-full max-w-2xl flex-col gap-6 p-4 md:p-8">
	<section class="flex flex-col gap-1">
		<h1 class="text-xl font-semibold">Home</h1>
		<p class="text-sm text-muted-foreground">{longDate(today)}</p>
	</section>

	{#if focus.session}
		<section class="flex items-start gap-3 rounded-lg border border-primary/40 bg-primary/5 p-4">
			<Target class="mt-0.5 size-5 shrink-0 text-primary" strokeWidth={1.5} />
			<div class="flex flex-col gap-1">
				<h2 class="text-sm font-semibold">
					{focus.session.status === 'paused' ? 'Paused' : 'Focusing'} on {sessionLabel(
						focus.session
					)}
				</h2>

				<p class="font-mono text-sm text-muted-foreground tabular-nums">{focus.face}</p>

				<a href={resolve('focus')} class={link}>Back to it</a>
			</div>
		</section>
	{/if}

	{#if planning || (dayPlan.loaded && !planned && !focus.session)}
		{#if planning}
			<DayPlanner ondone={() => (planning = false)} />
		{:else}
			<section class={card}>
				<ListChecks class="mt-0.5 size-5 shrink-0 text-primary" strokeWidth={1.5} />
				<div class="flex flex-col gap-2">
					<h2 class="text-sm font-semibold">Plan my day</h2>
					<p class="text-sm text-muted-foreground">
						Pick a few things that matter today. It takes a minute, and you can skip it.
					</p>
					<button
						class="inline-flex h-8 w-fit items-center rounded-md bg-primary px-4 text-sm font-medium text-primary-foreground hover:bg-primary/90"
						onclick={() => (planning = true)}
					>
						Plan my day
					</button>
				</div>
			</section>
		{/if}
	{:else if planned}
		<section class="flex flex-col gap-3" aria-labelledby="priorities-heading">
			<div class="flex items-center gap-3">
				<h2 id="priorities-heading" class="text-sm font-semibold">Today's priorities</h2>
				<button
					class="ml-auto text-xs text-muted-foreground hover:text-foreground"
					onclick={() => (planning = true)}
				>
					Change plan
				</button>
			</div>
			<Priorities />
			{#if dayPlan.plan?.planningNote}
				<p class="text-sm whitespace-pre-wrap text-muted-foreground">
					{dayPlan.plan.planningNote}
				</p>
			{/if}
			<EnergyPicker />
		</section>
	{/if}

	{#if reflect}
		<Reflection />
	{/if}

	{#if resumable.length}
		<section class="flex flex-col gap-3" aria-labelledby="resume-heading">
			<h2 id="resume-heading" class="text-sm font-semibold">Pick up where you left off</h2>
			{#each resumable as c (c.taskId)}
				<ResumeCard card={c} showTitle onchanged={() => changes.bump()} />
			{/each}
		</section>
	{:else if !focus.session && planned}
		<section class={card}>
			<Target class="mt-0.5 size-5 shrink-0 text-primary" strokeWidth={1.5} />
			<div class="flex flex-col gap-1">
				<h2 class="text-sm font-semibold">Focus</h2>
				<p class="text-sm text-muted-foreground">
					Pick one task and a length. Chitta keeps time and remembers where you stopped.
				</p>
				<a href={resolve('focus')} class={link}>Start a session</a>
			</div>
		</section>
	{/if}

	{#if counts && !dayPlan.low}
		<div class="grid gap-3 sm:grid-cols-2">
			<section class={card}>
				<Sun class="mt-0.5 size-5 shrink-0 text-primary" strokeWidth={1.5} />
				<div class="flex flex-col gap-1">
					<h2 class="text-sm font-semibold">Today</h2>
					<p class="text-sm text-muted-foreground">
						{counts.today === 0
							? 'Nothing due today.'
							: `${counts.today} task${counts.today === 1 ? '' : 's'} for today.`}
					</p>
					<a href="{resolve('tasks')}?view=today" class={link}>Open Today</a>
				</div>
			</section>
			<section class={card}>
				<Inbox class="mt-0.5 size-5 shrink-0 text-primary" strokeWidth={1.5} />
				<div class="flex flex-col gap-1">
					<h2 class="text-sm font-semibold">Inbox</h2>
					<p class="text-sm text-muted-foreground">
						{counts.inbox === 0
							? 'All sorted.'
							: `${counts.inbox} item${counts.inbox === 1 ? '' : 's'} to sort when you're ready.`}
					</p>
					<a href="{resolve('tasks')}?view=inbox" class={link}>Open Inbox</a>
				</div>
			</section>
		</div>
	{/if}

	{#if blocking.loaded && !dayPlan.low && !isMobile}
		<section class={card}>
			<ShieldCheck class="mt-0.5 size-5 shrink-0 text-primary" strokeWidth={1.5} />
			<div class="flex flex-col gap-1">
				<h2 class="text-sm font-semibold">Distraction blocking</h2>
				{#if !blocking.enabled}
					<p class="text-sm text-muted-foreground">Off. You can turn it on if it helps you.</p>
				{:else if blocking.phase === 'ready'}
					<BlockingSummary />
				{:else if blocking.phase === 'needs-permission'}
					<p class="text-sm text-muted-foreground">
						Needs a one-time permission before it can run.
					</p>
				{:else}
					<p class="text-sm text-muted-foreground">Connecting…</p>
				{/if}
				<a href={resolve('settings/blocking')} class={link}>Blocking settings</a>
			</div>
		</section>
	{/if}

	<p class="hidden text-sm text-muted-foreground md:block">
		Press <kbd class="rounded border border-border px-1 text-xs">⌘K</kbd> (or Ctrl K) anywhere to
		capture a thought, and <kbd class="rounded border border-border px-1 text-xs">/</kbd> to search.
	</p>
</div>
