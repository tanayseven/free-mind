<script lang="ts">
	// Where the user left off on a task (FR-06.4–06.6): last progress, next
	// action, open questions and blockers. Editing saves a new revision.
	import Play from '@lucide/svelte/icons/play';
	import Pencil from '@lucide/svelte/icons/pencil';
	import type { ResumeCard } from '#lib/api/index.ts';
	import { focus } from '#lib/focus.svelte.ts';
	import { formatDuration, timeAgo } from '#lib/format.ts';
	import { navigate } from '#lib/navigate.ts';
	import { toasts } from '#lib/toast.svelte.ts';
	import ContextForm from './ContextForm.svelte';

	let {
		card,
		showTitle = false,
		showFocus = true,
		onchanged
	}: {
		card: ResumeCard;
		/** Show the task's title, linking to it (Home). */
		showTitle?: boolean;
		/** Offer to start a session on the task. */
		showFocus?: boolean;
		onchanged?: () => void;
	} = $props();

	let editing = $state(false);
	const context = $derived(card.context);
	const details = $derived(
		[
			{ label: 'Progress', text: context?.progress },
			{ label: 'Open questions', text: context?.openQuestions },
			{ label: 'Blockers', text: context?.blockers },
			{ label: 'Decisions', text: context?.decisions }
		].filter((d) => d.text)
	);
	const busy = $derived(focus.session !== null);
</script>

<section
	class="flex flex-col gap-3 rounded-lg border border-border bg-card p-4 text-card-foreground"
	aria-label="Resume card: {card.taskTitle}"
>
	<header class="flex flex-wrap items-baseline gap-x-3 gap-y-1">
		{#if showTitle}
			<button
				class="text-left text-sm font-semibold hover:underline"
				onclick={() => navigate('/tasks', { task: card.taskId })}
			>
				{card.taskTitle}
			</button>
		{:else}
			<h3 class="text-sm font-semibold">Where you left off</h3>
		{/if}
		<p class="text-xs text-muted-foreground">
			{#if card.lastFocusedAt}
				Last focused {timeAgo(card.lastFocusedAt)}
			{:else if card.sessions > 0}
				In a session now
			{:else if context}
				Noted {timeAgo(context.createdAt)}
			{/if}
			{#if card.focusedMs >= 60_000}· {formatDuration(card.focusedMs)} so far{/if}
		</p>
	</header>

	{#if editing}
		<ContextForm
			taskId={card.taskId}
			initial={{ ...context, nextAction: card.nextAction }}
			heading="Update where you left off"
			cancelLabel="Cancel"
			onsaved={(saved) => {
				editing = false;
				if (saved) toasts.show('Saved. The earlier version is kept in the history.');
				onchanged?.();
			}}
			oncancel={() => (editing = false)}
		/>
	{:else}
		<div>
			<p class="text-xs font-medium text-muted-foreground">Next action</p>
			<p class="text-base font-medium">
				{card.nextAction ?? 'Not set yet. What is the very next small step?'}
			</p>
		</div>
		{#if details.length}
			<dl class="flex flex-col gap-2 text-sm">
				{#each details as d (d.label)}
					<div>
						<dt class="text-xs font-medium text-muted-foreground">{d.label}</dt>
						<dd class="whitespace-pre-wrap">{d.text}</dd>
					</div>
				{/each}
			</dl>
		{/if}
		<div class="flex flex-wrap gap-2">
			{#if showFocus}
				<button
					class="inline-flex h-8 items-center gap-1.5 rounded-md bg-primary px-3 text-sm font-medium text-primary-foreground hover:bg-primary/90 disabled:opacity-60"
					disabled={busy}
					title={busy ? 'Finish the current session first' : undefined}
					onclick={() => navigate('/focus', { task: card.taskId })}
				>
					<Play class="size-3.5" /> Pick up
				</button>
			{/if}
			<button
				class="inline-flex h-8 items-center gap-1.5 rounded-md px-3 text-sm text-muted-foreground hover:bg-muted hover:text-foreground"
				onclick={() => (editing = true)}
			>
				<Pencil class="size-3.5" /> Edit
			</button>
		</div>
	{/if}
</section>
