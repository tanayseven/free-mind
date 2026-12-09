<script lang="ts">
	import { Plus } from '@lucide/svelte';

	let {
		onadd,
		placeholder = 'Add a task'
	}: { onadd: (title: string) => Promise<unknown>; placeholder?: string } = $props();

	let title = $state('');
</script>

<form
	class="flex items-center gap-3 rounded-md px-3 py-2 focus-within:bg-muted/50"
	onsubmit={async (e) => {
		e.preventDefault();
		if (!title.trim()) return;
		await onadd(title);
		title = '';
	}}
>
	<Plus class="size-4 shrink-0 text-muted-foreground" />
	<input
		bind:value={title}
		aria-label={placeholder}
		{placeholder}
		class="min-w-0 flex-1 bg-transparent text-sm outline-none placeholder:text-muted-foreground"
	/>
</form>
