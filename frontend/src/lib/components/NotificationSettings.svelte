<script lang="ts">
	// Each kind of interruption can be turned off on its own (FR-08.3).
	import type { Preferences } from '$lib/api';
	import { dayPlan } from '$lib/plan.svelte';
	import { attempt } from '$lib/toast.svelte';

	const toggles: { key: keyof Preferences; label: string; hint: string }[] = [
		{
			key: 'notifyFocus',
			label: 'When focus time is up',
			hint: 'At the end of a planned focus session.'
		},
		{ key: 'notifyReminders', label: 'Reminders', hint: 'The ones you set on tasks.' },
		{
			key: 'notifyDue',
			label: 'What’s due today',
			hint: 'One note around 9:00, only on days something is due.'
		},
		{
			key: 'reflectionPrompt',
			label: 'End-of-day reflection',
			hint: 'A short, skippable question on Home on days you planned.'
		}
	];

	$effect(() => {
		if (!dayPlan.preferences) dayPlan.load();
	});

	function save(change: Partial<Preferences>) {
		const current = dayPlan.preferences;
		if (current) attempt(() => dayPlan.savePreferences({ ...current, ...change }));
	}
</script>

<section class="flex flex-col gap-3" aria-labelledby="notifications-heading">
	<h2 id="notifications-heading" class="text-sm font-semibold">Notifications</h2>
	{#if dayPlan.preferences}
		{@const prefs = dayPlan.preferences}
		{#each toggles as t (t.key)}
			<label class="flex items-start gap-3 text-sm">
				<input
					type="checkbox"
					checked={prefs[t.key] as boolean}
					onchange={(e) => save({ [t.key]: e.currentTarget.checked })}
					class="mt-1 accent-primary"
				/>
				<span class="flex flex-col">
					{t.label}
					<span class="text-xs text-muted-foreground">{t.hint}</span>
				</span>
			</label>
		{/each}
		{#if prefs.reflectionPrompt}
			<label class="ml-7 flex items-center gap-2 text-sm">
				Offer it after
				<input
					type="time"
					value={prefs.reflectionAfter}
					onchange={(e) =>
						e.currentTarget.value && save({ reflectionAfter: e.currentTarget.value })}
					class="h-8 rounded-md border border-input bg-background px-2 text-sm"
				/>
			</label>
		{/if}
	{/if}
</section>
