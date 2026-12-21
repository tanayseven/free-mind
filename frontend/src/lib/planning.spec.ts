import { describe, expect, it } from 'vitest';
import type { Task } from '#lib/api/index.ts';
import { carriedLabel, isAfter, move, moveTo, reasonText } from './planning';

const task = (dueDate: string | null) => ({ dueDate }) as Task;

describe('reasonText', () => {
	it('words due dates gently', () => {
		expect(reasonText('dueToday', task('2026-12-09'), '2026-12-09')).toBe('Due today');
		expect(reasonText('pastDue', task('2026-12-08'), '2026-12-09')).toBe('Was due yesterday');
		expect(reasonText('small', task(null), '2026-12-09')).toBe('Small step');
	});
});

describe('carriedLabel', () => {
	it('says where a priority came from, without judgement', () => {
		expect(carriedLabel('2026-12-08', '2026-12-09')).toBe('From yesterday');
		expect(carriedLabel('2026-12-07', '2026-12-09')).toMatch(/^From \w+day$/);
		expect(carriedLabel('2026-11-20', '2026-12-09')).toMatch(/^From /);
	});
});

describe('isAfter', () => {
	it('compares local clock times', () => {
		expect(isAfter('17:00', new Date(2026, 11, 9, 17, 0))).toBe(true);
		expect(isAfter('17:00', new Date(2026, 11, 9, 16, 59))).toBe(false);
	});
});

describe('ordering', () => {
	it('moves one place and stops at the ends', () => {
		expect(move(['a', 'b', 'c'], 'c', -1)).toEqual(['a', 'c', 'b']);
		expect(move(['a', 'b', 'c'], 'a', -1)).toEqual(['a', 'b', 'c']);
	});

	it('drops onto another item in either direction', () => {
		expect(moveTo(['a', 'b', 'c'], 'a', 'c')).toEqual(['b', 'c', 'a']);
		expect(moveTo(['a', 'b', 'c'], 'c', 'a')).toEqual(['c', 'a', 'b']);
		expect(moveTo(['a', 'b', 'c'], 'b', 'b')).toEqual(['a', 'b', 'c']);
	});
});
