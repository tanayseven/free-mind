// Saves a little after the user stops typing, and on demand (blur, switching
// away), so edits are never lost and the database isn't written per keystroke.

export function createAutosave(save: () => Promise<unknown>, delayMs = 800) {
	let timer: ReturnType<typeof setTimeout> | null = null;
	let state = $state<'idle' | 'pending' | 'saving' | 'saved' | 'error'>('idle');

	async function flush() {
		if (timer === null) return;
		clearTimeout(timer);
		timer = null;
		state = 'saving';
		try {
			await save();
			state = 'saved';
		} catch {
			state = 'error';
		}
	}

	return {
		get state() {
			return state;
		},
		/** Call on every edit. */
		touch() {
			if (timer !== null) clearTimeout(timer);
			state = 'pending';
			timer = setTimeout(flush, delayMs);
		},
		flush
	};
}
