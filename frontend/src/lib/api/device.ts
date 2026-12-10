import { invoke } from '@tauri-apps/api/core';

/** What the phone app was opened for: the Capture tile, the focus notification, or shared text. */
export interface LaunchAction {
	action: 'capture' | 'focus' | 'share' | null;
	text: string | null;
}

/**
 * Brings Android's native side up to date: reminder alarms, and the
 * priorities widget for `date`. Does nothing on desktop.
 */
export function SyncDevice(date: string): Promise<void> {
	return invoke('sync_device', { date });
}

/** What the app was last opened for, cleared once read. Always empty on desktop. */
export function TakeLaunchAction(): Promise<LaunchAction> {
	return invoke('take_launch_action');
}

/** What Android allows. `null` on desktop. */
export interface AlarmAccess {
	notifications: boolean;
	/** Without it, reminders can arrive a few minutes late. */
	exactAlarms: boolean;
}

export function GetAlarmAccess(): Promise<AlarmAccess | null> {
	return invoke('alarm_access');
}

/** Opens Android's settings for notifications or exact alarms. */
export function OpenAlarmSettings(which: 'notifications' | 'alarms'): Promise<void> {
	return invoke('open_alarm_settings', { which });
}
