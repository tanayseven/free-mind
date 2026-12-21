<script lang="ts">
	// After a session: note where you left off (FR-06.1), then sort the thoughts
	// parked during it (FR-05.3). Stopping early is fine; no judgement here.
	import { SetTaskStatus, type ContextFields, type Session } from '#lib/api/index.ts';
	import { changes } from '#lib/changes.svelte.ts';
	import { contextPrefill, focus } from '#lib/focus.svelte.ts';
	import { sessionLabel } from '#lib/focus.ts';
	import { formatDuration } from '#lib/format.ts';
	import { attempt, toasts } from '#lib/toast.svelte.ts';
	import ContextForm from './ContextForm.svelte';
	import DistractionReview from './DistractionReview.svelte';

	let { session }: { session: Session } = $props();

	let initial = $state<Partial<ContextFields> | null>(null);
	let finished = $state(false);

	$effect(() => {
		contextPrefill(session.taskId, session.nextAction).then((p) => (initial = p));
	});

	const summary = $derived(
		session.elapsedMs < 60_000
			? `A short one on ${sessionLabel(session)}.`
			: `You focused for ${formatDuration(session.elapsedMs)} on ${sessionLabel(session)}.`
	);

	async function done() {
		const taskId = session.taskId;
		if (finished && taskId) {
			const ok = await attempt(() => SetTaskStatus(taskId, 'done'));
			if (ok) {
				toasts.show('Task done', async () => {
					await SetTaskStatus(taskId, 'doing');
					changes.bump();
				});
			}
		} else {
			toasts.show('Saved. Pick it up from Home or the task whenever you like.');
		}
		changes.bump();
		focus.finishWrapUp();
	}
</script>

<div class="flex flex-col gap-6">
	<div class="flex flex-col gap-1">
		<h1 class="text-xl font-semibold">
			{session.endReason === 'interrupted' ? 'Session closed' : 'Nice work'}
		</h1>
		<p class="text-sm text-muted-foreground">{summary}</p>
	</div>

	<DistractionReview sessionId={session.id} />

	<div class="rounded-lg border border-border p-4">
		{#if initial}
			<ContextForm
				sessionId={session.id}
				{initial}
				heading="Where did you leave off?"
				submitLabel="Save and finish"
				cancelLabel="Skip"
				onsaved={done}
				oncancel={done}
			/>
		{/if}
		{#if session.taskId}
			<label class="mt-3 flex items-center gap-2 border-t border-border pt-3 text-sm">
				<input type="checkbox" bind:checked={finished} class="accent-primary" />
				The whole task is finished
			</label>
		{/if}
	</div>
</div>
