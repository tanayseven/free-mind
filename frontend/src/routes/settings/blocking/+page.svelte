<script lang="ts">
	import {
		Infinity as InfinityIcon,
		Timer,
		CalendarClock,
		AlarmClock,
		ShieldCheck
	} from '@lucide/svelte';
	import { Switch } from '$lib/components/ui/switch';
	import { Tabs, TabsList, TabsTrigger, TabsContent } from '$lib/components/ui/tabs';
	import { blocking } from '$lib/blocking.svelte';
	import FreeMode from '$lib/components/modes/FreeMode.svelte';
	import TimerMode from '$lib/components/modes/TimerMode.svelte';
	import ScheduleMode from '$lib/components/modes/ScheduleMode.svelte';
	import PomodoroMode from '$lib/components/modes/PomodoroMode.svelte';
	import WebsitesTab from '$lib/components/WebsitesTab.svelte';
	import UnblockWaitSetting from '$lib/components/UnblockWaitSetting.svelte';
	import BlockingSummary from '$lib/components/shell/BlockingSummary.svelte';

	const modes = [
		{ value: 'free', label: 'Free', icon: InfinityIcon },
		{ value: 'timer', label: 'Timer', icon: Timer },
		{ value: 'schedule', label: 'Schedule', icon: CalendarClock },
		{ value: 'pomodoro', label: 'Pomodoro', icon: AlarmClock }
	] as const;

	let selectedMode = $state('free');
	const start = () => blocking.start();
	const stop = () => blocking.stop();
</script>

<svelte:head>
	<title>Distraction blocking · Chitta</title>
</svelte:head>

<div class="flex min-h-0 flex-1 flex-col">
	<section class="flex max-w-xl flex-col gap-2 px-6 pt-6">
		<div class="flex items-center justify-between gap-4">
			<h2 id="blocking-label" class="text-sm font-semibold">Block distracting websites</h2>
			<Switch
				aria-labelledby="blocking-label"
				checked={blocking.enabled}
				disabled={!blocking.loaded || blocking.isBlocking || blocking.phase === 'installing'}
				onCheckedChange={(on) => blocking.setEnabled(on)}
			/>
		</div>
		<p class="text-sm text-muted-foreground">
			Optional. Chitta blocks sites by editing your system's hosts file through a small helper,
			which needs your permission once. It's an aid, not a substitute for the rest of your focus
			routine, and you can turn it off at any time.
		</p>
		{#if blocking.isBlocking}
			<p class="text-xs text-muted-foreground">Stop blocking before turning this off.</p>
		{/if}
	</section>

	{#if blocking.enabled}
		{#if blocking.phase === 'connecting' || blocking.phase === 'installing'}
			<p class="px-6 pt-8 text-sm text-muted-foreground" role="status">
				{blocking.phase === 'installing'
					? 'Waiting for permission… Enter your password in the system prompt.'
					: 'Connecting to the blocking helper…'}
			</p>
		{:else if blocking.phase === 'needs-permission'}
			<div class="flex max-w-md flex-col items-start gap-3 px-6 pt-8">
				<ShieldCheck class="size-10 text-primary" strokeWidth={1.5} />
				<h3 class="font-semibold">One-time setup</h3>
				<p class="text-sm text-muted-foreground">
					Editing the hosts file needs your permission once. After that, you can start and stop
					blocking without entering your password.
				</p>
				{#if blocking.error}
					<p class="text-sm text-destructive">{blocking.error}</p>
				{/if}
				<button
					class="inline-flex h-9 items-center justify-center rounded-md bg-primary px-5 text-sm font-medium text-primary-foreground shadow-xs transition-colors hover:bg-primary/90"
					onclick={() => blocking.install()}
				>
					Grant permission
				</button>
			</div>
		{:else if blocking.phase === 'ready'}
			{#if blocking.error}
				<p class="px-6 pt-4 text-sm text-destructive">{blocking.error}</p>
			{/if}
			<Tabs value="block" class="mt-4 flex min-h-0 flex-1 flex-col">
				<TabsList variant="line" class="mx-6 h-10">
					<TabsTrigger value="block" class="h-8 px-4 text-sm">Block</TabsTrigger>
					<TabsTrigger value="websites" class="h-8 px-4 text-sm">Websites</TabsTrigger>
					<TabsTrigger value="options" class="h-8 px-4 text-sm">Options</TabsTrigger>
				</TabsList>

				<TabsContent value="block" class="flex flex-col items-center gap-8 px-6 pt-8 pb-6">
					<div class="flex flex-col items-center gap-2">
						<div
							role="radiogroup"
							aria-label="Blocking mode"
							class="inline-flex gap-1 rounded-lg bg-muted p-1"
						>
							{#each modes as mode (mode.value)}
								<button
									role="radio"
									aria-checked={selectedMode === mode.value}
									disabled={blocking.isBlocking}
									onclick={() => (selectedMode = mode.value)}
									class="inline-flex h-8 items-center gap-1.5 rounded-md px-3 text-sm font-medium transition-colors disabled:cursor-not-allowed
										{selectedMode === mode.value
										? 'bg-background text-foreground shadow-sm'
										: 'text-muted-foreground enabled:hover:text-foreground disabled:opacity-50'}"
								>
									<mode.icon class="size-4" />
									{mode.label}
								</button>
							{/each}
						</div>
						<p class="h-4 text-xs text-muted-foreground">
							{#if blocking.isBlocking}Stop blocking to change the mode.{/if}
						</p>
					</div>

					{#if selectedMode === 'free'}
						<FreeMode
							isBlocking={blocking.isBlocking}
							onStart={start}
							onStop={stop}
							unblockWaiting={blocking.unblockWaiting}
							bind:unblocking={blocking.unblocking}
						/>
					{:else if selectedMode === 'timer'}
						<TimerMode isBlocking={blocking.isBlocking} onStart={start} onStop={stop} />
					{:else if selectedMode === 'schedule'}
						<ScheduleMode isBlocking={blocking.isBlocking} onStart={start} onStop={stop} />
					{:else if selectedMode === 'pomodoro'}
						<PomodoroMode isBlocking={blocking.isBlocking} onStart={start} onStop={stop} />
					{/if}

					<BlockingSummary />
				</TabsContent>

				<TabsContent value="websites" class="flex min-h-0 flex-1 flex-col overflow-hidden">
					<WebsitesTab bind:websites={blocking.websites} isBlocking={blocking.isBlocking} />
				</TabsContent>

				<TabsContent value="options" class="max-w-xl px-6 pt-6">
					<UnblockWaitSetting />
				</TabsContent>
			</Tabs>
		{/if}
	{/if}
</div>
