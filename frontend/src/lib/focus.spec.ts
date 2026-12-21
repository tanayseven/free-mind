import { describe, expect, it } from 'vitest';
import type { Session } from '#lib/api/index.ts';
import { elapsedAt, remainingAt, sessionLabel } from './focus';

const MIN = 60_000;
const T0 = Date.parse('2026-12-09T10:00:00.000Z');

function session(overrides: Partial<Session> = {}): Session {
	return {
		id: 's1',
		taskId: 't1',
		taskTitle: 'Write report',
		nextAction: null,
		objective: null,
		status: 'running',
		plannedMs: 25 * MIN,
		startedAt: new Date(T0).toISOString(),
		endedAt: null,
		accumulatedMs: 0,
		lastResumedAt: new Date(T0).toISOString(),
		endReason: null,
		blockSites: false,
		elapsedMs: 0,
		...overrides
	};
}

describe('session timing', () => {
	it('counts running time from the last resume', () => {
		const s = session({ accumulatedMs: 5 * MIN });
		expect(elapsedAt(s, T0 + 10 * MIN)).toBe(15 * MIN);
		expect(remainingAt(s, T0 + 10 * MIN)).toBe(10 * MIN);
	});

	it('stops counting while paused', () => {
		const s = session({ status: 'paused', lastResumedAt: null, accumulatedMs: 7 * MIN });
		expect(elapsedAt(s, T0 + 60 * MIN)).toBe(7 * MIN);
	});

	it('goes negative after the planned time and is null when open-ended', () => {
		expect(remainingAt(session(), T0 + 27 * MIN)).toBe(-2 * MIN);
		expect(remainingAt(session({ plannedMs: null }), T0)).toBeNull();
	});

	it('ignores a clock that went backwards', () => {
		expect(elapsedAt(session(), T0 - MIN)).toBe(0);
	});

	it('is labelled by its task, else its objective', () => {
		expect(sessionLabel(session())).toBe('Write report');
		expect(sessionLabel(session({ taskTitle: null, objective: 'Inbox zero' }))).toBe('Inbox zero');
	});
});
