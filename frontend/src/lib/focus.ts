// Session timing, worked out from the session's timestamps the same way the
// Rust state machine does, so the face can tick every second without asking.

import type { Session } from '#lib/api/index.ts';

/** Focused time at `now` (ms since the epoch). */
export function elapsedAt(session: Session, now: number): number {
	if (session.status !== 'running' || !session.lastResumedAt) return session.accumulatedMs;
	return session.accumulatedMs + Math.max(0, now - Date.parse(session.lastResumedAt));
}

/** Time left at `now`, negative once over; null when open-ended. */
export function remainingAt(session: Session, now: number): number | null {
	return session.plannedMs === null ? null : session.plannedMs - elapsedAt(session, now);
}

/** What the session is about: its task, else its objective. */
export function sessionLabel(session: Session): string {
	return session.taskTitle ?? session.objective ?? 'Focus session';
}

/** Session lengths offered on the Focus page (FR-04.3); null is open-ended. */
export const PRESETS: { label: string; minutes: number | null; hint?: string }[] = [
	{ label: '10 min', minutes: 10, hint: 'A gentle start' },
	{ label: '25 min', minutes: 25, hint: 'Pomodoro' },
	{ label: '50 min', minutes: 50 },
	{ label: '90 min', minutes: 90, hint: 'Deep work' },
	{ label: 'Open-ended', minutes: null }
];
