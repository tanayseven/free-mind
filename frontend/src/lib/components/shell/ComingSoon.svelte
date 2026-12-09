<script lang="ts">
	let { title, description }: { title: string; description: string } = $props();
</script>

<svelte:head>
	<title>{title} · Chitta</title>
</svelte:head>

<div class="mx-auto flex w-full max-w-xl flex-col gap-2 p-8">
	<h1 class="text-xl font-semibold">{title}</h1>
	<p class="text-sm text-muted-foreground">{description}</p>
	<p class="mt-4 text-sm text-muted-foreground">This part of Chitta isn't built yet.</p>
</div>
