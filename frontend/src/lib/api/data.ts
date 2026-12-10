import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

export type SearchEntity = 'task' | 'project' | 'note' | 'journal' | 'inbox' | 'context' | 'plan';

export interface SearchHit {
	entity: SearchEntity;
	id: string;
	/** Matches are wrapped in \u0002 … \u0003; see `splitHighlights`. */
	title: string;
	snippet: string;
}

export function Search(query: string, limit = 30): Promise<SearchHit[]> {
	return invoke('search', { query, limit });
}

export function RebuildSearchIndex(): Promise<void> {
	return invoke('rebuild_search_index');
}

/** Writes an export folder inside `dir` and returns its path. */
export function ExportData(dir: string): Promise<string> {
	return invoke('export_data', { dir });
}

/** Asks the user for a folder; null if they cancel. */
export async function PickFolder(title: string): Promise<string | null> {
	const picked = await open({ directory: true, multiple: false, title });
	return typeof picked === 'string' ? picked : null;
}
