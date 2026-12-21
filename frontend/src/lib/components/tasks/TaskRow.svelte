<script lang="ts">
	import { Check, ArrowRight } from '@lucide/svelte';
	import type { Task } from '#lib/api/index.ts';
	import { dueLabel } from '#lib/dates.ts';
	import { estimateLabel } from '#lib/estimates.ts';

	let {
		task,
		today,
		projectName = null,
		selected = false,
		onopen,
		ontoggle
	}: {
		task: Task;
		today: string;
		projectName?: string | null;
		selected?: boolean;
		onopen: () => void;
		ontoggle: () => void;
	} = $props();

	const done = $derived(task.status === 'done');
	const due = $derived(task.dueDate && !done ? dueLabel(task.dueDate, today) : null);
	const estimate = $derived(done ? null : estimateLabel(task.estimatedMinutes));
	const statusLabel: Record<string, string> = { doing: 'Doing', waiting: 'Waiting' };
</script>

<li
	class="group flex items-start gap-3 rounded-md px-3 py-2 transition-colors {selected
		? 'bg-muted'
		: 'hover:bg-muted/50'}"
>
	<button
		role="checkbox"
		aria-checked={done}
		aria-label={done ? `Mark “${task.title}” as not done` : `Mark “${task.title}” as done`}
		onclick={ontoggle}
		class="mt-0.5 flex size-4.5 shrink-0 items-center justify-center rounded-full border transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {done
			? 'border-primary bg-primary text-primary-foreground'
			: 'border-muted-foreground/50 hover:border-primary'}"
	>
		{#if done}<Check class="size-3" strokeWidth={3} />{/if}
	</button>
	<button
		class="flex min-w-0 flex-1 flex-col items-start gap-0.5 text-left focus-visible:outline-none"
		onclick={onopen}
	>
		<span
			class="w-full truncate text-sm {done ? 'text-muted-foreground line-through' : 'font-medium'}"
		>
			{task.title}
		</span>
		{#if task.nextAction && !done}
			<span class="flex w-full items-center gap-1 truncate text-sm text-primary">
				<ArrowRight class="size-3.5 shrink-0" />
				<span class="truncate">{task.nextAction}</span>
			</span>
		{/if}
		{#if due || estimate || projectName || statusLabel[task.status]}
			<span class="flex flex-wrap items-center gap-x-3 text-xs text-muted-foreground">
				{#if statusLabel[task.status]}<span>{statusLabel[task.status]}</span>{/if}
				{#if due}<span class={due.past ? 'text-attention' : ''}>{due.text}</span>{/if}
				{#if estimate}<span title="Estimated time">{estimate}</span>{/if}
				{#if projectName}<span>{projectName}</span>{/if}
			</span>
		{/if}
	</button>
</li>
