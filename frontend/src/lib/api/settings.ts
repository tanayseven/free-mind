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
