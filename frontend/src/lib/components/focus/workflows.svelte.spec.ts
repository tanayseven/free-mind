// PRD §14.1–14.3, the focus workflows, against an in-memory backend.
import { page, userEvent } from 'vitest/browser';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { db, reset } from '#lib/testing/fake-api.ts';
import { focus } from '#lib/focus.svelte.ts';
import FocusSetup from './FocusSetup.svelte';
import FocusSession from './FocusSession.svelte';
import ResumeCard from './ResumeCard.svelte';
import WrapUp from './WrapUp.svelte';
import { GetResumeCard } from '#lib/api/index.ts';

// Every binding exists; the ones these workflows use are faked.
vi.mock('#lib/api/index.ts', async (original) => ({
	...(await original<object>()),
	...(await import('#lib/testing/fake-api.ts'))
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

beforeEach(() => {
	reset([
		{ title: 'Write report', nextAction: 'Outline section 2' },
		{ title: 'Water the plants' }
	]);
	focus.session = null;
	focus.ended = null;
});

async function startOnFirstTask() {
	const setup = await render(FocusSetup);
	const report = page.getByRole('radio', { name: /Write report/ });
	await expect.element(report).toBeChecked();
	await page.getByRole('button', { name: 'Start focusing' }).click();
	await vi.waitFor(() => expect(focus.session).not.toBeNull());
	await setup.unmount();
	// The page passes the store's session, which pausing replaces.
	return render(FocusSession, { session: focus.session! });
}

describe('14.1 Task initiation', () => {
	it('starts on a task with its next action in two clicks, and shows only that task', async () => {
		await startOnFirstTask();

		expect(focus.session?.taskTitle).toBe('Write report');
		expect(focus.session?.plannedMs).toBe(25 * 60_000); // the default length
		await expect.element(page.getByRole('heading', { name: 'Write report' })).toBeVisible();
		await expect.element(page.getByText('Outline section 2')).toBeVisible();
		await expect.element(page.getByRole('timer')).toBeVisible();
		await expect.element(page.getByText('Water the plants')).not.toBeInTheDocument();
		for (const name of ['Pause', 'Stop', 'Done']) {
			await expect.element(page.getByRole('button', { name })).toBeVisible();
		}
	});

	it('can focus on something that is not a task yet, open-ended', async () => {
		await render(FocusSetup);
		await page.getByRole('textbox', { name: 'Something else to focus on' }).fill('Clear email');
		await page.getByRole('radio', { name: 'Open-ended' }).click();
		await page.getByRole('button', { name: 'Start focusing' }).click();
		await vi.waitFor(() => expect(focus.session?.objective).toBe('Clear email'));
		expect(focus.session?.taskId).toBeNull();
		expect(focus.session?.plannedMs).toBeNull();
	});
});

describe('Choosing what to focus on', () => {
	it('offers tasks beyond today behind "Choose another task"', async () => {
		reset([{ title: 'Write report' }, { title: 'Plan the trip', deferredUntil: '2999-01-01' }]);
		await render(FocusSetup);
		await expect.element(page.getByRole('radio', { name: /Write report/ })).toBeChecked();
		await expect.element(page.getByText('Plan the trip')).not.toBeInTheDocument();
		await page.getByRole('button', { name: 'Choose another task (1)' }).click();
		await page.getByRole('radio', { name: /Plan the trip/ }).click();
		await page.getByRole('button', { name: 'Start focusing' }).click();
		await vi.waitFor(() => expect(focus.session?.taskTitle).toBe('Plan the trip'));
	});

	it("starts with a session as long as the task's estimate", async () => {
		reset([
			{ title: 'Write report', estimatedMinutes: 50 },
			{ title: 'Tidy desk', estimatedMinutes: 40 }
		]);
		await render(FocusSetup);
		await expect.element(page.getByText('~50 min estimated')).toBeVisible();
		await expect.element(page.getByRole('radio', { name: '50 min', exact: true })).toBeChecked();
		await page.getByRole('radio', { name: /Tidy desk/ }).click();
		await expect.element(page.getByRole('radio', { name: 'Custom' })).toBeChecked();
		await expect.element(page.getByRole('spinbutton')).toHaveValue(40);
		// A length picked by hand stays, whatever task is chosen next.
		await page.getByRole('radio', { name: '10 min', exact: true }).click();
		await page.getByRole('radio', { name: /Write report/ }).click();
		await expect.element(page.getByRole('radio', { name: '10 min', exact: true })).toBeChecked();
	});

	it('lists every open task when nothing is on for today', async () => {
		reset([{ title: 'Plan the trip', deferredUntil: '2999-01-01' }]);
		await render(FocusSetup);
		await expect.element(page.getByRole('radio', { name: /Plan the trip/ })).toBeVisible();
		await expect
			.element(page.getByRole('button', { name: /Choose another task/ }))
			.not.toBeInTheDocument();
	});
});

describe('14.2 Unexpected interruption', () => {
	it('saves progress, blockers and next action on pause, and shows them on the resume card', async () => {
		await startOnFirstTask();
		await page.getByRole('button', { name: 'Pause' }).click();
		await expect.element(page.getByText('Paused')).toBeVisible();

		const form = page.getByRole('form', { name: /Note where you are/ });
		await expect.element(form.getByLabelText('Next action')).toHaveValue('Outline section 2');
		await form.getByLabelText('Progress').fill('Drafted the intro');
		await form.getByRole('button', { name: /Add questions/ }).click();
		await form.getByLabelText('Blockers').fill('Need Q3 numbers from finance');
		await form.getByLabelText('Next action').fill('Ask finance for Q3 numbers');
		await form.getByRole('button', { name: 'Save' }).click();
		await expect.element(form).not.toBeInTheDocument();

		// Later: open the task's resume card.
		const card = await GetResumeCard(db.tasks[0].id);
		await render(ResumeCard, { card: card! });
		await expect.element(page.getByText('Ask finance for Q3 numbers')).toBeVisible();
		await expect.element(page.getByText('Drafted the intro')).toBeVisible();
		await expect.element(page.getByText('Need Q3 numbers from finance')).toBeVisible();
		expect(db.tasks[0].nextAction).toBe('Ask finance for Q3 numbers');
	});

	it('asks where the user left off after stopping, pre-filled from last time', async () => {
		await startOnFirstTask();
		await page.getByRole('button', { name: 'Stop' }).click();
		await vi.waitFor(() => expect(focus.ended?.endReason).toBe('stopped'));

		await render(WrapUp, { session: focus.ended! });
		const form = page.getByRole('form', { name: 'Where did you leave off?' });
		await expect.element(form.getByLabelText('Next action')).toHaveValue('Outline section 2');
		await form.getByLabelText('Progress').fill('Got halfway');
		await form.getByRole('button', { name: 'Save and finish' }).click();
		await vi.waitFor(() => expect(focus.ended).toBeNull());
		expect(db.contexts[0].progress).toBe('Got halfway');
	});
});

describe('14.3 Distraction capture', () => {
	it('parks a thought without leaving the session, then reviews it at the end', async () => {
		await startOnFirstTask();
		const catcher = page.getByRole('textbox', { name: /Stray thought/ });

		await userEvent.keyboard('d');
		await expect.element(catcher).toHaveFocus();
		await userEvent.keyboard('Book the dentist{Enter}');
		await expect.element(catcher).not.toHaveFocus();
		await expect.element(page.getByText(/Parked/)).toBeVisible();
		expect(focus.session?.status).toBe('running');
		expect(db.distractions.map((d) => d.text)).toEqual(['Book the dentist']);

		await page.getByRole('button', { name: 'Done' }).click();
		await vi.waitFor(() => expect(focus.ended).not.toBeNull());
		await render(WrapUp, { session: focus.ended! });
		await expect.element(page.getByText('Book the dentist')).toBeVisible();
		await page.getByRole('button', { name: 'To inbox' }).click();
		await expect.element(page.getByText('In your inbox')).toBeVisible();
		expect(db.inbox).toEqual(['Book the dentist']);
	});
});
