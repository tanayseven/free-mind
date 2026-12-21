<script lang="ts">
	// Optional, user-chosen energy for the day (PRD §7.3): a planning aid, not
	// an assessment. Choosing again clears it.
	import type { Energy } from '#lib/api/index.ts';
	import { dayPlan } from '#lib/plan.svelte.ts';
	import { attempt } from '#lib/toast.svelte.ts';

	const levels: { value: Energy; label: string }[] = [
		{ value: 'low', label: 'Low' },
		{ value: 'medium', label: 'Medium' },
		{ value: 'high', label: 'High' }
	];

	function pick(value: Energy) {
		attempt(() => dayPlan.setEnergy(dayPlan.energy === value ? null : value));
	}
</script>

<div class="flex flex-wrap items-center gap-3">
	<span id="energy-label" class="text-sm">Energy today?</span>
	<div
		role="radiogroup"
		aria-labelledby="energy-label"
		class="inline-flex gap-1 rounded-lg bg-muted p-1"
	>
		{#each levels as level (level.value)}
			<button
				type="button"
				role="radio"
				aria-checked={dayPlan.energy === level.value}
				onclick={() => pick(level.value)}
				class="rounded-md px-3 py-1 text-xs font-medium transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {dayPlan.energy ===
				level.value
					? 'bg-background text-foreground shadow-sm'
					: 'text-muted-foreground hover:text-foreground'}"
			>
				{level.label}
			</button>
		{/each}
	</div>
	<span class="text-xs text-muted-foreground">
		{#if dayPlan.low}
			Keeping things small today.
		{:else}
			Optional. It only changes what's suggested.
		{/if}
	</span>
</div>
