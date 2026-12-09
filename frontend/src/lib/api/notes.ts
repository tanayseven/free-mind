import { invoke } from '@tauri-apps/api/core';

export interface Note {
	id: string;
	kind: 'note' | 'journal';
	title: string;
	body: string;
	/** Local date for journal entries. */
	journalDate: string | null;
	createdAt: string;
	updatedAt: string;
}

export interface NoteInput {
	title: string;
	body: string;
}

export type LinkTarget = 'task' | 'project';

export interface Linked {
	entity: 'task' | 'project' | 'note';
	id: string;
	title: string;
}

export function ListNotes(): Promise<Note[]> {
	return invoke('list_notes');
}

export function GetNote(id: string): Promise<Note> {
	return invoke('get_note', { id });
}

export function CreateNote(input: NoteInput): Promise<Note> {
	return invoke('create_note', { input });
}

export function UpdateNote(id: string, input: NoteInput): Promise<Note> {
	return invoke('update_note', { id, input });
}

export function DeleteNote(id: string): Promise<void> {
	return invoke('delete_note', { id });
}

export function RestoreNote(id: string): Promise<Note> {
	return invoke('restore_note', { id });
}

export function GetJournal(date: string): Promise<Note | null> {
	return invoke('get_journal', { date });
}

/** Creates or updates the entry for `date`; an empty first entry creates nothing. */
export function SaveJournal(date: string, body: string): Promise<Note | null> {
	return invoke('save_journal', { date, body });
}

export function ListJournal(limit = 30): Promise<Note[]> {
	return invoke('list_journal', { limit });
}

export function LinkNote(noteId: string, entity: LinkTarget, id: string): Promise<void> {
	return invoke('link_note', { noteId, entity, id });
}

export function UnlinkNote(noteId: string, entity: LinkTarget, id: string): Promise<void> {
	return invoke('unlink_note', { noteId, entity, id });
}

/** Tasks and projects a note links to. */
export function NoteLinks(noteId: string): Promise<Linked[]> {
	return invoke('note_links', { noteId });
}

/** Notes linking to a task or project. */
export function LinkedNotes(entity: LinkTarget, id: string): Promise<Linked[]> {
	return invoke('linked_notes', { entity, id });
}
