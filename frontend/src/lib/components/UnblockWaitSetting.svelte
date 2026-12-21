<script lang="ts">
	import { Check } from '@lucide/svelte';
	import { blocking } from '#lib/blocking.svelte.ts';

	const waitPresets = [10, 30, 60, 120];
	const MIN_WAIT = 1;
	const MAX_WAIT = 300;

	let saved = $state(false);
	let savedTimer: ReturnType<typeof setTimeout> | undefined;

	async function setWait(seconds: number) {
		if (isNaN(seconds) || seconds < MIN_WAIT || seconds > MAX_WAIT) return;
		blocking.unblockWaiting = seconds;
		try {
			await blocking.saveSettings();
			saved = true;
			clearTimeout(savedTimer);
			savedTimer = setTimeout(() => (saved = false), 1500);
		} catch (err: unknown) {
			console.error('Failed to save settings:', err);
		}
	}

	const segment =
		'inline-flex h-8 items-center gap-1.5 rounded-md px-3 text-sm font-medium transition-colors';
	const segmentOn = 'bg-background text-foreground shadow-sm';
	const segmentOff = 'text-muted-foreground hover:text-foreground';
</script>

<section class="flex flex-col gap-2">
	<div class="flex items-center gap-2">
		<h2 class="text-sm font-semibold">Wait before unblocking</h2>
		{#if saved}
			<span class="inline-flex items-center gap-1 text-xs text-primary" role="status">
				<Check class="size-3.5" /> Saved
			</span>
		{/if}
	</div>
	<p class="text-sm text-muted-foreground">
		When you stop blocking in Free mode, Chitta makes you wait this long first. The pause gives you
		a moment to reconsider before distractions come back.
	</p>
	<div class="mt-1 flex flex-wrap items-center gap-3">
		<div role="radiogroup" aria-label="Wait time" class="inline-flex gap-1 rounded-lg bg-muted p-1">
			{#each waitPresets as s (s)}
				<button
					role="radio"
					aria-checked={blocking.unblockWaiting === s}
					onclick={() => setWait(s)}
					class="{segment} {blocking.unblockWaiting === s ? segmentOn : segmentOff}"
				>
					{s < 60 ? `${s}s` : `${s / 60} min`}
				</button>
			{/each}
		</div>
		<label class="flex items-center gap-2 text-sm text-muted-foreground">
			or
			<input
				type="number"
				min={MIN_WAIT}
				max={MAX_WAIT}
				value={blocking.unblockWaiting}
				onchange={(e) => setWait(parseInt(e.currentTarget.value, 10))}
				class="w-20 rounded-md border border-input bg-background px-2 py-1 text-sm text-foreground focus-visible:ring-1 focus-visible:ring-ring focus-visible:outline-none"
			/>
			seconds
		</label>
	</div>
</section>
