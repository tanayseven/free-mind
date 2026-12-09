// Short confirmations with an optional Undo (PRD §7.2: forgiving undo).

export interface Toast {
	id: number;
	message: string;
	undo?: () => Promise<unknown> | void;
	/** Errors stay until dismissed. */
	error?: boolean;
}

const DURATION_MS = 6000;

class Toasts {
	items = $state<Toast[]>([]);
	#next = 1;

	show(message: string, undo?: Toast['undo']) {
		const id = this.#next++;
		this.items = [...this.items.slice(-2), { id, message, undo }];
		setTimeout(() => this.dismiss(id), DURATION_MS);
	}

	error(message: string) {
		const id = this.#next++;
		this.items = [...this.items.slice(-2), { id, message, error: true }];
	}

	dismiss(id: number) {
		this.items = this.items.filter((t) => t.id !== id);
	}
}

export const toasts = new Toasts();

/** Runs an action, showing its error as a toast instead of throwing. */
export async function attempt<T>(action: () => Promise<T>): Promise<T | undefined> {
	try {
		return await action();
	} catch (e) {
		toasts.error(String(e));
		return undefined;
	}
}
