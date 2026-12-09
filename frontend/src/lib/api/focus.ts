import { invoke } from '@tauri-apps/api/core';

export type SessionStatus = 'running' | 'paused' | 'ended';
export type EndReason = 'completed' | 'stopped' | 'interrupted';

export interface Session {
	id: string;
	taskId: string | null;
	taskTitle: string | null;
	/** The task's next action, shown under the timer. */
	nextAction: string | null;
	objective: string | null;
	status: SessionStatus;
	/** Null for an open-ended session. */
	plannedMs: number | null;
	startedAt: string;
	endedAt: string | null;
	/** Time run before the current stretch. */
	accumulatedMs: number;
	/** Start of the current stretch, while running. */
	lastResumedAt: string | null;
	endReason: EndReason | null;
	blockSites: boolean;
	/** Focused time when it was read. */
	elapsedMs: number;
}

export interface StartInput {
	taskId?: string | null;
	objective?: string | null;
	/** Omit for an open-ended session. */
	plannedMinutes?: number | null;
	blockSites?: boolean;
}

export interface SessionContext {
	id: string;
	sessionId: string | null;
	taskId: string | null;
	progress: string | null;
	decisions: string | null;
	blockers: string | null;
	openQuestions: string | null;
	nextAction: string | null;
	createdAt: string;
}

export type ContextFields = Pick<
	SessionContext,
	'progress' | 'decisions' | 'blockers' | 'openQuestions' | 'nextAction'
>;

export type ContextInput = Partial<ContextFields> & {
	sessionId?: string | null;
	taskId?: string | null;
};

export interface ResumeCard {
	taskId: string;
	taskTitle: string;
	nextAction: string | null;
	context: SessionContext | null;
	/** When the last session ended; null while one is open. */
	lastFocusedAt: string | null;
	sessions: number;
	focusedMs: number;
}

export interface Distraction {
	id: string;
	sessionId: string;
	text: string;
	reviewedAt: string | null;
	inboxItemId: string | null;
	createdAt: string;
}

export function ActiveSession(): Promise<Session | null> {
	return invoke('active_session');
}

export function StartSession(input: StartInput): Promise<Session> {
	return invoke('start_session', { input });
}

export function PauseSession(id: string): Promise<Session> {
	return invoke('pause_session', { id });
}

export function ResumeSession(id: string): Promise<Session> {
	return invoke('resume_session', { id });
}

/** With `completeTask`, the session's task is marked done too. */
export function EndSession(id: string, reason: EndReason, completeTask = false): Promise<Session> {
	return invoke('end_session', { id, reason, completeTask });
}

/** Appends a context and sets the task's next action; null when all blank. */
export function SaveContext(input: ContextInput): Promise<SessionContext | null> {
	return invoke('save_context', { input });
}

/** Every saved context for a task, newest first. */
export function TaskContexts(taskId: string): Promise<SessionContext[]> {
	return invoke('task_contexts', { taskId });
}

export function GetResumeCard(taskId: string): Promise<ResumeCard | null> {
	return invoke('resume_card', { taskId });
}

export function RecentResumeCards(limit: number): Promise<ResumeCard[]> {
	return invoke('recent_resume_cards', { limit });
}

export function CatchDistraction(sessionId: string, text: string): Promise<Distraction> {
	return invoke('catch_distraction', { sessionId, text });
}

export function ListDistractions(sessionId: string): Promise<Distraction[]> {
	return invoke('list_distractions', { sessionId });
}

/** Sends it to the inbox, or with `toInbox` false dismisses it. */
export function ReviewDistraction(id: string, toInbox: boolean): Promise<Distraction> {
	return invoke('review_distraction', { id, toInbox });
}
