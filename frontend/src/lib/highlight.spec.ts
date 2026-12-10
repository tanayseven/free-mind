import { describe, expect, it } from 'vitest';
import { splitHighlights } from './highlight';

describe('splitHighlights', () => {
	it('separates matched terms', () => {
		expect(splitHighlights('Fix \u0002flaky\u0003 login')).toEqual([
			{ text: 'Fix ', match: false },
			{ text: 'flaky', match: true },
			{ text: ' login', match: false }
		]);
	});

	it('keeps text without markers whole', () => {
		expect(splitHighlights('<b>plain</b>')).toEqual([{ text: '<b>plain</b>', match: false }]);
	});
});
