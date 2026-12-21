<script lang="ts">
	// Today's chosen priorities, in order (FR-03.1, FR-03.3). Drag a row, or use
	// the arrow buttons, to reorder. Done ones stay, ticked; nothing is "missed".
	import ArrowUp from '@lucide/svelte/icons/arrow-up';
	import ArrowDown from '@lucide/svelte/icons/arrow-down';
	import Play from '@lucide/svelte/icons/play';
	import X from '@lucide/svelte/icons/x';
	import { SetTaskStatus, type PlanItem } from '#lib/api/index.ts';
	import { focus } from '#lib/focus.svelte.ts';
	import { navigate } from '#lib/navigate.ts';
	import { dayPlan } from '#lib/plan.svelte.ts';
	import { carriedLabel, move, moveTo } from '#lib/planning.ts';
	import { attempt, toasts } from '#lib/toast.svelte.ts';

	const items = $derived(dayPlan.plan?.items ?? []);
	let dragging = $state<string | null>(null);

	async function toggle(item: PlanItem) {
		const id = item.task.id;
		const done = item.task.status === 'done';
		const ok = await attempt(() => SetTaskStatus(id, done ? 'todo' : 'done'));
		if (!ok) return;
		await dayPlan.load();
		if (!done) toasts.show('Done', () => SetTaskStatus(id, 'todo').then(() => dayPlan.load()));
	}

	function reorder(ids: string[]) {
		if (ids.join() !== dayPlan.taskIds.join()) attempt(() => dayPlan.reorder(ids));
	}

	const icon =
		'rounded p-1 text-muted-foreground hover:bg-muted hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:opacity-30';
</script>

<ol class="flex flex-col gap-1" aria-label="Today's priorities">
	{#each items as item, i (item.task.id)}
		{@const done = item.task.status === 'done'}
		<li
			draggable="true"
			ondragstart={(e) => {
				dragging = item.task.id;
				e.dataTransfer?.setData('text/plain', item.task.id);
			}}
			ondragend={() => (dragging = null)}
			ondragover={(e) => e.preventDefault()}
			ondrop={(e) => {
				e.preventDefault();
				if (dragging) reorder(moveTo(dayPlan.taskIds, dragging, item.task.id));
				dragging = null;
			}}
			class="group flex items-start gap-3 rounded-md border border-border/60 px-3 py-2 {dragging ===
			item.task.id
				? 'opacity-50'
				: ''}"
		>
			<input
				type="checkbox"
				checked={done}
				onchange={() => toggle(item)}
				aria-label="{done ? 'Not done' : 'Done'}: {item.task.title}"
				class="mt-1 accent-primary"
			/>
			<div class="flex min-w-0 flex-1 flex-col">
				<button
					class="text-left text-sm font-medium hover:underline {done
						? 'text-muted-foreground line-through'
						: ''}"
					onclick={() => navigate('/tasks', { task: item.task.id })}
				>
					{item.task.title}
				</button>
				{#if item.task.nextAction && !done}
					<span class="text-xs text-muted-foreground">Next: {item.task.nextAction}</span>
				{/if}
				{#if item.carriedFromDate}
					<span class="text-xs text-muted-foreground">
						{carriedLabel(item.carriedFromDate, dayPlan.date)}
					</span>
				{/if}
			</div>
			<div class="flex shrink-0 items-center gap-0.5">
				{#if !done}
					<button
						class={icon}
						aria-label="Focus on {item.task.title}"
						title={focus.session ? 'Finish the current session first' : 'Focus on this'}
						disabled={focus.session !== null}
						onclick={() => navigate('/focus', { task: item.task.id })}
					>
						<Play class="size-3.5" />
					</button>
				{/if}
				<button
					class={icon}
					aria-label="Move {item.task.title} up"
					disabled={i === 0}
					onclick={() => reorder(move(dayPlan.taskIds, item.task.id, -1))}
				>
					<ArrowUp class="size-3.5" />
				</button>
				<button
					class={icon}
					aria-label="Move {item.task.title} down"
					disabled={i === items.length - 1}
					onclick={() => reorder(move(dayPlan.taskIds, item.task.id, 1))}
				>
					<ArrowDown class="size-3.5" />
				</button>
				<button
					class={icon}
					aria-label="Take {item.task.title} off today"
					onclick={() => attempt(() => dayPlan.remove(item.task.id))}
				>
					<X class="size-3.5" />
				</button>
			</div>
		</li>
	{/each}
</ol>
