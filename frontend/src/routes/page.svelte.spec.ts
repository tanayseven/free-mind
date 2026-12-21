import { page } from 'vitest/browser';
import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import Page from './+page.svelte';

describe('/+page.svelte', () => {
	it('renders the Home heading', async () => {
		await render(Page);

		await expect.element(page.getByRole('heading', { name: 'Home' })).toBeInTheDocument();
	});
});
