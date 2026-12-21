// Plain-language helpers for daily planning. No streaks, no scores, no
// "missed": just what's useful to know (PRD §7.2).

import type { SuggestionReason, Task } from '#lib/api/index.ts';
import { daysBetween, dueLabel, parseLocalDate } from './dates';

/** Why a task is suggested, in words. */
export function reasonText(reason: SuggestionReason, task: Task, today: string): string {
	switch (reason) {
		case 'pastDue':
		case 'dueToday':
		case 'dueSoon':
			return task.dueDate ? dueLabel(task.dueDate, today).text : 'Due soon';
		case 'started':
			return 'Already started';
		case 'highPriority':
			return 'High priority';
		case 'activeProject':
			return 'Project in motion';
		case 'small':
			return 'Small step';
		case 'interesting':
			return 'You find it interesting';
	}
}

/** "From yesterday", "From Monday", "From 2 Dec": where a priority came from. */
export function carriedLabel(from: string, today: string): string {
	const diff = daysBetween(from, today);
	if (diff === 1) return 'From yesterday';
	const d = parseLocalDate(from);
	if (diff > 1 && diff < 7) return `From ${d.toLocaleDateString(undefined, { weekday: 'long' })}`;
	return `From ${d.toLocaleDateString(undefined, { day: 'numeric', month: 'short' })}`;
}

/** Whether `now` (local) is at or after `HH:MM`. */
export function isAfter(time: string, now = new Date()): boolean {
	const [h, m] = time.split(':').map(Number);
	return now.getHours() * 60 + now.getMinutes() >= h * 60 + m;
}

/** Moves `id` one place up (-1) or down (+1); unchanged at the ends. */
export function move(ids: string[], id: string, by: -1 | 1): string[] {
	const from = ids.indexOf(id);
	const to = from + by;
	if (from < 0 || to < 0 || to >= ids.length) return ids;
	const next = [...ids];
	[next[from], next[to]] = [next[to], next[from]];
	return next;
}

/** Puts `id` where `target` is, for drag and drop. */
export function moveTo(ids: string[], id: string, target: string): string[] {
	if (id === target) return ids;
	const rest = ids.filter((x) => x !== id);
	const at = rest.indexOf(target);
	if (at < 0) return ids;
	const before = ids.indexOf(id) > ids.indexOf(target);
	rest.splice(before ? at : at + 1, 0, id);
	return rest;
}
