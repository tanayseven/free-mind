// An in-memory stand-in for the focus, task and inbox commands, for workflow
// tests, mocked over `#lib/api/index.ts` (see `focus/workflows.svelte.spec.ts`).
// It follows the Rust rules that the workflows depend on, not every detail.

import type {
	CarryOver as Carried,
	ContextInput,
	Energy,
	Plan,
	Preferences,
	Suggestion,
	Distraction,
	EndReason,
	ResumeCard,
	Session,
	SessionContext,
	StartInput,
	Task,
	TaskStatus
} from '#lib/api/index.ts';

export interface FakeState {
	tasks: Task[];
	sessions: Session[];
	contexts: SessionContext[];
	distractions: Distraction[];
	inbox: string[];
	plan: Plan | null;
	carried: Carried | null;
}

export const db: FakeState = {
	tasks: [],
	sessions: [],
	contexts: [],
	distractions: [],
	inbox: [],
	plan: null,
	carried: null
};

let nextId = 1;
const id = () => String(nextId++);
const now = () => new Date().toISOString();

export function reset(tasks: Partial<Task>[] = []) {
	db.sessions = [];
	db.contexts = [];
	db.distractions = [];
	db.inbox = [];
	db.plan = null;
	db.carried = null;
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

/** Open tasks: a task deferred past `today` is Upcoming, any other is Today. */
export async function ListTasks(view = 'today', today = '') {
	const open = db.tasks.filter((t) => t.status !== 'done');
	const later = (t: Task) => !!t.deferredUntil && t.deferredUntil > today;
	if (view === 'today') return open.filter((t) => !later(t));
	if (view === 'upcoming') return open.filter(later);
	return [];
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

// Planning: one plan, for whatever date is asked.

function plan(date: string): Plan {
	db.plan ??= {
		id: id(),
		localDate: date,
		planningNote: null,
		reflection: null,
		energy: null,
		reflectionDismissedAt: null,
		items: []
	};
	return db.plan;
}

const copy = () => structuredClone(db.plan as Plan);

export async function GetPlan() {
	return db.plan ? copy() : null;
}

export async function SetPlanEnergy(date: string, energy: Energy | null) {
	plan(date).energy = energy;
	return copy();
}

export async function SetPlanNote(date: string, note: string) {
	plan(date).planningNote = note.trim() || null;
	return copy();
}

export async function SetReflection(date: string, text: string) {
	plan(date).reflection = text.trim() || null;
	return copy();
}

export async function DismissReflection(date: string) {
	plan(date).reflectionDismissedAt = now();
	return copy();
}

export async function AddPriority(date: string, taskId: string, carriedFrom: string | null) {
	const p = plan(date);
	if (!p.items.some((i) => i.task.id === taskId)) {
		p.items.push({ task: task(taskId), carriedFromDate: carriedFrom });
	}
	if (db.carried) db.carried.tasks = db.carried.tasks.filter((t) => t.id !== taskId);
	return copy();
}

export async function RemovePriority(date: string, taskId: string) {
	plan(date).items = plan(date).items.filter((i) => i.task.id !== taskId);
	return copy();
}

export async function ReorderPriorities(date: string, taskIds: string[]) {
	const p = plan(date);
	p.items = taskIds.map((tid) => {
		return p.items.find((i) => i.task.id === tid)!;
	});
	return copy();
}

export async function CarryOver() {
	return db.carried?.tasks.length ? structuredClone(db.carried) : null;
}

/** Like Rust: low energy keeps only small steps (≤ 15 min or a next action). */
export async function SuggestTasks(_date: string, energy: Energy | null, limit: number) {
	const planned = db.plan?.items.map((i) => i.task.id) ?? [];
	return db.tasks
		.filter((t) => t.status !== 'done' && !planned.includes(t.id))
		.filter(
			(t) =>
				energy !== 'low' ||
				(t.estimatedMinutes !== null && t.estimatedMinutes <= 15) ||
				t.nextAction !== null
		)
		.slice(0, limit)
		.map((task): Suggestion => ({
			task,
			reasons: task.estimatedMinutes !== null && task.estimatedMinutes <= 15 ? ['small'] : []
		}));
}

export async function LoadPreferences(): Promise<Preferences> {
	return {
		notifyFocus: true,
		notifyReminders: true,
		notifyDue: true,
		reflectionPrompt: true,
		reflectionAfter: '17:00',
		nudge: true,
		nudgeAfterMinutes: 5
	};
}
