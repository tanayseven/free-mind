// PRD §14.4, a low-energy day, against an in-memory backend.
import { page } from 'vitest/browser';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { db, reset } from '#lib/testing/fake-api.ts';
import { addDays, localToday } from '#lib/dates.ts';
import { focus } from '#lib/focus.svelte.ts';
import { dayPlan } from '#lib/plan.svelte.ts';
import DayPlanner from './DayPlanner.svelte';
import FocusSetup from '#lib/components/focus/FocusSetup.svelte';

vi.mock('#lib/api/index.ts', async (original) => ({
	...(await original<object>()),
	...(await import('#lib/testing/fake-api.ts'))
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

beforeEach(async () => {
	reset([
		{ title: 'Write the quarterly report', estimatedMinutes: 120, priority: 'high' },
		{ title: 'Reply to Sam', estimatedMinutes: 10 },
		{ title: 'Tidy notes', nextAction: 'Open the notes folder' },
		{ title: 'Unfinished from yesterday', estimatedMinutes: 5 }
	]);
	db.carried = { fromDate: addDays(localToday(), -1), tasks: [db.tasks[3]] };
	focus.session = null;
	focus.ended = null;
	await dayPlan.load();
});

describe('14.4 Low-energy day', () => {
	it('narrows the plan to small steps, allows a short session, and judges nothing', async () => {
		const planner = await render(DayPlanner, { ondone: () => {} });

		// 1. Choosing an energy level is optional; pick low.
		await page.getByRole('radio', { name: 'Low' }).click();
		await expect.element(page.getByText('Keeping things small today.')).toBeVisible();

		// 2. Only small steps are suggested.
		const suggestions = page.getByRole('list').nth(1);
		await expect.element(suggestions.getByText('Reply to Sam')).toBeVisible();
		await expect.element(suggestions.getByText('Tidy notes')).toBeVisible();
		await expect.element(page.getByText('Write the quarterly report')).not.toBeInTheDocument();
		await expect.element(page.getByText(/one or two small things/)).toBeVisible();

		// Yesterday's unfinished priority is offered again, plainly.
		await expect.element(page.getByText('From yesterday', { exact: true })).toBeVisible();

		await page.getByRole('button', { name: 'Add Reply to Sam to today' }).click();
		await expect
			.element(page.getByRole('list', { name: "Today's priorities" }).getByText('Reply to Sam'))
			.toBeVisible();

		// 4. No failure language anywhere, for what's left undone.
		expect(document.body.textContent).not.toMatch(/fail|missed|overdue|streak|behind/i);
		await planner.unmount();

		// 3. A short session is the default, on the chosen priority.
		await render(FocusSetup);
		await expect.element(page.getByRole('radio', { name: 'Reply to Sam' })).toBeChecked();
		await expect.element(page.getByRole('radio', { name: '10 min', exact: true })).toBeChecked();
		await page.getByRole('button', { name: 'Start focusing' }).click();
		await vi.waitFor(() => expect(focus.session?.plannedMs).toBe(10 * 60_000));
		expect(focus.session?.taskTitle).toBe('Reply to Sam');
	});

	it('works the same with the energy question skipped', async () => {
		await render(DayPlanner, { ondone: () => {} });
		await expect.element(page.getByText('Write the quarterly report')).toBeVisible();
		await expect.element(page.getByText(/up to three things/)).toBeVisible();
		expect(dayPlan.energy).toBeNull();
	});
});
