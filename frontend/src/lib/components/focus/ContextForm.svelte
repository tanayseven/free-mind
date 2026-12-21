<script lang="ts">
	// Where the user left off (FR-06.1–06.3). Every field is optional and starts
	// from the last saved context; saving appends a new one.
	import { untrack } from 'svelte';
	import { SaveContext, type ContextFields, type SessionContext } from '#lib/api/index.ts';

	let {
		sessionId = null,
		taskId = null,
		initial = {},
		heading = 'Where did you leave off?',
		submitLabel = 'Save',
		cancelLabel = 'Skip',
		onsaved,
		oncancel
	}: {
		sessionId?: string | null;
		taskId?: string | null;
		initial?: Partial<ContextFields>;
		heading?: string;
		submitLabel?: string;
		cancelLabel?: string;
		onsaved: (context: SessionContext | null) => void;
		oncancel?: () => void;
	} = $props();

	type Field = keyof ContextFields;
	const fields: { key: Field; label: string; placeholder: string; more?: boolean }[] = [
		{ key: 'progress', label: 'Progress', placeholder: 'What did you get done?' },
		{ key: 'nextAction', label: 'Next action', placeholder: 'The very next small step' },
		{
			key: 'openQuestions',
			label: 'Open questions',
			placeholder: 'Anything unresolved',
			more: true
		},
		{
			key: 'blockers',
			label: 'Blockers',
			placeholder: "What's in the way, if anything",
			more: true
		},
		{ key: 'decisions', label: 'Decisions', placeholder: 'Choices you made, and why', more: true }
	];

	const values = $state<Record<Field, string>>(
		untrack(() => ({
			progress: initial.progress ?? '',
			nextAction: initial.nextAction ?? '',
			openQuestions: initial.openQuestions ?? '',
			blockers: initial.blockers ?? '',
			decisions: initial.decisions ?? ''
		}))
	);
	let showMore = $state(
		untrack(() => Boolean(initial.openQuestions || initial.blockers || initial.decisions))
	);
	let saving = $state(false);
	let error = $state('');

	async function save() {
		if (saving) return;
		saving = true;
		error = '';
		try {
			onsaved(await SaveContext({ sessionId, taskId, ...values }));
		} catch (e) {
			error = String(e);
		} finally {
			saving = false;
		}
	}
</script>

<form
	class="flex flex-col gap-3"
	aria-label={heading}
	onsubmit={(e) => {
		e.preventDefault();
		save();
	}}
>
	<h3 class="text-sm font-semibold">{heading}</h3>
	{#each fields.filter((f) => !f.more || showMore) as field (field.key)}
		<label class="flex flex-col gap-1 text-xs font-medium text-muted-foreground">
			{field.label}
			<textarea
				bind:value={values[field.key]}
				placeholder={field.placeholder}
				rows="2"
				onkeydown={(e) => {
					if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
						e.preventDefault();
						save();
					}
				}}
				class="w-full resize-y rounded-md border border-input bg-background p-2 text-sm text-foreground outline-none placeholder:text-muted-foreground focus-visible:ring-1 focus-visible:ring-ring"
			></textarea>
		</label>
	{/each}
	{#if !showMore}
		<button
			type="button"
			class="self-start text-xs text-muted-foreground hover:text-foreground"
			onclick={() => (showMore = true)}
		>
			Add questions, blockers or decisions
		</button>
	{/if}
	{#if error}
		<p class="text-sm text-destructive" role="alert">{error}</p>
	{/if}
	<div class="flex items-center gap-2">
		<button
			type="submit"
			disabled={saving}
			class="inline-flex h-8 items-center rounded-md bg-primary px-4 text-sm font-medium text-primary-foreground hover:bg-primary/90 disabled:opacity-60"
		>
			{submitLabel}
		</button>
		{#if oncancel}
			<button
				type="button"
				class="inline-flex h-8 items-center rounded-md px-3 text-sm text-muted-foreground hover:bg-muted hover:text-foreground"
				onclick={oncancel}
			>
				{cancelLabel}
			</button>
		{/if}
		<span class="ml-auto text-xs text-muted-foreground">All optional · ⌘/Ctrl+Enter to save</span>
	</div>
</form>
