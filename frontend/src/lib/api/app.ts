import { invoke } from '@tauri-apps/api/core';
import { openUrl } from '@tauri-apps/plugin-opener';

export type AppStatus = 'inactive' | 'blocked' | 'unblocking' | 'unblocked';

export interface EnvironmentInfo {
	platform: string;
	arch: string;
}

export function Environment(): Promise<EnvironmentInfo> {
	return invoke('environment');
}

export function BrowserOpenURL(url: string): Promise<void> {
	return openUrl(url);
}
