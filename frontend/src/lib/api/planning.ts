import { invoke } from '@tauri-apps/api/core';
import type { Task } from './tasks';

export type Energy = 'low' | 'medium' | 'high';

export interface PlanItem {
	task: Task;
	/** The day it was first picked, when carried over. */
	carriedFromDate: string | null;
}

export interface Plan {
	id: string;
	/** Local date, YYYY-MM-DD. */
	localDate: string;
	planningNote: string | null;
	reflection: string | null;
	energy: Energy | null;
	reflectionDismissedAt: string | null;
	items: PlanItem[];
}

export type SuggestionReason =
	| 'pastDue'
	| 'dueToday'
	| 'dueSoon'
	| 'started'
	| 'highPriority'
	| 'activeProject'
	| 'small'
	| 'interesting';

export interface Suggestion {
	task: Task;
	reasons: SuggestionReason[];
}

export interface CarryOver {
	fromDate: string;
	tasks: Task[];
}

export interface Reminder {
	id: string;
	taskId: string | null;
	title: string;
	/** UTC, RFC 3339. */
	fireAt: string;
	deliveredAt: string | null;
}

/** The most priorities a day holds (the Rust limit). */
export const MAX_PRIORITIES = 5;

export function GetPlan(date: string): Promise<Plan | null> {
	return invoke('get_plan', { date });
}

export function SetPlanEnergy(date: string, energy: Energy | null): Promise<Plan> {
	return invoke('set_plan_energy', { date, energy });
}

export function SetPlanNote(date: string, note: string): Promise<Plan> {
	return invoke('set_plan_note', { date, note });
}

export function SetReflection(date: string, text: string): Promise<Plan> {
	return invoke('set_reflection', { date, text });
}

export function DismissReflection(date: string): Promise<Plan> {
	return invoke('dismiss_reflection', { date });
}

export function AddPriority(
	date: string,
	taskId: string,
	carriedFrom: string | null = null
): Promise<Plan> {
	return invoke('add_priority', { date, taskId, carriedFrom });
}

export function RemovePriority(date: string, taskId: string): Promise<Plan> {
	return invoke('remove_priority', { date, taskId });
}

export function ReorderPriorities(date: string, taskIds: string[]): Promise<Plan> {
	return invoke('reorder_priorities', { date, taskIds });
}

export function CarryOver(date: string): Promise<CarryOver | null> {
	return invoke('carry_over', { date });
}

export function SuggestTasks(
	date: string,
	energy: Energy | null,
	limit: number
): Promise<Suggestion[]> {
	return invoke('suggest_tasks', { date, energy, limit });
}

/** `fireAt` is any RFC 3339 time; the title defaults to the task's. */
export function CreateReminder(
	taskId: string,
	fireAt: string,
	title: string | null = null
): Promise<Reminder> {
	return invoke('create_reminder', { taskId, fireAt, title });
}

export function TaskReminders(taskId: string): Promise<Reminder[]> {
	return invoke('task_reminders', { taskId });
}

export function DeleteReminder(id: string): Promise<void> {
	return invoke('delete_reminder', { id });
}
