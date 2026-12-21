// App-wide distraction-blocking state. Lives outside any page so the tray icon,
// the header and the blocking settings all see the same thing, whichever page
// is open.

import { isMobile } from './platform';
import {
	CheckBlocking,
	ConnectToDaemon,
	InstallAndStartDaemon,
	LoadBlockedWebsites,
	LoadSettings,
	SaveBlockedWebsites,
	SaveSettings,
	StartBlocking,
	StopBlocking,
	type AppStatus,
	type WebsiteEntry
} from '#lib/api/index.ts';
import { collapseWww } from '#lib/domains.ts';

/**
 * - `off`: the user hasn't turned blocking on
 * - `connecting`: checking the helper
 * - `needs-permission`: helper missing or outdated; installing it needs an admin prompt
 * - `installing`: waiting for that prompt
 * - `ready`: helper connected
 */
export type HelperPhase = 'off' | 'connecting' | 'needs-permission' | 'installing' | 'ready';

const POLL_MS = 100;
const SINCE_KEY = 'blockingSince';

function message(error: unknown): string {
	return String(error).replace(/^Error[^:]*:\s*/, '');
}

class Blocking {
	enabled = $state(false);
	phase = $state<HelperPhase>('off');
	/** Last helper problem, shown under the setup prompt. */
	error = $state('');
	isBlocking = $state(false);
	/** Free mode's unblock countdown is running. */
	unblocking = $state(false);
	unblockWaiting = $state(30);
	websites = $state<WebsiteEntry[]>([]);
	/** When the current block started (ms); kept in storage across restarts. */
	since = $state<number | null>(null);
	loaded = $state(false);

	/** The last website save, awaited before blocking so the new list applies. */
	saving: Promise<void> = Promise.resolve();
	#poll: ReturnType<typeof setInterval> | null = null;

	enabledCount = $derived(this.websites.filter((w) => w.enabled).length);

	status: AppStatus = $derived(
		this.phase !== 'ready'
			? 'inactive'
			: this.unblocking
				? 'unblocking'
				: this.isBlocking
					? 'blocked'
					: 'unblocked'
	);

	async load() {
		if (isMobile) {
			this.loaded = true; // no hosts-file blocking on a phone
			return;
		}
		try {
			const settings = await LoadSettings();
			this.enabled = settings.blockingEnabled;
			this.unblockWaiting = settings.unblockWaiting;
			this.websites = collapseWww(await LoadBlockedWebsites());
		} catch (e) {
			console.error('Failed to load blocking settings:', e);
		}
		this.loaded = true;
		if (this.enabled) await this.connect();
	}

	saveWebsites(list: WebsiteEntry[]) {
		// The list isn't loaded on a phone; saving it would delete every site.
		if (isMobile) return;
		this.saving = SaveBlockedWebsites(list).catch((e: unknown) =>
			console.error('Failed to save blocked websites:', e)
		);
	}

	async saveSettings() {
		await SaveSettings({
			unblockWaiting: this.unblockWaiting,
			blockingEnabled: this.enabled
		});
	}

	/** Turning blocking on is the user's go-ahead for the one-time admin prompt. */
	async setEnabled(enabled: boolean) {
		if (!enabled && this.isBlocking) return; // stop first, so the countdown applies
		this.enabled = enabled;
		await this.saveSettings();
		if (!enabled) {
			this.#stopPolling();
			this.phase = 'off';
			this.error = '';
			return;
		}
		if (!(await this.connect())) await this.install();
	}

	async connect(): Promise<boolean> {
		this.phase = 'connecting';
		try {
			await ConnectToDaemon();
		} catch {
			this.phase = 'needs-permission';
			return false;
		}
		this.phase = 'ready';
		this.error = '';
		await this.refresh();
		this.#startPolling();
		return true;
	}

	async install() {
		this.phase = 'installing';
		this.error = '';
		try {
			await InstallAndStartDaemon();
		} catch (e) {
			this.phase = 'needs-permission';
			this.error = 'Setup did not finish: ' + message(e);
			return;
		}
		if (!(await this.connect())) {
			this.error =
				"Setup finished, but Chitta can't reach its helper. Try again, or restart Chitta.";
		}
	}

	async start() {
		try {
			await this.saving;
			await StartBlocking();
			this.isBlocking = true;
			this.#track();
		} catch (e) {
			console.error('Failed to start blocking:', e);
			this.error = "Couldn't start blocking: " + message(e);
		}
	}

	async stop() {
		try {
			await StopBlocking();
		} catch (e) {
			console.error('Failed to stop blocking:', e);
			this.error = "Couldn't stop blocking: " + message(e);
		}
		await this.refresh();
	}

	async refresh() {
		try {
			this.isBlocking = await CheckBlocking();
		} catch (e) {
			console.error('Failed to check blocking:', e);
		}
		this.#track();
	}

	/** Starts or clears the "blocking since" time when the state changes. */
	#track() {
		if (this.isBlocking && this.since === null) {
			const saved = Number(localStorage.getItem(SINCE_KEY));
			this.since = saved > 0 ? saved : Date.now();
			localStorage.setItem(SINCE_KEY, String(this.since));
		} else if (!this.isBlocking && this.since !== null) {
			this.since = null;
			localStorage.removeItem(SINCE_KEY);
		}
	}

	// The tray, or anything else, can change the hosts file, so watch it.
	#startPolling() {
		this.#stopPolling();
		this.#poll = setInterval(() => this.refresh(), POLL_MS);
	}

	#stopPolling() {
		if (this.#poll !== null) clearInterval(this.#poll);
		this.#poll = null;
	}
}

export const blocking = new Blocking();
