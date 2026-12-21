// Today's plan and the user's notification preferences, shared by Home, Focus
// and Settings. Writes go to Rust first; the store holds what came back.

import {
	AddPriority,
	DismissReflection,
	GetPlan,
	LoadPreferences,
	RemovePriority,
	ReorderPriorities,
	SavePreferences,
	SetPlanEnergy,
	SetPlanNote,
	SetReflection,
	type Energy,
	type Plan,
	type Preferences
} from '#lib/api/index.ts';
import { changes } from './changes.svelte';
import { localToday } from './dates';
import { isAfter } from './planning';

class DayPlan {
	/** The local date the plan is for; refreshed on each load. */
	date = $state(localToday());
	plan = $state<Plan | null>(null);
	preferences = $state<Preferences | null>(null);
	loaded = $state(false);

	energy = $derived(this.plan?.energy ?? null);
	low = $derived(this.energy === 'low');
	taskIds = $derived(this.plan?.items.map((i) => i.task.id) ?? []);

	async load() {
		this.date = localToday();
		try {
			[this.plan, this.preferences] = await Promise.all([
				GetPlan(this.date),
				this.preferences ? Promise.resolve(this.preferences) : LoadPreferences()
			]);
		} catch (e) {
			console.error('Failed to load the day plan:', e);
		}
		this.loaded = true;
	}

	/** Shown on Home after the chosen time, once a day, if the day was planned. */
	wantsReflection(now = new Date()): boolean {
		const p = this.plan;
		const prefs = this.preferences;
		if (!prefs?.reflectionPrompt || !p) return false;
		return (
			p.items.length > 0 &&
			!p.reflection &&
			!p.reflectionDismissedAt &&
			isAfter(prefs.reflectionAfter, now)
		);
	}

	async #save(write: Promise<Plan>) {
		this.plan = await write;
		changes.bump();
	}

	setEnergy(energy: Energy | null) {
		return this.#save(SetPlanEnergy(this.date, energy));
	}

	setNote(note: string) {
		return this.#save(SetPlanNote(this.date, note));
	}

	add(taskId: string, carriedFrom: string | null = null) {
		return this.#save(AddPriority(this.date, taskId, carriedFrom));
	}

	remove(taskId: string) {
		return this.#save(RemovePriority(this.date, taskId));
	}

	reorder(taskIds: string[]) {
		return this.#save(ReorderPriorities(this.date, taskIds));
	}

	reflect(text: string) {
		return this.#save(SetReflection(this.date, text));
	}

	dismissReflection() {
		return this.#save(DismissReflection(this.date));
	}

	async savePreferences(preferences: Preferences) {
		await SavePreferences(preferences);
		this.preferences = preferences;
	}
}

export const dayPlan = new DayPlan();
