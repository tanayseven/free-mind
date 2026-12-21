// App-wide focus session state. Every transition is saved in Rust first; the
// UI only changes once the database has it (FR-04.4).

import {
	ActiveSession,
	EndSession,
	PauseSession,
	ResumeSession,
	StartSession,
	TaskContexts,
	type ContextFields,
	type EndReason,
	type Session,
	type StartInput
} from '#lib/api/index.ts';
import { blocking } from './blocking.svelte';
import { changes } from './changes.svelte';
import { elapsedAt, remainingAt } from './focus';
import { formatClock } from './format';

class Focus {
	/** The running or paused session. */
	session = $state<Session | null>(null);
	/** The session that just ended, until its wrap-up is saved or skipped. */
	ended = $state<Session | null>(null);
	/** A session left open when Chitta last closed, until the user decides. */
	recovering = $state(false);
	loaded = $state(false);
	/** Ticks every second while a session runs. */
	now = $state(Date.now());
	#tick: ReturnType<typeof setInterval> | null = null;

	elapsed = $derived(this.session ? elapsedAt(this.session, this.now) : 0);
	/** Null when open-ended; negative once the planned time is over. */
	remaining = $derived(this.session ? remainingAt(this.session, this.now) : null);
	overtime = $derived(this.remaining !== null && this.remaining <= 0);
	/** The timer face: time left (rounded up), or time focused when open-ended or over. */
	counting = $derived(this.remaining !== null && !this.overtime);
	face = $derived(formatClock(this.counting ? this.remaining! + 999 : this.elapsed));

	/** With `startup`, an open session asks whether to pick it up. */
	async load(startup = false) {
		try {
			this.#set(await ActiveSession());
			if (startup && this.session) this.recovering = true;
		} catch (e) {
			console.error('Failed to load the focus session:', e);
		}
		this.loaded = true;
	}

	async start(input: StartInput) {
		const session = await StartSession(input);
		this.ended = null;
		this.#set(session);
		changes.bump();
		if (input.blockSites) await blocking.start();
		return session;
	}

	async pause() {
		if (this.session) this.#set(await PauseSession(this.session.id));
	}

	async resume() {
		if (!this.session) return;
		this.#set(
			this.session.status === 'paused' ? await ResumeSession(this.session.id) : this.session
		);
		this.recovering = false;
	}

	/** Ends the session and moves on to its wrap-up. */
	async end(reason: EndReason, completeTask = false) {
		if (!this.session) return;
		const session = await EndSession(this.session.id, reason, completeTask);
		this.#set(null);
		this.ended = session;
		this.recovering = false;
		changes.bump();
		if (session.blockSites && blocking.isBlocking) await blocking.stop();
		return session;
	}

	finishWrapUp() {
		this.ended = null;
	}

	#set(session: Session | null) {
		this.session = session && session.status !== 'ended' ? session : null;
		this.now = Date.now();
		if (this.session?.status === 'running') {
			this.#tick ??= setInterval(() => (this.now = Date.now()), 1000);
		} else if (this.#tick !== null) {
			clearInterval(this.#tick);
			this.#tick = null;
		}
	}
}

export const focus = new Focus();

/** What a context form starts with: the task's last context and next action. */
export async function contextPrefill(
	taskId: string | null,
	nextAction: string | null
): Promise<Partial<ContextFields>> {
	const [latest] = taskId ? await TaskContexts(taskId).catch(() => []) : [];
	return {
		progress: latest?.progress,
		decisions: latest?.decisions,
		blockers: latest?.blockers,
		openQuestions: latest?.openQuestions,
		nextAction: nextAction ?? latest?.nextAction
	};
}
