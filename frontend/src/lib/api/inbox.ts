import { invoke } from '@tauri-apps/api/core';

export type CaptureKind = 'task' | 'note' | 'idea' | 'question' | 'reminder';
export type InboxTarget = 'task' | 'note' | 'project' | 'archive';

export interface InboxItem {
	id: string;
	kind: CaptureKind;
	title: string;
	body: string | null;
	originDeviceId: string;
	createdAt: string;
}

export interface Processed {
	target: InboxTarget;
	/** The new task, note or project; null when archived. */
	id: string | null;
}

/** Saves a capture to the inbox. Only the title is required. */
export function Capture(capture: {
	kind: CaptureKind;
	title: string;
	body?: string | null;
}): Promise<InboxItem> {
	return invoke('capture', { capture });
}

export function ListInbox(): Promise<InboxItem[]> {
	return invoke('list_inbox');
}

export function ProcessInboxItem(id: string, target: InboxTarget): Promise<Processed> {
	return invoke('process_inbox_item', { id, target });
}

/** Puts an archived item back in the inbox. */
export function UnarchiveInboxItem(id: string): Promise<InboxItem> {
	return invoke('unarchive_inbox_item', { id });
}
