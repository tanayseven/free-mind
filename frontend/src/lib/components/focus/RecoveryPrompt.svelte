<script lang="ts">
	// Shown at startup when a session was still open when Chitta closed:
	// pick it up, or end it and note where you left off.
	import { Dialog } from 'bits-ui';
	import { GetResumeCard, type ResumeCard as Card } from '#lib/api/index.ts';
	import { focus } from '#lib/focus.svelte.ts';
	import { sessionLabel } from '#lib/focus.ts';
	import { formatDuration } from '#lib/format.ts';
	import { navigate } from '#lib/navigate.ts';
	import { attempt } from '#lib/toast.svelte.ts';
	import ResumeCard from './ResumeCard.svelte';

	let card = $state<Card | null>(null);

	$effect(() => {
		const taskId = focus.recovering ? focus.session?.taskId : null;
		card = null;
		if (taskId)
			GetResumeCard(taskId)
				.then((c) => (card = c))
				.catch(() => {});
	});

	async function pickUp() {
		await attempt(() => focus.resume());
		navigate('/focus');
	}

	async function end() {
		await attempt(() => focus.end('interrupted'));
		navigate('/focus');
	}
</script>

<Dialog.Root
	open={focus.recovering && focus.session !== null}
	onOpenChange={(open) => {
		if (!open) focus.recovering = false;
	}}
>
	<Dialog.Portal>
		<Dialog.Overlay class="fixed inset-0 z-40 bg-black/30" />
		<Dialog.Content
			class="fixed top-[15%] left-1/2 z-50 flex w-[min(34rem,90vw)] -translate-x-1/2 flex-col gap-4 rounded-xl border border-border bg-popover p-5 text-popover-foreground shadow-lg"
		>
			{#if focus.session}
				<div class="flex flex-col gap-1">
					<Dialog.Title class="text-lg font-semibold">Pick up where you left off?</Dialog.Title>
					<Dialog.Description class="text-sm text-muted-foreground">
						“{sessionLabel(focus.session)}” was still {focus.session.status === 'paused'
							? 'paused'
							: 'running'} when Chitta closed. {formatDuration(focus.elapsed)} counted so far.
					</Dialog.Description>
				</div>
				{#if card}
					<ResumeCard {card} showFocus={false} />
				{/if}
				<div class="flex flex-wrap justify-end gap-2">
					<button
						class="inline-flex h-9 items-center rounded-md px-4 text-sm text-muted-foreground hover:bg-muted hover:text-foreground"
						onclick={end}
					>
						End it and note where I was
					</button>
					<button
						class="inline-flex h-9 items-center rounded-md bg-primary px-4 text-sm font-medium text-primary-foreground hover:bg-primary/90"
						onclick={pickUp}
					>
						Pick it up
					</button>
				</div>
			{/if}
		</Dialog.Content>
	</Dialog.Portal>
</Dialog.Root>
