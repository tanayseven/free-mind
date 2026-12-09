<script lang="ts">
	import { resolve } from '$app/paths';
	import { ShieldCheck, Inbox, Sun, Target } from '@lucide/svelte';
	import {
		RecentResumeCards,
		TaskCounts,
		type ResumeCard as Card,
		type TaskCounts as Counts
	} from '$lib/api';
	import { blocking } from '$lib/blocking.svelte';
	import { changes } from '$lib/changes.svelte';
	import { localToday, longDate } from '$lib/dates';
	import { focus } from '$lib/focus.svelte';
	import { sessionLabel } from '$lib/focus';
	import BlockingSummary from '$lib/components/shell/BlockingSummary.svelte';
	import ResumeCard from '$lib/components/focus/ResumeCard.svelte';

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
	});

	// The task in the open session has its own card at the top.
	const resumable = $derived(cards.filter((c) => c.taskId !== focus.session?.taskId));

	const card = 'flex items-start gap-3 rounded-lg border border-border/60 p-4';
	const link =
		'w-fit text-sm font-medium text-primary hover:underline focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none';
</script>

<svelte:head>
	<title>Chitta</title>
	<meta name="description" content="Focus, planning and memory for people with ADHD" />
</svelte:head>

<div class="mx-auto flex w-full max-w-2xl flex-col gap-6 p-8">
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
				<a href={resolve('/focus')} class={link}>Back to it</a>
			</div>
		</section>
	{/if}

	{#if resumable.length}
		<section class="flex flex-col gap-3" aria-labelledby="resume-heading">
			<h2 id="resume-heading" class="text-sm font-semibold">Pick up where you left off</h2>
			{#each resumable as c (c.taskId)}
				<ResumeCard card={c} showTitle onchanged={() => changes.bump()} />
			{/each}
		</section>
	{:else if !focus.session}
		<section class={card}>
			<Target class="mt-0.5 size-5 shrink-0 text-primary" strokeWidth={1.5} />
			<div class="flex flex-col gap-1">
				<h2 class="text-sm font-semibold">Focus</h2>
				<p class="text-sm text-muted-foreground">
					Pick one task and a length. Chitta keeps time and remembers where you stopped.
				</p>
				<a href={resolve('/focus')} class={link}>Start a session</a>
			</div>
		</section>
	{/if}

	{#if counts}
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
					<a href="{resolve('/tasks')}?view=today" class={link}>Open Today</a>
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
					<a href="{resolve('/tasks')}?view=inbox" class={link}>Open Inbox</a>
				</div>
			</section>
		</div>
	{/if}

	{#if blocking.loaded}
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
				<a href={resolve('/settings/blocking')} class={link}>Blocking settings</a>
			</div>
		</section>
	{/if}

	<p class="text-sm text-muted-foreground">
		Press <kbd class="rounded border border-border px-1 text-xs">⌘K</kbd> (or Ctrl K) anywhere to
		capture a thought, and <kbd class="rounded border border-border px-1 text-xs">/</kbd> to search.
	</p>
</div>
