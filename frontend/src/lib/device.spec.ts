import { describe, expect, it } from 'vitest';
import { sharedCapture } from './device';

describe('sharedCapture', () => {
	it('uses the first line as the title and keeps the rest', () => {
		expect(sharedCapture('  Read this\nhttps://example.com/post  ')).toEqual({
			title: 'Read this',
			body: 'https://example.com/post'
		});
	});

	it('has no body for a single short line', () => {
		expect(sharedCapture('https://example.com')).toEqual({
			title: 'https://example.com',
			body: null
		});
	});

	it('shortens a long single line and keeps it whole in the body', () => {
		const long = 'word '.repeat(40).trim();
		const { title, body } = sharedCapture(long);
		expect(title.length).toBeLessThanOrEqual(118);
		expect(title.endsWith('…')).toBe(true);
		expect(body).toBe(long);
	});
});
