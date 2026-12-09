import { invoke } from '@tauri-apps/api/core';

export type TaskStatus = 'todo' | 'doing' | 'waiting' | 'done';
export type Level = 'low' | 'medium' | 'high';
export type TaskView = 'today' | 'upcoming' | 'backlog' | 'done' | 'archived';

export interface Task {
	id: string;
	title: string;
	description: string | null;
	status: TaskStatus;
	priority: Level | null;
	projectId: string | null;
	nextAction: string | null;
	estimatedMinutes: number | null;
	energyLevel: Level | null;
	interestLevel: number | null;
	/** Local date, YYYY-MM-DD. */
	dueDate: string | null;
	deferredUntil: string | null;
	completedAt: string | null;
	archivedAt: string | null;
	createdAt: string;
	updatedAt: string;
}

/** The fields a user edits directly; only `title` is required. */
export type TaskInput = Pick<Task, 'title'> &
	Partial<
		Pick<
			Task,
			| 'description'
			| 'priority'
			| 'projectId'
			| 'nextAction'
			| 'estimatedMinutes'
			| 'energyLevel'
			| 'interestLevel'
			| 'dueDate'
		>
	>;

export interface TaskEvent {
	kind: string;
	payload: Record<string, unknown>;
	at: string;
}

export interface TaskCounts {
	inbox: number;
	today: number;
}

export function ListTasks(view: TaskView, today: string): Promise<Task[]> {
	return invoke('list_tasks', { view, today });
}

export function ListProjectTasks(projectId: string): Promise<Task[]> {
	return invoke('list_project_tasks', { projectId });
}

export function TaskCounts(today: string): Promise<TaskCounts> {
	return invoke('task_counts', { today });
}

export function GetTask(id: string): Promise<Task> {
	return invoke('get_task', { id });
}

export function CreateTask(input: TaskInput): Promise<Task> {
	return invoke('create_task', { input });
}

export function UpdateTask(id: string, input: TaskInput): Promise<Task> {
	return invoke('update_task', { id, input });
}

export function SetTaskStatus(id: string, status: TaskStatus): Promise<Task> {
	return invoke('set_task_status', { id, status });
}

/** Hides the task until `until` (local date), or brings it back with null. */
export function DeferTask(id: string, until: string | null): Promise<Task> {
	return invoke('defer_task', { id, until });
}

export function SetTaskArchived(id: string, archived: boolean): Promise<Task> {
	return invoke('set_task_archived', { id, archived });
}

export function DeleteTask(id: string): Promise<void> {
	return invoke('delete_task', { id });
}

export function RestoreTask(id: string): Promise<Task> {
	return invoke('restore_task', { id });
}

export function TaskHistory(id: string): Promise<TaskEvent[]> {
	return invoke('task_history', { id });
}
