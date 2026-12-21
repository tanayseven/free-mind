import { page, userEvent } from 'vitest/browser';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import QuickCapture from './QuickCapture.svelte';

const capture = vi.fn();

vi.mock('#lib/api/index.ts', () => ({
	Capture: (c: unknown) => capture(c)
}));

describe('QuickCapture', () => {
	beforeEach(() => {
		capture.mockReset();
		capture.mockResolvedValue({ id: '1' });
	});

	it('saves a task with two interactions: type, then Enter', async () => {
		await render(QuickCapture, { open: true });
		const input = page.getByRole('textbox', { name: "What's on your mind?" });
		await expect.element(input).toHaveFocus();
		await userEvent.keyboard('Call the dentist{Enter}');
		expect(capture).toHaveBeenCalledWith({ kind: 'task', title: 'Call the dentist', body: null });
	});

	it('keeps the chosen type and does nothing when empty', async () => {
		await render(QuickCapture, { open: true });
		await userEvent.keyboard('{Enter}');
		expect(capture).not.toHaveBeenCalled();
		await page.getByRole('radio', { name: 'Idea' }).click();
		await page.getByRole('textbox', { name: "What's on your mind?" }).fill('Cache the index');
		await userEvent.keyboard('{Enter}');
		expect(capture).toHaveBeenCalledWith({ kind: 'idea', title: 'Cache the index', body: null });
	});

	it('shows the error and keeps the text when saving fails', async () => {
		capture.mockRejectedValue('disk full');
		await render(QuickCapture, { open: true });
		const input = page.getByRole('textbox', { name: "What's on your mind?" });
		await expect.element(input).toHaveFocus();
		await userEvent.keyboard('Keep me{Enter}');
		await expect.element(page.getByRole('alert')).toHaveTextContent('disk full');
		await expect.element(input).toHaveValue('Keep me');
	});
});
