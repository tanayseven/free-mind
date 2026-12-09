import { invoke } from '@tauri-apps/api/core';

export interface Area {
	id: string;
	name: string;
	archivedAt: string | null;
}

export interface Project {
	id: string;
	areaId: string | null;
	name: string;
	description: string | null;
	status: 'active' | 'done';
	archivedAt: string | null;
	createdAt: string;
	updatedAt: string;
	/** Open tasks that aren't archived. */
	openTasks: number;
}

export interface ProjectInput {
	name: string;
	description?: string | null;
	areaId?: string | null;
}

export function ListProjects(includeArchived = false): Promise<Project[]> {
	return invoke('list_projects', { includeArchived });
}

export function GetProject(id: string): Promise<Project> {
	return invoke('get_project', { id });
}

export function CreateProject(input: ProjectInput): Promise<Project> {
	return invoke('create_project', { input });
}

export function UpdateProject(id: string, input: ProjectInput): Promise<Project> {
	return invoke('update_project', { id, input });
}

export function SetProjectStatus(id: string, status: 'active' | 'done'): Promise<Project> {
	return invoke('set_project_status', { id, status });
}

export function SetProjectArchived(id: string, archived: boolean): Promise<Project> {
	return invoke('set_project_archived', { id, archived });
}

export function ListAreas(): Promise<Area[]> {
	return invoke('list_areas');
}

export function CreateArea(name: string): Promise<Area> {
	return invoke('create_area', { name });
}

export function RenameArea(id: string, name: string): Promise<void> {
	return invoke('rename_area', { id, name });
}

/** Archives the area; its projects stay, without an area. */
export function ArchiveArea(id: string): Promise<void> {
	return invoke('archive_area', { id });
}
