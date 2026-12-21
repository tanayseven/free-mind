<script lang="ts">
	// The end-of-day reflection (FR-03.4): optional, dismissible, and offered at
	// most once a day (FR-08.4).
	import { dayPlan } from '#lib/plan.svelte.ts';
	import { attempt, toasts } from '#lib/toast.svelte.ts';

	let text = $state('');
	const done = $derived(dayPlan.plan?.items.filter((i) => i.task.status === 'done').length ?? 0);

	async function save() {
		if (!text.trim()) return;
		const saved = await attempt(() => dayPlan.reflect(text));
		if (saved !== undefined) toasts.show('Saved. Rest well.');
	}
</script>

<section class="flex flex-col gap-3 rounded-lg border border-border p-4" aria-label="Reflection">
	<div class="flex flex-col gap-1">
		<h2 class="text-sm font-semibold">How did today go?</h2>
		<p class="text-sm text-muted-foreground">
			{done > 0
				? `${done} of your priorities got done. Whatever happened, it counts.`
				: 'Whatever happened today, it counts. A line or two is plenty.'}
		</p>
	</div>
	<textarea
		bind:value={text}
		rows="3"
		aria-label="Reflection"
		placeholder="What went well, what got in the way, what to remember tomorrow"
		onkeydown={(e) => {
			if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
				e.preventDefault();
				save();
			}
		}}
		class="w-full resize-y rounded-md border border-input bg-background p-2 text-sm outline-none placeholder:text-muted-foreground focus-visible:ring-1 focus-visible:ring-ring"
	></textarea>
	<div class="flex gap-2">
		<button
			class="inline-flex h-8 items-center rounded-md bg-primary px-4 text-sm font-medium text-primary-foreground hover:bg-primary/90 disabled:opacity-60"
			disabled={!text.trim()}
			onclick={save}
		>
			Save
		</button>
		<button
			class="inline-flex h-8 items-center rounded-md px-3 text-sm text-muted-foreground hover:bg-muted hover:text-foreground"
			onclick={() => attempt(() => dayPlan.dismissReflection())}
		>
			Not today
		</button>
	</div>
</section>
