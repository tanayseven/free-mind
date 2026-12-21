<script lang="ts">
	import { Monitor, Sun, Moon } from '@lucide/svelte';
	import type { ThemePreference } from '#lib/theme.ts';
	import { appearance } from '#lib/appearance.svelte.ts';
	import About from '#lib/components/About.svelte';
	import DataSettings from '#lib/components/DataSettings.svelte';
	import NotificationSettings from '#lib/components/NotificationSettings.svelte';

	const themes: { value: ThemePreference; label: string; icon: typeof Sun }[] = [
		{ value: 'system', label: 'System', icon: Monitor },
		{ value: 'light', label: 'Light', icon: Sun },
		{ value: 'dark', label: 'Dark', icon: Moon }
	];

	const segment =
		'inline-flex h-8 items-center gap-1.5 rounded-md px-3 text-sm font-medium transition-colors';
</script>

<svelte:head>
	<title>Settings · Chitta</title>
</svelte:head>

<div class="flex w-full max-w-xl flex-col gap-8 p-6">
	<section class="flex flex-col gap-2">
		<h2 class="text-sm font-semibold">Appearance</h2>
		<div
			role="radiogroup"
			aria-label="Theme"
			class="inline-flex w-fit gap-1 rounded-lg bg-muted p-1"
		>
			{#each themes as t (t.value)}
				<button
					role="radio"
					aria-checked={appearance.theme === t.value}
					onclick={() => appearance.set(t.value)}
					class="{segment} {appearance.theme === t.value
						? 'bg-background text-foreground shadow-sm'
						: 'text-muted-foreground hover:text-foreground'}"
				>
					<t.icon class="size-4" />
					{t.label}
				</button>
			{/each}
		</div>
	</section>

	<NotificationSettings />

	<DataSettings />

	<section class="flex flex-col gap-2">
		<h2 class="text-sm font-semibold">About</h2>
		<About />
	</section>
</div>
