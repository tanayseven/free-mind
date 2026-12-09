import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import type { Pathname } from '$app/types';
import { withQuery, type Query } from './navigation';

/** Opens an in-app page with query parameters, keeping focus and scroll. */
export function navigate(path: Pathname, query: Query = {}, replaceState = false) {
	// The path is resolved; the lint rule can't see through the added query string.
	// eslint-disable-next-line svelte/no-navigation-without-resolve
	return goto(withQuery(resolve(path), query), { keepFocus: true, noScroll: true, replaceState });
}
