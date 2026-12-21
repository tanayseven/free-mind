<script lang="ts">
	import '../app.css';
	import { onMount, untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { RouteId } from '$app/types';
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
	import { TaskCounts } from '#lib/api/index.ts';
	import { appearance } from '#lib/appearance.svelte.ts';
	import { blocking } from '#lib/blocking.svelte.ts';
	import { changes } from '#lib/changes.svelte.ts';
	import { focus } from '#lib/focus.svelte.ts';
	import { dayPlan } from '#lib/plan.svelte.ts';
	import { localToday } from '#lib/dates.ts';
	import { handleLaunch, syncSoon } from '#lib/device.ts';
	import { isMobile } from '#lib/platform.ts';
	import { toasts } from '#lib/toast.svelte.ts';
	import { createChordHandler, destinations, isActive, isTyping } from '#lib/navigation.ts';
	import StatusDot from '#lib/components/modes/StatusDot.svelte';
	import QuickCapture from '#lib/components/shell/QuickCapture.svelte';
	import SearchDialog from '#lib/components/shell/SearchDialog.svelte';
	import Toaster from '#lib/components/shell/Toaster.svelte';
	import RecoveryPrompt from '#lib/components/focus/RecoveryPrompt.svelte';

	let { children } = $props();

	const icons: Record<string, typeof House> = {
		'/': House,
		'/focus': Target,
		'/tasks': ListTodo,
		'/memory': Brain,
		'/insights': ChartNoAxesColumn,
		'/settings': Settings
	};

	// Insights and Settings are reached from the top bar on a phone.
	// Capture sits in the middle, before Focus.
	const phoneTabs = (['/', '/tasks', '/focus', '/memory'] as const).map((href) => {
		return destinations.find((d) => d.href === href)!;
	});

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

	// On a phone, Back closes an open sheet instead of leaving the page: an
	// open sheet adds a history entry, and going back closes it.
	// Each effect follows one side only, or going back would push the entry again.
	const sheet = $derived(captureOpen ? 'capture' : searchOpen ? 'search' : undefined);
	$effect(() => {
		const wanted = sheet;
		if (!isMobile) return;
		untrack(() => {
			const shown = page.state.sheet;

			// A shallow entry on the current page, so there is no route to resolve.
			// eslint-disable-next-line svelte/no-navigation-without-resolve
			if (wanted && shown !== wanted) goto('', { shallow: true, state: { sheet: wanted } });
			else if (!wanted && shown) history.back();
		});
	});
	$effect(() => {
		const shown = page.state.sheet;
		if (!isMobile || shown) return;
		// Back pressed: the entry is gone, so close what it stood for.
		untrack(() => {
			captureOpen = false;
			searchOpen = false;
		});
	});

	// The phone's alarms and widget follow every change.
	$effect(() => {
		void changes.version;
		if (isMobile) syncSoon();
	});

	// Opened from the Capture tile, the focus notification or the share sheet.
	function onLaunch() {
		handleLaunch({
			capture: () => {
				searchOpen = false;
				captureOpen = true;
			},
			focus: () => goto(resolve('/focus')),
			shared: () => {
				changes.bump();
				toasts.show('Saved to your inbox');
			}
		}).catch((e: unknown) => toasts.error(String(e)));
	}

	function onvisibilitychange() {
		if (!isMobile || document.visibilityState !== 'visible') return;
		onLaunch();
		// A new day for the widget, and reminders delivered while away.
		syncSoon(0);
		dayPlan.load();
	}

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
		if (isMobile) onLaunch();

		// The tray asks the window to open a page (e.g. blocking settings).
		let unlisten: (() => void) | undefined;

		import('@tauri-apps/api/event')
			.then(({ listen }) => listen<RouteId>('navigate', (e) => goto(resolve(e.payload))))
			.then((fn) => (unlisten = fn))
			.catch(() => {}); // not running inside Tauri (tests, plain browser)

		return () => unlisten?.();
	});

	const navItem =
		'flex h-9 items-center gap-2.5 rounded-md px-2 text-sm font-medium transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none';
</script>

<svelte:window {onkeydown} />
<svelte:document {onvisibilitychange} />

<div class="app flex h-dvh flex-col overflow-hidden md:flex-row">
	<!-- Phone: a top bar with search and settings, and tabs at the bottom. -->
	<header
		class="flex shrink-0 items-center gap-1 border-b border-sidebar-border bg-sidebar px-4 pt-[env(safe-area-inset-top)] md:hidden"
	>
		<span class="py-3 text-lg font-bold tracking-tight">Chitta</span>
		<button
			aria-label="Search"
			onclick={() => (searchOpen = true)}
			class="ml-auto rounded-md p-2 text-muted-foreground hover:text-foreground"
		>
			<SearchIcon class="size-5" />
		</button>
		<a
			href={resolve('/settings')}
			aria-label="Settings"
			class="rounded-md p-2 text-muted-foreground hover:text-foreground"
		>
			<Settings class="size-5" />
		</a>
	</header>

	<nav
		aria-label="Main"
		class="hidden w-52 shrink-0 flex-col gap-1 border-r border-sidebar-border bg-sidebar px-3 py-4 md:flex"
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
						title="{inboxCount} in your inbox"
					>
						{inboxCount}
					</span>
				{/if}
				{#if d.href === '/focus' && focus.session}
					<span
						class="ml-auto font-mono text-xs text-muted-foreground tabular-nums"
						title={focus.session.status === 'paused' ? 'Paused' : 'Focus session running'}
					>
						{focus.session.status === 'paused' ? 'paused' : focus.face}
					</span>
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

	<nav
		aria-label="Main"
		class="flex shrink-0 items-stretch justify-around border-t border-sidebar-border bg-sidebar pb-[max(env(safe-area-inset-bottom),1.25rem)] md:hidden"
	>
		{#each phoneTabs as d (d.href)}
			{@const Icon = icons[d.href]}
			{@const active = isActive(d.href, page.url.pathname)}
			{#if d.href === '/focus'}
				<button
					aria-label="Capture"
					onclick={() => (captureOpen = true)}
					class="my-1.5 flex w-14 items-center justify-center rounded-full bg-primary text-primary-foreground shadow-xs"
				>
					<Plus class="size-6" />
				</button>
			{/if}
			<a
				href={resolve(d.href)}
				aria-current={active ? 'page' : undefined}
				class="relative flex flex-1 flex-col items-center gap-0.5 py-2 text-[11px] font-medium {active
					? 'text-primary'
					: 'text-muted-foreground'}"
			>
				<Icon class="size-5" />
				{d.href === '/focus' && focus.session
					? focus.session.status === 'paused'
						? 'Paused'
						: focus.face
					: d.label}
				{#if d.href === '/tasks' && inboxCount > 0}
					<span
						class="absolute top-1 right-1/4 rounded-full bg-primary px-1 text-[10px] text-primary-foreground"
					>
						{inboxCount}
					</span>
				{/if}
			</a>
		{/each}
	</nav>
</div>

<QuickCapture bind:open={captureOpen} />
<SearchDialog bind:open={searchOpen} />
<Toaster />
<RecoveryPrompt />
