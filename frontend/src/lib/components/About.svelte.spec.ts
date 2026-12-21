import { page, userEvent } from 'vitest/browser';
import { describe, expect, it, vi, beforeEach } from 'vitest';
import { render } from 'vitest-browser-svelte';
import About from './About.svelte';

const mockBrowserOpenURL = vi.fn();

vi.mock('#lib/api/index.ts', () => ({
	BrowserOpenURL: (url: string) => mockBrowserOpenURL(url)
}));

describe('About.svelte', () => {
	beforeEach(() => {
		mockBrowserOpenURL.mockClear();
	});

	describe('Tooltip for ❤️', () => {
		it('shows "love" tooltip on hover', async () => {
			await render(About);
			const trigger = page.getByText('❤️');
			await userEvent.hover(trigger.element());
			await expect.element(page.getByText('love')).toBeVisible();
		});
	});

	describe('Tooltip for 😓', () => {
		it('shows "sweat" tooltip on hover', async () => {
			await render(About);
			const trigger = page.getByText('😓');
			await userEvent.hover(trigger.element());
			await expect.element(page.getByText('sweat')).toBeVisible();
		});
	});

	describe('Link for "Tanay PrabhuDesai"', () => {
		it('calls BrowserOpenURL with https://tanay.tech when clicked', async () => {
			await render(About);
			const button = page.getByRole('button', { name: 'Tanay PrabhuDesai' });
			await button.click();
			expect(mockBrowserOpenURL).toHaveBeenCalledWith('https://tanay.tech');
		});
	});

	describe('Link for "Chitta"', () => {
		it('calls BrowserOpenURL with https://chitta.tanay.tech when clicked', async () => {
			await render(About);
			const button = page.getByRole('button', { name: 'Chitta' });
			await button.click();
			expect(mockBrowserOpenURL).toHaveBeenCalledWith('https://chitta.tanay.tech');
		});
	});
});
