<script lang="ts">
	import { Dialog } from 'bits-ui';
	import { Capture, type CaptureKind } from '#lib/api/index.ts';
	import { changes } from '#lib/changes.svelte.ts';
	import { toasts } from '#lib/toast.svelte.ts';

	let { open = $bindable(false) }: { open?: boolean } = $props();

	const kinds: { value: CaptureKind; label: string }[] = [
		{ value: 'task', label: 'Task' },
		{ value: 'note', label: 'Note' },
		{ value: 'idea', label: 'Idea' },
		{ value: 'question', label: 'Question' },
		{ value: 'reminder', label: 'Reminder' }
	];

	let kind = $state<CaptureKind>('task');
	let title = $state('');
	let body = $state('');
	let showBody = $state(false);
	let saving = $state(false);
	let error = $state('');

	// Start fresh each time it opens.
	$effect(() => {
		if (open) {
			kind = 'task';
			title = '';
			body = '';
			showBody = false;
			error = '';
		}
	});

	async function save() {
		if (!title.trim() || saving) return;
		saving = true;
		try {
			await Capture({ kind, title, body: body || null });
			changes.bump();
			toasts.show('Saved to your inbox');
			open = false;
		} catch (e) {
			error = String(e);
		} finally {
			saving = false;
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Portal>
		<Dialog.Overlay class="fixed inset-0 z-40 bg-black/30" />
		<Dialog.Content
			class="fixed top-[20%] left-1/2 z-50 flex w-[min(36rem,90vw)] -translate-x-1/2 flex-col gap-3 rounded-xl border border-border bg-popover p-4 text-popover-foreground shadow-lg"
		>
			<Dialog.Title class="sr-only">Quick capture</Dialog.Title>
			<Dialog.Description class="sr-only">
				Write it down now and sort it later. It goes to your inbox.
			</Dialog.Description>
			<form
				class="flex flex-col gap-3"
				onsubmit={(e) => {
					e.preventDefault();
					save();
				}}
			>
				<input
					bind:value={title}
					aria-label="What's on your mind?"
					placeholder="What's on your mind?"
					class="w-full bg-transparent text-lg outline-none placeholder:text-muted-foreground"
				/>
				{#if showBody}
					<textarea
						bind:value={body}
						aria-label="Details"
						placeholder="Details (optional)"
						rows="4"
						onkeydown={(e) => {
							if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
								e.preventDefault();
								save();
							}
						}}
						class="w-full resize-none rounded-md border border-input bg-background p-2 text-sm outline-none focus-visible:ring-1 focus-visible:ring-ring"
					></textarea>
				{/if}
				<div class="flex flex-wrap items-center gap-2">
					<div role="radiogroup" aria-label="Type" class="flex flex-wrap gap-1">
						{#each kinds as k (k.value)}
							<button
								type="button"
								role="radio"
								aria-checked={kind === k.value}
								onclick={() => (kind = k.value)}
								class="rounded-md px-2 py-1 text-xs font-medium transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {kind ===
								k.value
									? 'bg-primary text-primary-foreground'
									: 'bg-muted text-muted-foreground hover:text-foreground'}"
							>
								{k.label}
							</button>
						{/each}
					</div>
					{#if !showBody}
						<button
							type="button"
							class="text-xs text-muted-foreground hover:text-foreground"
							onclick={() => (showBody = true)}
						>
							Add details
						</button>
					{/if}
					<span class="ml-auto hidden text-xs text-muted-foreground md:inline">
						Enter to save · Esc to close
					</span>
				</div>
				{#if error}
					<p class="text-sm text-destructive" role="alert">{error}</p>
				{/if}
			</form>
		</Dialog.Content>
	</Dialog.Portal>
</Dialog.Root>
