import { describe, expect, it } from 'vitest';
import { formatElapsed } from './format';

describe('formatElapsed', () => {
	it('rounds down to whole minutes and hours', () => {
		expect(formatElapsed(30_000)).toBe('just now');
		expect(formatElapsed(12 * 60_000)).toBe('for 12 min');
		expect(formatElapsed(65 * 60_000)).toBe('for 1 h 5 min');
	});
});
