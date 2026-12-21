<script lang="ts">
	// Each kind of interruption can be turned off on its own (FR-08.3).
	import { onMount } from 'svelte';
	import type { AlarmAccess, Preferences } from '#lib/api/index.ts';
	import { GetAlarmAccess, OpenAlarmSettings } from '#lib/api/index.ts';
	import { isMobile } from '#lib/platform.ts';
	import { dayPlan } from '#lib/plan.svelte.ts';
	import { attempt } from '#lib/toast.svelte.ts';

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
			key: 'nudge',
			label: 'When I drift off',
			hint: 'A nudge back to today’s open tasks, saying how many are left, when nothing has moved for a while.'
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

	// On Android, what the system allows: checked again on returning from its settings.
	let access = $state<AlarmAccess | null>(null);
	function checkAccess() {
		if (!isMobile || document.visibilityState !== 'visible') return;
		GetAlarmAccess()
			.then((a) => (access = a))
			.catch(() => {});
	}
	onMount(checkAccess);

	function save(change: Partial<Preferences>) {
		const current = dayPlan.preferences;
		if (current) attempt(() => dayPlan.savePreferences({ ...current, ...change }));
	}
</script>

<svelte:document onvisibilitychange={checkAccess} />

<section class="flex flex-col gap-3" aria-labelledby="notifications-heading">
	<h2 id="notifications-heading" class="text-sm font-semibold">Notifications</h2>
	{#if access && !access.notifications}
		<p class="flex flex-col items-start gap-1 text-sm text-muted-foreground">
			Notifications are off for Chitta, so reminders and “time’s up” stay quiet.
			<button
				class="font-medium text-primary underline-offset-4 hover:underline"
				onclick={() => attempt(() => OpenAlarmSettings('notifications'))}
			>
				Turn them on
			</button>
		</p>
	{:else if access && !access.exactAlarms}
		<p class="flex flex-col items-start gap-1 text-sm text-muted-foreground">
			Reminders may arrive a few minutes late until Chitta can set exact alarms.
			<button
				class="font-medium text-primary underline-offset-4 hover:underline"
				onclick={() => attempt(() => OpenAlarmSettings('alarms'))}
			>
				Allow exact alarms
			</button>
		</p>
	{/if}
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
			{#if t.key === 'nudge'}
				{#if prefs.nudge}
					<label class="ml-7 flex items-center gap-2 text-sm">
						After
						<input
							type="number"
							min="1"
							max="240"
							aria-label="Minutes without progress before a nudge"
							value={prefs.nudgeAfterMinutes}
							onchange={(e) => {
								const minutes = Math.round(Number(e.currentTarget.value));
								if (minutes >= 1 && minutes <= 240) save({ nudgeAfterMinutes: minutes });
								else e.currentTarget.value = String(prefs.nudgeAfterMinutes);
							}}
							class="h-8 w-16 rounded-md border border-input bg-background px-2 text-sm"
						/>
						minutes without finishing a task or focusing
					</label>
				{/if}
			{:else if t.key === 'reflectionPrompt'}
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
		{/each}
	{/if}
</section>
