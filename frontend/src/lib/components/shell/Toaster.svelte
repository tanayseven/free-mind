<script lang="ts">
	import { X } from '@lucide/svelte';
	import { toasts, type Toast } from '#lib/toast.svelte.ts';
	import { changes } from '#lib/changes.svelte.ts';

	async function undo(toast: Toast) {
		toasts.dismiss(toast.id);
		try {
			await toast.undo?.();
			changes.bump();
		} catch (e) {
			toasts.error(String(e));
		}
	}
</script>

<div
	class="pointer-events-none fixed right-4 bottom-[calc(5.5rem+env(safe-area-inset-bottom))] left-4 z-50 flex flex-col gap-2 md:bottom-4 md:left-auto md:w-80"
	aria-live="polite"
>
	{#each toasts.items as toast (toast.id)}
		<div
			role={toast.error ? 'alert' : 'status'}
			class="pointer-events-auto flex items-center gap-3 rounded-lg border border-border bg-popover px-4 py-3 text-sm text-popover-foreground shadow-md"
		>
			<span class="min-w-0 flex-1 {toast.error ? 'text-destructive' : ''}">{toast.message}</span>
			{#if toast.undo}
				<button
					class="shrink-0 font-medium text-primary hover:underline focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
					onclick={() => undo(toast)}
				>
					Undo
				</button>
			{/if}
			<button
				aria-label="Dismiss"
				class="shrink-0 text-muted-foreground hover:text-foreground"
				onclick={() => toasts.dismiss(toast.id)}
			>
				<X class="size-4" />
			</button>
		</div>
	{/each}
</div>
