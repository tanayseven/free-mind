<script lang="ts">
	import { page } from '$app/state';
	import { focus } from '#lib/focus.svelte.ts';
	import FocusSetup from '#lib/components/focus/FocusSetup.svelte';
	import FocusSession from '#lib/components/focus/FocusSession.svelte';
	import WrapUp from '#lib/components/focus/WrapUp.svelte';

	const taskId = $derived(page.url.searchParams.get('task'));
</script>

<svelte:head>
	<title>Focus · Chitta</title>
</svelte:head>

<div class="mx-auto flex w-full max-w-2xl flex-col gap-6 p-4 md:p-8">
	{#if !focus.loaded}
		<p class="text-sm text-muted-foreground" role="status">Loading…</p>
	{:else if focus.session}
		<FocusSession session={focus.session} />
	{:else if focus.ended}
		{#key focus.ended.id}
			<WrapUp session={focus.ended} />
		{/key}
	{:else}
		<div class="flex flex-col gap-1">
			<h1 class="text-xl font-semibold">Focus</h1>
			<p class="text-sm text-muted-foreground">One thing at a time. Pick it, pick a length, go.</p>
		</div>
		<FocusSetup {taskId} />
	{/if}
</div>
