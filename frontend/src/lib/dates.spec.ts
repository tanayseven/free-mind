import { describe, expect, it } from 'vitest';
import { addDays, dueLabel, localToday, toLocalDate } from './dates';

describe('local dates', () => {
	it('uses the local calendar day, not UTC', () => {
		expect(toLocalDate(new Date(2026, 0, 5, 23, 59))).toBe('2026-01-05');
		expect(localToday(new Date(2026, 11, 31, 0, 1))).toBe('2026-12-31');
	});

	it('adds days across month and year ends', () => {
		expect(addDays('2026-12-31', 1)).toBe('2027-01-01');
		expect(addDays('2026-03-01', -1)).toBe('2026-02-28');
	});
});

describe('dueLabel', () => {
	const today = '2026-12-09';

	it('names nearby days', () => {
		expect(dueLabel(today, today)).toEqual({ text: 'Due today', past: false });
		expect(dueLabel('2026-12-10', today)).toEqual({ text: 'Due tomorrow', past: false });
		expect(dueLabel('2026-12-08', today)).toEqual({ text: 'Was due yesterday', past: true });
	});

	it('marks past dates without failure words', () => {
		const label = dueLabel('2026-11-01', today);
		expect(label.past).toBe(true);
		expect(label.text).toMatch(/^Was due /);
		expect(label.text).not.toMatch(/overdue|late|missed|failed/i);
	});
});
