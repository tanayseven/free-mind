<script lang="ts">
	// The session itself: one task, its next action, the timer, and somewhere to
	// park stray thoughts (PRD §7.2). Nothing else.
	import Pause from '@lucide/svelte/icons/pause';
	import Play from '@lucide/svelte/icons/play';
	import Square from '@lucide/svelte/icons/square';
	import Check from '@lucide/svelte/icons/check';
	import type { ContextFields, Session } from '#lib/api/index.ts';
	import { CatchDistraction, ListDistractions } from '#lib/api/index.ts';
	import { focus, contextPrefill } from '#lib/focus.svelte.ts';
	import { sessionLabel } from '#lib/focus.ts';
	import { formatDuration } from '#lib/format.ts';
	import { isTyping } from '#lib/navigation.ts';
	import { attempt } from '#lib/toast.svelte.ts';
	import ContextForm from './ContextForm.svelte';

	// Follows the store, falling back to the last session it was given for the
	// moment between the session ending and this view closing.
	let { session: given }: { session: Session } = $props();
	const session = $derived(focus.session?.id === given.id ? focus.session : given);
	const paused = $derived(session.status === 'paused');
	const progress = $derived(
		session.plannedMs ? Math.min(1, focus.elapsed / session.plannedMs) : null
	);

	let thought = $state('');
	let parked = $state(0);
	let justParked = $state(false);
	let catcher = $state<HTMLInputElement | null>(null);
	/** Pausing offers to note where the user is; null until it's loaded. */
	let pauseContext = $state<Partial<ContextFields> | null>(null);
	let busy = $state(false);

	// Thoughts parked before navigating away still count.
	$effect(() => {
		ListDistractions(session.id)
			.then((list) => (parked = list.length))
			.catch(() => {});
	});

	async function act(action: () => Promise<unknown>) {
		if (busy) return;
		busy = true;
		await attempt(action);
		busy = false;
	}

	async function pause() {
		await act(() => focus.pause());
		if (focus.session?.status === 'paused') {
			pauseContext = await contextPrefill(session.taskId, session.nextAction);
		}
	}

	async function resume() {
		pauseContext = null;
		await act(() => focus.resume());
	}

	async function park() {
		const text = thought.trim();
		if (!text) return;
		const saved = await attempt(() => CatchDistraction(session.id, text));
		if (!saved) return;
		thought = '';
		parked++;
		justParked = true;
		setTimeout(() => (justParked = false), 1500);
		catcher?.blur(); // back to the work
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.key === 'd' && !e.metaKey && !e.ctrlKey && !e.altKey && !isTyping(e.target)) {
			e.preventDefault();
			catcher?.focus();
		}
	}
</script>

<svelte:window {onkeydown} />

<div class="flex flex-col items-center gap-8 text-center">
	<div class="flex max-w-xl flex-col gap-2">
		<h1 class="text-xl font-semibold">{sessionLabel(session)}</h1>
		{#if session.nextAction}
			<p class="text-base text-muted-foreground">
				<span class="text-xs font-medium tracking-wide uppercase">Next</span>
				{session.nextAction}
			</p>
		{/if}
	</div>

	<div class="flex flex-col items-center gap-3" role="timer" aria-live="off">
		{#if paused}
			<p class="text-sm font-medium text-muted-foreground">Paused</p>
		{:else if focus.overtime}
			<p class="text-sm font-medium text-attention">Time's up. Finish the thought, then wrap up.</p>
		{/if}
		<p
			class="font-mono text-7xl font-light tabular-nums {paused ? 'text-muted-foreground' : ''}"
			aria-label={focus.counting ? 'Time left' : 'Time focused'}
		>
			{focus.face}
		</p>
		{#if progress !== null}
			<div class="h-1 w-64 overflow-hidden rounded-full bg-muted" aria-hidden="true">
				<div
					class="h-full bg-primary transition-[width] duration-1000 ease-linear motion-reduce:transition-none"
					style="width: {progress * 100}%"
				></div>
			</div>
			<p class="text-xs text-muted-foreground">
				{formatDuration(focus.elapsed)} of {formatDuration(session.plannedMs!)}
			</p>
		{:else}
			<p class="text-xs text-muted-foreground">Open-ended</p>
		{/if}
	</div>

	<div class="flex flex-wrap justify-center gap-2">
		{#if paused}
			<button
				class="inline-flex h-10 items-center gap-2 rounded-md bg-primary px-5 text-sm font-medium text-primary-foreground hover:bg-primary/90"
				disabled={busy}
				onclick={resume}
			>
				<Play class="size-4" /> Resume
			</button>
		{:else}
			<button
				class="inline-flex h-10 items-center gap-2 rounded-md border border-border px-5 text-sm font-medium hover:bg-muted"
				disabled={busy}
				onclick={pause}
			>
				<Pause class="size-4" /> Pause
			</button>
		{/if}
		<button
			class="inline-flex h-10 items-center gap-2 rounded-md border border-border px-5 text-sm font-medium hover:bg-muted"
			disabled={busy}
			onclick={() => act(() => focus.end('stopped'))}
		>
			<Square class="size-4" /> Stop
		</button>
		<button
			class="inline-flex h-10 items-center gap-2 rounded-md px-5 text-sm font-medium {focus.overtime
				? 'bg-primary text-primary-foreground hover:bg-primary/90'
				: 'border border-border hover:bg-muted'}"
			disabled={busy}
			onclick={() => act(() => focus.end('completed'))}
		>
			<Check class="size-4" /> Done
		</button>
	</div>

	{#if paused && pauseContext}
		<div class="w-full max-w-xl rounded-lg border border-border p-4 text-left">
			<ContextForm
				sessionId={session.id}
				initial={pauseContext}
				heading="Note where you are before the break?"
				onsaved={() => (pauseContext = null)}
				oncancel={() => (pauseContext = null)}
			/>
		</div>
	{/if}

	<form
		class="flex w-full max-w-xl flex-col gap-1 text-left"
		onsubmit={(e) => {
			e.preventDefault();
			park();
		}}
	>
		<label for="catcher" class="text-xs font-medium text-muted-foreground">
			Stray thought? Park it here and keep going.
		</label>
		<input
			id="catcher"
			bind:this={catcher}
			bind:value={thought}
			autocomplete="off"
			placeholder="Press D, type, then Enter"
			onkeydown={(e) => {
				if (e.key === 'Escape') catcher?.blur();
			}}
			class="h-9 w-full rounded-md border border-input bg-background px-3 text-sm outline-none placeholder:text-muted-foreground focus-visible:ring-1 focus-visible:ring-ring"
		/>
		<p class="h-4 text-xs text-muted-foreground" aria-live="polite">
			{#if justParked}Parked. You'll see it at the end.{:else if parked}{parked} parked so far{/if}
		</p>
	</form>
</div>
