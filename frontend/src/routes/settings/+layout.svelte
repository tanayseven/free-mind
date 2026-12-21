<script lang="ts">
	import { page } from '$app/state';
	import { resolve } from '$app/paths';
	import type { RouteId } from '$app/types';
	import { isMobile } from '#lib/platform.ts';

	let { children } = $props();

	const all: { href: RouteId; label: string }[] = [
		{ href: '/settings', label: 'General' },
		{ href: '/settings/blocking', label: 'Distraction blocking' }
	];
	const sections = all.filter((s) => !isMobile || s.href === '/settings');
</script>

<div class="flex min-h-0 flex-1 flex-col">
	<div class="flex items-center gap-6 border-b border-border/50 px-4 pt-4 md:px-6">
		<h1 class="pb-3 text-lg font-semibold">Settings</h1>
		<nav aria-label="Settings sections" class="flex gap-1">
			{#each sections as s (s.href)}
				{@const active = page.url.pathname === s.href}
				<a
					href={resolve(s.href)}
					aria-current={active ? 'page' : undefined}
					class="-mb-px border-b-2 px-3 pb-3 text-sm font-medium transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none
						{active
						? 'border-primary text-foreground'
						: 'border-transparent text-muted-foreground hover:text-foreground'}"
				>
					{s.label}
				</a>
			{/each}
		</nav>
	</div>
	{@render children()}
</div>
