// Primary destinations (PRD §7.1) and their "g then key" shortcuts.

import type { Pathname } from '$app/types';

export interface Destination {
	href: Pathname;
	label: string;
	/** Pressed after `g`, e.g. `g t` opens Tasks. */
	key: string;
}

export const destinations: Destination[] = [
	{ href: '/', label: 'Home', key: 'h' },
	{ href: '/focus', label: 'Focus', key: 'f' },
	{ href: '/tasks', label: 'Tasks', key: 't' },
	{ href: '/memory', label: 'Memory', key: 'm' },
	{ href: '/insights', label: 'Insights', key: 'i' },
	{ href: '/settings', label: 'Settings', key: 's' }
];

/** Whether `href` is the current page or a parent of it. */
export function isActive(href: Pathname, pathname: string): boolean {
	return href === '/' ? pathname === '/' : pathname === href || pathname.startsWith(href + '/');
}

/** True when keys typed now belong to a text field, not to shortcuts. */
export function isTyping(target: EventTarget | null): boolean {
	const el = target as { tagName?: string; isContentEditable?: boolean } | null;
	if (!el) return false;
	return !!el.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(el.tagName ?? '');
}

/** How long after `g` the second key still counts. */
const CHORD_MS = 1500;

/**
 * Tracks `g` + key chords. Feed it every keydown; it returns the route to open,
 * or null.
 */
export function createChordHandler(now: () => number = Date.now) {
	let gPressedAt: number | null = null;
	return (event: Pick<KeyboardEvent, 'key' | 'metaKey' | 'ctrlKey' | 'altKey' | 'target'>) => {
		if (event.metaKey || event.ctrlKey || event.altKey || isTyping(event.target)) {
			gPressedAt = null;
			return null;
		}
		const key = event.key.toLowerCase();
		if (gPressedAt !== null && now() - gPressedAt <= CHORD_MS) {
			gPressedAt = null;
			return destinations.find((d) => d.key === key)?.href ?? null;
		}
		gPressedAt = key === 'g' ? now() : null;
		return null;
	};
}
