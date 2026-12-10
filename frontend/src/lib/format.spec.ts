import { describe, expect, it } from 'vitest';
import { formatClock, formatDuration, formatElapsed, timeAgo } from './format';

describe('formatElapsed', () => {
	it('rounds down to whole minutes and hours', () => {
		expect(formatElapsed(30_000)).toBe('just now');
		expect(formatElapsed(12 * 60_000)).toBe('for 12 min');
		expect(formatElapsed(65 * 60_000)).toBe('for 1 h 5 min');
	});
});

describe('formatDuration', () => {
	it('drops zero minutes after whole hours', () => {
		expect(formatDuration(20_000)).toBe('less than a minute');
		expect(formatDuration(25 * 60_000)).toBe('25 min');
		expect(formatDuration(60 * 60_000)).toBe('1 h');
		expect(formatDuration(95 * 60_000)).toBe('1 h 35 min');
	});
});

describe('formatClock', () => {
	it('shows minutes and seconds, with hours when needed', () => {
		expect(formatClock(25 * 60_000)).toBe('25:00');
		expect(formatClock(245_900)).toBe('4:05');
		expect(formatClock(3_723_000)).toBe('1:02:03');
		expect(formatClock(-5000)).toBe('0:00');
	});
});

describe('timeAgo', () => {
	const now = Date.parse('2026-12-09T12:00:00Z');
	it('says how long ago in plain words', () => {
		expect(timeAgo('2026-12-09T11:59:30Z', now)).toBe('just now');
		expect(timeAgo('2026-12-09T11:55:00Z', now)).toBe('5 min ago');
		expect(timeAgo('2026-12-09T09:00:00Z', now)).toBe('3 h ago');
		expect(timeAgo('2026-12-08T10:00:00Z', now)).toBe('yesterday');
		expect(timeAgo('2026-12-05T10:00:00Z', now)).toBe('4 days ago');
	});
});
