<script lang="ts">
	import '../app.css';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { Pathname } from '$app/types';
	import { page } from '$app/state';
	import {
		House,
		Target,
		ListTodo,
		Brain,
		ChartNoAxesColumn,
		Settings,
		Plus,
		Search as SearchIcon
	} from '@lucide/svelte';
	import { SetStatusIcon, TaskCounts } from '$lib/api';
	import { appearance } from '$lib/appearance.svelte';
	import { blocking } from '$lib/blocking.svelte';
	import { changes } from '$lib/changes.svelte';
	import { focus } from '$lib/focus.svelte';
	import { dayPlan } from '$lib/plan.svelte';
	import { localToday } from '$lib/dates';
	import { createChordHandler, destinations, isActive, isTyping } from '$lib/navigation';
	import StatusDot from '$lib/components/modes/StatusDot.svelte';
	import QuickCapture from '$lib/components/shell/QuickCapture.svelte';
	import SearchDialog from '$lib/components/shell/SearchDialog.svelte';
	import Toaster from '$lib/components/shell/Toaster.svelte';
	import RecoveryPrompt from '$lib/components/focus/RecoveryPrompt.svelte';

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
	const captureKey =
		typeof navigator !== 'undefined' && /Mac/.test(navigator.userAgent) ? '⌘K' : 'Ctrl K';

	let captureOpen = $state(false);
	let searchOpen = $state(false);
	let inboxCount = $state(0);

	// The inbox badge reloads after any write.
	$effect(() => {
		void changes.version;
		TaskCounts(localToday())
			.then((c) => (inboxCount = c.inbox))
			.catch(() => {}); // not running inside Tauri (tests, plain browser)
	});

	function onkeydown(event: KeyboardEvent) {
		// Quick capture works from anywhere, even mid-typing (FR-01.1).
		if (event.key.toLowerCase() === 'k' && (event.metaKey || event.ctrlKey)) {
			event.preventDefault();
			searchOpen = false;
			captureOpen = true;
			return;
		}
		if (captureOpen || searchOpen) return;
		if (event.key === '/' && !isTyping(event.target)) {
			event.preventDefault();
			searchOpen = true;
			return;
		}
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
		focus.load(true);
		dayPlan.load();

		// The tray asks the window to open a page (e.g. blocking settings).
		let unlisten: (() => void) | undefined;
		import('@tauri-apps/api/event')
			.then(({ listen }) => listen<Pathname>('navigate', (e) => goto(resolve(e.payload))))
			.then((fn) => (unlisten = fn))
			.catch(() => {}); // not running inside Tauri (tests, plain browser)
		return () => unlisten?.();
	});

	const navItem =
		'flex h-9 items-center gap-2.5 rounded-md px-2 text-sm font-medium transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none';
</script>

<svelte:window {onkeydown} />

<div class="app flex h-screen overflow-hidden">
	<nav
		aria-label="Main"
		class="flex w-52 shrink-0 flex-col gap-1 border-r border-sidebar-border bg-sidebar px-3 py-4"
	>
		<span class="px-2 pb-3 text-lg font-bold tracking-tight">Chitta</span>
		<button
			onclick={() => (captureOpen = true)}
			class="{navItem} bg-primary text-primary-foreground shadow-xs hover:bg-primary/90"
		>
			<Plus class="size-4" />
			Capture
			<kbd class="ml-auto font-sans text-xs opacity-80">{captureKey}</kbd>
		</button>
		<button
			onclick={() => (searchOpen = true)}
			class="{navItem} mb-3 text-muted-foreground hover:bg-background/60 hover:text-foreground"
		>
			<SearchIcon class="size-4" />
			Search
			<kbd class="ml-auto font-sans text-xs">/</kbd>
		</button>
		{#each destinations as d (d.href)}
			{@const Icon = icons[d.href]}
			{@const active = isActive(d.href, page.url.pathname)}
			<a
				href={resolve(d.href)}
				aria-current={active ? 'page' : undefined}
				title="g then {d.key}"
				class="{navItem} {active
					? 'bg-background text-foreground shadow-xs'
					: 'text-muted-foreground hover:bg-background/60 hover:text-foreground'}"
			>
				<Icon class="size-4" />
				{d.label}
				{#if d.href === '/tasks' && inboxCount > 0}
					<span
						class="ml-auto rounded-full bg-muted px-1.5 text-xs text-muted-foreground"
						title="{inboxCount} in your inbox">{inboxCount}</span
					>
				{/if}
				{#if d.href === '/focus' && focus.session}
					<span
						class="ml-auto font-mono text-xs text-muted-foreground tabular-nums"
						title={focus.session.status === 'paused' ? 'Paused' : 'Focus session running'}
						>{focus.session.status === 'paused' ? 'paused' : focus.face}</span
					>
				{/if}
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

<QuickCapture bind:open={captureOpen} />
<SearchDialog bind:open={searchOpen} />
<Toaster />
<RecoveryPrompt />
