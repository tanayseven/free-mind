<script lang="ts">
	import '../app.css';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { Pathname } from '$app/types';
	import { page } from '$app/state';
	import { House, Target, ListTodo, Brain, ChartNoAxesColumn, Settings } from '@lucide/svelte';
	import { SetStatusIcon } from '$lib/api';
	import { appearance } from '$lib/appearance.svelte';
	import { blocking } from '$lib/blocking.svelte';
	import { createChordHandler, destinations, isActive } from '$lib/navigation';
	import StatusDot from '$lib/components/modes/StatusDot.svelte';

	let { children } = $props();

	const icons: Record<string, typeof House> = {
		'/': House,
		'/focus': Target,
		'/tasks': ListTodo,
		'/memory': Brain,
		'/insights': ChartNoAxesColumn,
		'/settings': Settings
	};

	const onChord = createChordHandler();

	function onkeydown(event: KeyboardEvent) {
		const href = onChord(event);
		if (href) {
			event.preventDefault();
			goto(resolve(href));
		}
	}

	// Tray + window icon follow the blocking state.
	$effect(() => {
		const status = blocking.status;
		SetStatusIcon(status).catch((e: unknown) => console.error('Failed to set status icon:', e));
	});

	// Save the website list whenever it changes (JSON.stringify reads every field).
	$effect(() => {
		if (!blocking.loaded) return;
		blocking.saveWebsites(JSON.parse(JSON.stringify(blocking.websites)));
	});

	onMount(() => {
		appearance.init();
		blocking.load();

		// The tray asks the window to open a page (e.g. blocking settings).
		let unlisten: (() => void) | undefined;
		import('@tauri-apps/api/event')
			.then(({ listen }) => listen<Pathname>('navigate', (e) => goto(resolve(e.payload))))
			.then((fn) => (unlisten = fn))
			.catch(() => {}); // not running inside Tauri (tests, plain browser)
		return () => unlisten?.();
	});
</script>

<svelte:window {onkeydown} />

<div class="app flex h-screen overflow-hidden">
	<nav
		aria-label="Main"
		class="flex w-48 shrink-0 flex-col gap-1 border-r border-sidebar-border bg-sidebar px-3 py-4"
	>
		<span class="px-2 pb-4 text-lg font-bold tracking-tight">Chitta</span>
		{#each destinations as d (d.href)}
			{@const Icon = icons[d.href]}
			{@const active = isActive(d.href, page.url.pathname)}
			<a
				href={resolve(d.href)}
				aria-current={active ? 'page' : undefined}
				title="g then {d.key}"
				class="flex h-9 items-center gap-2.5 rounded-md px-2 text-sm font-medium transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none
					{active
					? 'bg-background text-foreground shadow-xs'
					: 'text-muted-foreground hover:bg-background/60 hover:text-foreground'}"
			>
				<Icon class="size-4" />
				{d.label}
			</a>
		{/each}
		{#if blocking.enabled && blocking.phase === 'ready'}
			<a
				href={resolve('/settings/blocking')}
				class="mt-auto rounded-md px-2 py-1 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
			>
				<StatusDot isBlocking={blocking.isBlocking} />
			</a>
		{/if}
	</nav>
	<main class="flex min-h-0 min-w-0 flex-1 flex-col overflow-y-auto">
		{@render children()}
	</main>
</div>
