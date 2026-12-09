// How long a task is expected to take (FR-02: `estimated_minutes`), in plain
// words. Estimates are rough on purpose: a few quick choices, no timesheet.

/** Quick choices offered for an estimate, in minutes. */
export const ESTIMATES = [5, 15, 30, 60, 120] as const;

/** "5 min", "1 h", "1 h 30 min". */
export function formatMinutes(minutes: number): string {
	const m = Math.max(0, Math.round(minutes));
	if (m < 60) return `${m} min`;
	const h = Math.floor(m / 60);
	const rest = m % 60;
	return rest ? `${h} h ${rest} min` : `${h} h`;
}

/** The estimate as shown on a task: "~30 min". */
export function estimateLabel(minutes: number | null | undefined): string | null {
	return minutes && minutes > 0 ? `~${formatMinutes(minutes)}` : null;
}

/** Total of the estimates given, and how many tasks had none. */
export function totalEstimate(tasks: { estimatedMinutes: number | null }[]): {
	minutes: number;
	unestimated: number;
} {
	let minutes = 0;
	let unestimated = 0;
	for (const t of tasks) {
		if (t.estimatedMinutes && t.estimatedMinutes > 0) minutes += t.estimatedMinutes;
		else unestimated++;
	}
	return { minutes, unestimated };
}
