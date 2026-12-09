import { invoke } from '@tauri-apps/api/core';

export interface AppSettings {
	/** Seconds Free mode waits before unblocking. */
	unblockWaiting: number;
	/** Distraction blocking is opt-in. */
	blockingEnabled: boolean;
}

export function LoadSettings(): Promise<AppSettings> {
	return invoke('load_settings');
}

export function SaveSettings(settings: AppSettings): Promise<void> {
	return invoke('save_settings', { settings });
}

/** What Chitta may interrupt with; each can be turned off on its own. */
export interface Preferences {
	notifyFocus: boolean;
	notifyReminders: boolean;
	/** One note around 9:00 listing what's due today. */
	notifyDue: boolean;
	reflectionPrompt: boolean;
	/** Local time, HH:MM, after which the reflection is offered. */
	reflectionAfter: string;
	/** A nudge back to today's open tasks after a stretch with no progress and no focus. */
	nudge: boolean;
	/** How long that stretch is, in minutes. */
	nudgeAfterMinutes: number;
}

export function LoadPreferences(): Promise<Preferences> {
	return invoke('load_preferences');
}

export function SavePreferences(preferences: Preferences): Promise<void> {
	return invoke('save_preferences', { preferences });
}
