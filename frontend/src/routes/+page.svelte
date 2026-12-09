<script lang="ts">
	import { ShieldCheck } from '@lucide/svelte';
	import { resolve } from '$app/paths';
	import { blocking } from '$lib/blocking.svelte';
	import BlockingSummary from '$lib/components/BlockingSummary.svelte';
</script>

<svelte:head>
	<title>Chitta</title>
	<meta name="description" content="Focus, planning and memory for people with ADHD" />
</svelte:head>

<div class="mx-auto flex w-full max-w-2xl flex-col gap-8 p-8">
	<section class="flex flex-col gap-2">
		<h1 class="text-xl font-semibold">Home</h1>
		<p class="text-sm text-muted-foreground">
			Your priorities for today, a suggested next step and where you left off will appear here.
		</p>
	</section>

	{#if blocking.loaded}
		<section class="flex items-start gap-3 rounded-lg border border-border/60 p-4">
			<ShieldCheck class="mt-0.5 size-5 shrink-0 text-primary" strokeWidth={1.5} />
			<div class="flex flex-col gap-1">
				<h2 class="text-sm font-semibold">Distraction blocking</h2>
				{#if !blocking.enabled}
					<p class="text-sm text-muted-foreground">Off. You can turn it on if it helps you.</p>
				{:else if blocking.phase === 'ready'}
					<BlockingSummary />
				{:else if blocking.phase === 'needs-permission'}
					<p class="text-sm text-muted-foreground">
						Needs a one-time permission before it can run.
					</p>
				{:else}
					<p class="text-sm text-muted-foreground">Connecting…</p>
				{/if}
				<a
					href={resolve('/settings/blocking')}
					class="w-fit text-sm font-medium text-primary hover:underline focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
				>
					Blocking settings
				</a>
			</div>
		</section>
	{/if}
</div>
