<script lang="ts">
	import { blocking } from '#lib/blocking.svelte.ts';
	import { formatElapsed } from '#lib/format.ts';

	let now = $state(Date.now());
	$effect(() => {
		const id = setInterval(() => (now = Date.now()), 15_000);
		return () => clearInterval(id);
	});

	const sites = (n: number) => `${n} website${n !== 1 ? 's' : ''}`;
</script>

<p class="text-sm text-muted-foreground" role="status">
	{#if blocking.isBlocking}
		Blocking {sites(blocking.enabledCount)}
		{#if blocking.since !== null}{formatElapsed(now - blocking.since)}{/if}
	{:else if blocking.enabledCount === 0}
		No websites selected. Add some under Websites.
	{:else}
		{sites(blocking.enabledCount)} ready to block
	{/if}
</p>
