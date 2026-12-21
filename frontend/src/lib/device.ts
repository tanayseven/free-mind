// The phone's native side (Android): keeping its alarms and widget current,
// and acting on what the app was opened for.

import { Capture, SyncDevice, TakeLaunchAction } from '#lib/api/index.ts';
import { localToday } from '#lib/dates.ts';

/** Splits shared text into an inbox title (its first line) and the rest. */
export function sharedCapture(text: string): { title: string; body: string | null } {
	const trimmed = text.trim();
	const newline = trimmed.indexOf('\n');
	const first = newline === -1 ? trimmed : trimmed.slice(0, newline).trim();
	const rest = newline === -1 ? '' : trimmed.slice(newline + 1).trim();
	if (first.length <= 120) return { title: first, body: rest || null };
	// One long line: a short title, with the whole text kept as the body.
	return { title: `${first.slice(0, 117).trimEnd()}…`, body: trimmed };
}

let timer: ReturnType<typeof setTimeout> | undefined;

/** Syncs shortly after a burst of changes. */
export function syncSoon(delayMs = 400) {
	clearTimeout(timer);
	timer = setTimeout(() => {
		SyncDevice(localToday()).catch((e: unknown) => console.error("Couldn't sync the phone:", e));
	}, delayMs);
}

export interface LaunchHandlers {
	capture: () => void;
	focus: () => void;
	shared: () => void;
}

/** Acts on what the app was opened for, if anything. */
export async function handleLaunch(on: LaunchHandlers) {
	const launch = await TakeLaunchAction();
	if (launch.action === 'capture') on.capture();
	else if (launch.action === 'focus') on.focus();
	else if (launch.action === 'share' && launch.text?.trim()) {
		await Capture({ kind: 'task', ...sharedCapture(launch.text) });
		on.shared();
	}
}
