// An in-memory stand-in for the focus, task and inbox commands, for workflow
// tests, mocked over `$lib/api` (see `focus/workflows.svelte.spec.ts`).
// It follows the Rust rules that the workflows depend on, not every detail.

import type {
	ContextInput,
	Distraction,
	EndReason,
	ResumeCard,
	Session,
	SessionContext,
	StartInput,
	Task,
	TaskStatus
} from '$lib/api';

export interface FakeState {
	tasks: Task[];
	sessions: Session[];
	contexts: SessionContext[];
	distractions: Distraction[];
	inbox: string[];
}

export const db: FakeState = { tasks: [], sessions: [], contexts: [], distractions: [], inbox: [] };

let nextId = 1;
const id = () => String(nextId++);
const now = () => new Date().toISOString();

export function reset(tasks: Partial<Task>[] = []) {
	db.sessions = [];
	db.contexts = [];
	db.distractions = [];
	db.inbox = [];
	db.tasks = tasks.map((t) => ({
		id: id(),
		title: 'Task',
		description: null,
		status: 'todo',
		priority: null,
		projectId: null,
		nextAction: null,
		estimatedMinutes: null,
		energyLevel: null,
		interestLevel: null,
		dueDate: null,
		deferredUntil: null,
		completedAt: null,
		archivedAt: null,
		createdAt: now(),
		updatedAt: now(),
		...t
	}));
}

function task(taskId: string) {
	const t = db.tasks.find((t) => t.id === taskId);
	if (!t) throw 'That item no longer exists';
	return t;
}

function session(sessionId: string) {
	const s = db.sessions.find((s) => s.id === sessionId);
	if (!s) throw 'That item no longer exists';
	return s;
}

function view(s: Session): Session {
	const t = s.taskId ? task(s.taskId) : null;
	const running = s.status === 'running' && s.lastResumedAt;
	return {
		...s,
		taskTitle: t?.title ?? null,
		nextAction: t?.nextAction ?? null,
		elapsedMs: s.accumulatedMs + (running ? Date.now() - Date.parse(s.lastResumedAt!) : 0)
	};
}

export async function ListTasks() {
	return db.tasks.filter((t) => t.status !== 'done');
}

export async function GetTask(taskId: string) {
	return task(taskId);
}

export async function SetTaskStatus(taskId: string, status: TaskStatus) {
	task(taskId).status = status;
	return task(taskId);
}

export async function ActiveSession() {
	const s = db.sessions.find((s) => s.status !== 'ended');
	return s ? view(s) : null;
}

export async function StartSession(input: StartInput) {
	if (await ActiveSession()) throw 'A focus session is already open.';
	const s: Session = {
		id: id(),
		taskId: input.taskId ?? null,
		taskTitle: null,
		nextAction: null,
		objective: input.objective ?? null,
		status: 'running',
		plannedMs: input.plannedMinutes ? input.plannedMinutes * 60_000 : null,
		startedAt: now(),
		endedAt: null,
		accumulatedMs: 0,
		lastResumedAt: now(),
		endReason: null,
		blockSites: input.blockSites ?? false,
		elapsedMs: 0
	};
	db.sessions.push(s);
	if (s.taskId) task(s.taskId).status = 'doing';
	return view(s);
}

export async function PauseSession(sessionId: string) {
	const s = session(sessionId);
	s.accumulatedMs = view(s).elapsedMs;
	s.status = 'paused';
	s.lastResumedAt = null;
	return view(s);
}

export async function ResumeSession(sessionId: string) {
	const s = session(sessionId);
	s.status = 'running';
	s.lastResumedAt = now();
	return view(s);
}

export async function EndSession(sessionId: string, reason: EndReason) {
	const s = session(sessionId);
	s.accumulatedMs = view(s).elapsedMs;
	s.status = 'ended';
	s.lastResumedAt = null;
	s.endedAt = now();
	s.endReason = reason;
	return view(s);
}

export async function SaveContext(input: ContextInput) {
	const taskId = input.taskId ?? (input.sessionId ? session(input.sessionId).taskId : null);
	const fields = {
		progress: input.progress?.trim() || null,
		decisions: input.decisions?.trim() || null,
		blockers: input.blockers?.trim() || null,
		openQuestions: input.openQuestions?.trim() || null,
		nextAction: input.nextAction?.trim() || null
	};
	if (Object.values(fields).every((v) => v === null)) return null;
	const context: SessionContext = {
		id: id(),
		sessionId: input.sessionId ?? null,
		taskId,
		...fields,
		createdAt: now()
	};
	db.contexts.unshift(context);
	if (taskId && fields.nextAction) task(taskId).nextAction = fields.nextAction;
	return context;
}

export async function TaskContexts(taskId: string) {
	return db.contexts.filter((c) => c.taskId === taskId);
}

export async function GetResumeCard(taskId: string): Promise<ResumeCard | null> {
	const t = task(taskId);
	const sessions = db.sessions.filter((s) => s.taskId === taskId);
	const [context] = await TaskContexts(taskId);
	if (!sessions.length && !context) return null;
	const open = sessions.some((s) => s.status !== 'ended');
	return {
		taskId,
		taskTitle: t.title,
		nextAction: t.nextAction,
		context: context ?? null,
		lastFocusedAt: open ? null : (sessions.at(-1)?.endedAt ?? null),
		sessions: sessions.length,
		focusedMs: sessions.reduce((sum, s) => sum + view(s).elapsedMs, 0)
	};
}

export async function CatchDistraction(sessionId: string, text: string) {
	session(sessionId);
	const d: Distraction = {
		id: id(),
		sessionId,
		text: text.trim(),
		reviewedAt: null,
		inboxItemId: null,
		createdAt: now()
	};
	db.distractions.push(d);
	return d;
}

export async function ListDistractions(sessionId: string) {
	return db.distractions.filter((d) => d.sessionId === sessionId);
}

export async function ReviewDistraction(distractionId: string, toInbox: boolean) {
	const d = db.distractions.find((d) => d.id === distractionId)!;
	d.reviewedAt = now();
	if (toInbox) {
		db.inbox.push(d.text);
		d.inboxItemId = id();
	}
	return { ...d };
}

// Blocking is off in these tests.
export async function StartBlocking() {}
export async function StopBlocking() {}
export async function CheckBlocking() {
	return false;
}
