import { invoke } from '@tauri-apps/api/core';

/** One row per site; `www.` variants are added by the backend when blocking. */
export interface WebsiteEntry {
	id: string;
	domain: string;
	category: string;
	enabled: boolean;
}

/** Rejects when the blocking helper is missing, outdated or unreachable. */
export function ConnectToDaemon(): Promise<void> {
	return invoke('connect_to_daemon');
}

/** Whether the hosts file currently holds Chitta's block. Cheap; safe to poll. */
export function CheckBlocking(): Promise<boolean> {
	return invoke('check_blocking');
}

export function CheckDaemonInstalled(): Promise<boolean> {
	return invoke('check_daemon_installed');
}

/** One-time install behind an admin prompt; resolves once the helper answers. */
export function InstallAndStartDaemon(): Promise<void> {
	return invoke('install_and_start_daemon');
}

/** Blocks the enabled sites in the saved website list. */
export function StartBlocking(): Promise<void> {
	return invoke('start_blocking');
}

export function StopBlocking(): Promise<void> {
	return invoke('stop_blocking');
}

export function LoadBlockedWebsites(): Promise<WebsiteEntry[]> {
	return invoke('load_blocked_websites');
}

export function SaveBlockedWebsites(websites: WebsiteEntry[]): Promise<void> {
	return invoke('save_blocked_websites', { websites });
}
