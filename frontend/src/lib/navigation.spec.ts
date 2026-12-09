import { describe, expect, it } from 'vitest';
import { createChordHandler, isActive, withQuery } from './navigation';

const key = (k: string, extra: Partial<KeyboardEvent> = {}) => ({
	key: k,
	metaKey: false,
	ctrlKey: false,
	altKey: false,
	target: null,
	...extra
});

describe('createChordHandler', () => {
	it('opens the destination for g then its key', () => {
		const handle = createChordHandler(() => 0);
		expect(handle(key('g'))).toBeNull();
		expect(handle(key('t'))).toBe('/tasks');
	});

	it('ignores a key without g first', () => {
		const handle = createChordHandler(() => 0);
		expect(handle(key('t'))).toBeNull();
	});

	it('ignores a second key that comes too late', () => {
		let time = 0;
		const handle = createChordHandler(() => time);
		handle(key('g'));
		time = 5000;
		expect(handle(key('t'))).toBeNull();
	});

	it('ignores chords with modifier keys', () => {
		const handle = createChordHandler(() => 0);
		handle(key('g'));
		expect(handle(key('s', { metaKey: true }))).toBeNull();
	});

	it('ignores keys typed into a text field', () => {
		const handle = createChordHandler(() => 0);
		const input = { tagName: 'INPUT' } as unknown as EventTarget;
		handle(key('g', { target: input }));
		expect(handle(key('s', { target: input }))).toBeNull();
	});
});

describe('isActive', () => {
	it('matches Home only on the root', () => {
		expect(isActive('/', '/')).toBe(true);
		expect(isActive('/', '/tasks')).toBe(false);
	});

	it('matches a section and its sub-pages', () => {
		expect(isActive('/settings', '/settings/blocking')).toBe(true);
		expect(isActive('/settings', '/settingsx')).toBe(false);
	});
});

describe('withQuery', () => {
	it('adds non-null parameters', () => {
		expect(withQuery('/tasks', { view: 'today', task: null })).toBe('/tasks?view=today');
		expect(withQuery('/tasks', {})).toBe('/tasks');
	});
});
