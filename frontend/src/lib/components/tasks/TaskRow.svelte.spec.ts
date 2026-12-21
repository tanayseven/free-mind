import { page } from 'vitest/browser';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import type { Task } from '#lib/api/index.ts';
import TaskRow from './TaskRow.svelte';

const base: Task = {
	id: 't1',
	title: 'Fix flaky test',
	description: null,
	status: 'todo',
	priority: null,
	projectId: null,
	nextAction: 'Re-run with tracing',
	estimatedMinutes: null,
	energyLevel: null,
	interestLevel: null,
	dueDate: '2026-12-01',
	deferredUntil: null,
	completedAt: null,
	archivedAt: null,
	createdAt: '',
	updatedAt: ''
};

describe('TaskRow', () => {
	it('shows the next action and a calm past-due label', async () => {
		await render(TaskRow, { task: base, today: '2026-12-09', onopen: vi.fn(), ontoggle: vi.fn() });
		await expect.element(page.getByText('Re-run with tracing')).toBeInTheDocument();
		const due = page.getByText(/^Was due/);
		await expect.element(due).toHaveClass('text-attention');
	});

	it('toggles and opens through separate controls', async () => {
		const ontoggle = vi.fn();
		const onopen = vi.fn();
		await render(TaskRow, { task: base, today: '2026-12-09', onopen, ontoggle });
		await page.getByRole('checkbox').click();
		expect(ontoggle).toHaveBeenCalledOnce();
		expect(onopen).not.toHaveBeenCalled();
		await page.getByText('Fix flaky test').click();
		expect(onopen).toHaveBeenCalledOnce();
	});

	it('hides the next action and due date once done', async () => {
		await render(TaskRow, {
			task: { ...base, status: 'done' },
			today: '2026-12-09',
			onopen: vi.fn(),
			ontoggle: vi.fn()
		});
		await expect.element(page.getByText('Re-run with tracing')).not.toBeInTheDocument();
		await expect.element(page.getByRole('checkbox')).toHaveAttribute('aria-checked', 'true');
	});
});
