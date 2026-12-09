import { describe, expect, it } from 'vitest';
import { estimateLabel, formatMinutes, totalEstimate } from './estimates';

describe('formatMinutes', () => {
	it('uses minutes under an hour and hours above', () => {
		expect(formatMinutes(5)).toBe('5 min');
		expect(formatMinutes(60)).toBe('1 h');
		expect(formatMinutes(90)).toBe('1 h 30 min');
		expect(formatMinutes(150)).toBe('2 h 30 min');
	});
});

describe('estimateLabel', () => {
	it('marks the estimate as approximate, and is empty without one', () => {
		expect(estimateLabel(30)).toBe('~30 min');
		expect(estimateLabel(null)).toBeNull();
		expect(estimateLabel(0)).toBeNull();
	});
});

describe('totalEstimate', () => {
	it('adds up the estimates and counts the tasks without one', () => {
		expect(
			totalEstimate([
				{ estimatedMinutes: 30 },
				{ estimatedMinutes: 45 },
				{ estimatedMinutes: null }
			])
		).toEqual({ minutes: 75, unestimated: 1 });
	});
});
