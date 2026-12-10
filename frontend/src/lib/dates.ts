// Local calendar dates as 'YYYY-MM-DD', the format due, defer and journal dates
// are stored in. Built from local date parts, not toISOString (which is UTC).

const pad = (n: number) => String(n).padStart(2, '0');

export function toLocalDate(d: Date): string {
	return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

export function localToday(now = new Date()): string {
	return toLocalDate(now);
}

/** Parses 'YYYY-MM-DD' as local midnight. */
export function parseLocalDate(date: string): Date {
	const [y, m, d] = date.split('-').map(Number);
	return new Date(y, m - 1, d);
}

export function addDays(date: string, days: number): string {
	const d = parseLocalDate(date);
	d.setDate(d.getDate() + days);
	return toLocalDate(d);
}

export function daysBetween(from: string, to: string): number {
	return Math.round((parseLocalDate(to).getTime() - parseLocalDate(from).getTime()) / 86_400_000);
}

/**
 * Plain-language due label. Past dates read "was due …" and are flagged for
 * the calm `attention` colour, never as failures.
 */
export function dueLabel(due: string, today: string): { text: string; past: boolean } {
	const diff = daysBetween(today, due);
	const weekday = parseLocalDate(due).toLocaleDateString(undefined, { weekday: 'long' });
	const short = parseLocalDate(due).toLocaleDateString(undefined, {
		day: 'numeric',
		month: 'short'
	});
	if (diff === 0) return { text: 'Due today', past: false };
	if (diff === 1) return { text: 'Due tomorrow', past: false };
	if (diff === -1) return { text: 'Was due yesterday', past: true };
	if (diff > 1 && diff < 7) return { text: `Due ${weekday}`, past: false };
	if (diff < -1 && diff > -7) return { text: `Was due ${weekday}`, past: true };
	return diff > 0
		? { text: `Due ${short}`, past: false }
		: { text: `Was due ${short}`, past: true };
}

/** "Tuesday 9 December" for headings. */
export function longDate(date: string): string {
	return parseLocalDate(date).toLocaleDateString(undefined, {
		weekday: 'long',
		day: 'numeric',
		month: 'long'
	});
}
