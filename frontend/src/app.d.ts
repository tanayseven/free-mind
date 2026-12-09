// See https://svelte.dev/docs/kit/types#app.d.ts
// for information about these interfaces
declare global {
	namespace App {
		// interface Error {}
		// interface Locals {}
		// interface PageData {}
		interface PageState {
			/** A sheet open on a phone, so Back closes it (see `+layout.svelte`). */
			sheet?: 'capture' | 'search';
		}
		// interface Platform {}
	}
}

export {};
