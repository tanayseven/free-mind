<script lang="ts">
	// Rough time a task needs: a few quick choices, or a custom number of minutes.
	import { ESTIMATES, formatMinutes } from '#lib/estimates.ts';

	let {
		value,
		onchange
	}: {
		value: number | null;
		onchange: (minutes: number | null) => void;
	} = $props();

	const preset = $derived(value !== null && (ESTIMATES as readonly number[]).includes(value));
	let customOpen = $state(false);
	const custom = $derived(customOpen || (value !== null && !preset));

	function pick(minutes: number) {
		customOpen = false;
		onchange(value === minutes ? null : minutes);
	}

	const chip =
		'rounded-md border px-2 py-1 text-xs font-medium transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none';
	const on = 'border-primary bg-primary text-primary-foreground';
	const off = 'border-border bg-background hover:bg-muted';
</script>

<div class="flex flex-col gap-2">
	<div class="flex flex-wrap gap-1.5" role="radiogroup" aria-label="Estimated time">
		{#each ESTIMATES as minutes (minutes)}
			<button
				type="button"
				role="radio"
				aria-checked={value === minutes}
				class="{chip} {value === minutes ? on : off}"
				onclick={() => pick(minutes)}
			>
				{formatMinutes(minutes)}
			</button>
		{/each}
		<button
			type="button"
			role="radio"
			aria-checked={custom}
			class="{chip} {custom ? on : off}"
			onclick={() => (customOpen = true)}
		>
			Other
		</button>
		{#if value !== null}
			<button
				type="button"
				class="px-1 text-xs text-muted-foreground underline-offset-4 hover:underline"
				onclick={() => {
					customOpen = false;
					onchange(null);
				}}
			>
				Clear
			</button>
		{/if}
	</div>
	{#if custom}
		<label class="flex items-center gap-2 text-sm">
			<input
				type="number"
				min="1"
				max="6000"
				aria-label="Estimated minutes"
				value={value ?? ''}
				onchange={(e) => {
					const n = Math.round(Number(e.currentTarget.value));
					onchange(e.currentTarget.value === '' || !(n > 0) ? null : n);
				}}
				class="h-8 w-20 rounded-md border border-input bg-background px-2 text-sm"
			/>
			minutes
		</label>
	{/if}
</div>
