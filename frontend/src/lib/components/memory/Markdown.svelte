<script lang="ts">
	import { renderMarkdown } from '#lib/markdown.ts';

	let { source }: { source: string } = $props();
</script>

<!-- renderMarkdown sanitises the HTML with DOMPurify. -->
<div class="prose prose-sm max-w-none dark:prose-invert">
	<!-- eslint-disable-next-line svelte/no-at-html-tags -->
	{@html renderMarkdown(source)}
</div>
