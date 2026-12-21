<script lang="ts">
	import { formatMinutes, totalEstimate } from '#lib/estimates.ts';
	import { navigate } from '#lib/navigate.ts';
	import type { Query } from '#lib/navigation.ts';
	import { page } from '$app/state';
	import {
		Inbox,
		Sun,
		CalendarDays,
		Layers,
		CircleCheck,
		Archive,
		FolderOpen,
		Plus,
		Pencil,
		Check
	} from '@lucide/svelte';
	import {
		ListInbox,
		ProcessInboxItem,
		UnarchiveInboxItem,
		ListTasks,
		ListProjectTasks,
		CreateTask,
		SetTaskStatus,
		ListProjects,
		CreateProject,
		UpdateProject,
		SetProjectStatus,
		SetProjectArchived,
		ListAreas,
		CreateArea,
		RenameArea,
		ArchiveArea,
		type Area,
		type InboxItem,
		type InboxTarget,
		type Project,
		type Task,
		type TaskView
	} from '#lib/api/index.ts';
	import { changes } from '#lib/changes.svelte.ts';
	import { localToday } from '#lib/dates.ts';
	import { toasts, attempt } from '#lib/toast.svelte.ts';
	import TaskRow from '#lib/components/tasks/TaskRow.svelte';
	import AddTask from '#lib/components/tasks/AddTask.svelte';
	import InboxList from '#lib/components/tasks/InboxList.svelte';
	import TaskDetail from '#lib/components/tasks/TaskDetail.svelte';

	type ViewKey = TaskView | 'inbox';

	const views: { key: ViewKey; label: string; icon: typeof Inbox; empty: string }[] = [
		{ key: 'inbox', label: 'Inbox', icon: Inbox, empty: '' },
		{
			key: 'today',
			label: 'Today',
			icon: Sun,
			empty: 'Nothing due today. Pick something from the backlog, or enjoy the space.'
		},
		{
			key: 'upcoming',
			label: 'Upcoming',
			icon: CalendarDays,
			empty: 'Nothing scheduled for later days.'
		},
		{
			key: 'backlog',
			label: 'Backlog',
			icon: Layers,
			empty: 'No open tasks without a date.'
		},
		{ key: 'done', label: 'Done', icon: CircleCheck, empty: 'Completed tasks will show here.' },
		{ key: 'archived', label: 'Archived', icon: Archive, empty: 'Nothing archived.' }
	];

	const params = $derived(page.url.searchParams);
	const projectId = $derived(params.get('project'));
	const view = $derived<ViewKey>(
		projectId ? 'backlog' : ((params.get('view') as ViewKey | null) ?? 'today')
	);
	const taskId = $derived(params.get('task'));

	let today = $state(localToday());
	let tasks = $state<Task[]>([]);
	let inbox = $state<InboxItem[]>([]);
	let projects = $state<Project[]>([]);
	let areas = $state<Area[]>([]);
	let loaded = $state(false);

	const project = $derived(projects.find((p) => p.id === projectId) ?? null);
	const projectNames = $derived(new Map(projects.map((p) => [p.id, p.name])));

	/** Opens this page with some parameters changed; null removes one. */
	function go(changed: Query, replace = false) {
		navigate('/tasks', { ...Object.fromEntries(page.url.searchParams), ...changed }, replace);
	}

	// Reload whenever the view or anything else changes.
	$effect(() => {
		void changes.version;
		const v = view;
		const pid = projectId;
		today = localToday();
		const t = today;
		(async () => {
			try {
				const [p, a] = await Promise.all([ListProjects(), ListAreas()]);
				projects = p;
				areas = a;
				if (pid) tasks = await ListProjectTasks(pid);
				else if (v === 'inbox') inbox = await ListInbox();
				else tasks = await ListTasks(v, t);
			} catch (e) {
				toasts.error(String(e));
			}
			loaded = true;
		})();
	});

	async function addTask(title: string) {
		const created = await attempt(() =>
			CreateTask({
				title,
				projectId,
				// Added from Today, it belongs to today.
				dueDate: view === 'today' && !projectId ? today : null
			})
		);
		if (created) changes.bump();
	}

	async function toggle(task: Task) {
		const next = task.status === 'done' ? 'todo' : 'done';
		const previous = task.status;
		if (await attempt(() => SetTaskStatus(task.id, next))) {
			changes.bump();
			if (next === 'done') toasts.show('Marked done', () => SetTaskStatus(task.id, previous));
		}
	}

	async function process(item: InboxItem, target: InboxTarget) {
		const result = await attempt(() => ProcessInboxItem(item.id, target));
		if (!result) return;
		changes.bump();
		if (target === 'archive') {
			toasts.show('Archived', () => UnarchiveInboxItem(item.id));
		} else if (target === 'task' && result.id) {
			// Open it, so a next action can be added straight away.
			go({ task: result.id });
		} else if (target === 'project' && result.id) {
			toasts.show('Project created');
		} else if (target === 'note' && result.id) {
			toasts.show('Saved as a note');
		}
	}

	// New project / area forms and area renaming.
	let newProject = $state('');
	let newArea = $state('');
	let addingArea = $state(false);
	let renaming = $state<string | null>(null);
	let renameTo = $state('');

	async function addProject() {
		const created = await attempt(() => CreateProject({ name: newProject }));
		if (created) {
			newProject = '';
			changes.bump();
			go({ project: created.id, view: null, task: null });
		}
	}

	async function addArea() {
		if (await attempt(() => CreateArea(newArea))) {
			newArea = '';
			addingArea = false;
			changes.bump();
		}
	}

	async function renameArea(id: string) {
		if (await attempt(() => RenameArea(id, renameTo))) {
			renaming = null;
			changes.bump();
		}
	}

	async function archiveArea(area: Area) {
		if (await attempt(() => ArchiveArea(area.id))) {
			changes.bump();
			toasts.show(`Archived “${area.name}”. Its projects are kept.`);
		}
	}

	// Project header editing.
	let projectName = $state('');
	let projectDescription = $state('');
	$effect(() => {
		projectName = project?.name ?? '';
		projectDescription = project?.description ?? '';
	});

	async function saveProject(areaId = project?.areaId ?? null) {
		if (!project) return;
		if (!projectName.trim()) {
			projectName = project.name;
			return;
		}
		const id = project.id;
		const input = { name: projectName, description: projectDescription, areaId };
		if (await attempt(() => UpdateProject(id, input))) changes.bump();
	}

	async function toggleProjectDone() {
		if (!project) return;
		const id = project.id;
		const next = project.status === 'done' ? 'active' : 'done';
		if (await attempt(() => SetProjectStatus(id, next))) changes.bump();
	}

	async function archiveProject() {
		if (!project) return;
		const id = project.id;
		if (await attempt(() => SetProjectArchived(id, true))) {
			changes.bump();
			toasts.show('Project archived', () => SetProjectArchived(id, false));
			go({ project: null, view: 'today', task: null });
		}
	}

	const grouped = $derived([
		...areas.map((a) => ({ area: a, items: projects.filter((p) => p.areaId === a.id) })),
		{
			area: null,
			items: projects.filter((p) => !p.areaId || !areas.some((a) => a.id === p.areaId))
		}
	]);

	const current = $derived(views.find((v) => v.key === view)!);
	const openTasks = $derived(tasks.filter((t) => t.status !== 'done'));
	const todayTotal = $derived(totalEstimate(openTasks));
	const doneTasks = $derived(tasks.filter((t) => t.status === 'done'));

	const sideItem =
		'flex h-8 w-full items-center gap-2 rounded-md px-2 text-sm transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none';
	const field =
		'w-full rounded-md border border-input bg-background px-2 py-1 text-sm outline-none focus-visible:ring-1 focus-visible:ring-ring';
</script>

<svelte:head>
	<title>{project?.name ?? current.label} · Tasks · Chitta</title>
</svelte:head>

<div class="flex min-h-0 flex-1">
	<nav
		aria-label="Task views"
		class="hidden w-56 shrink-0 flex-col gap-0.5 overflow-y-auto border-r border-border/50 p-3 md:flex"
	>
		{#each views as v (v.key)}
			{@const active = !projectId && view === v.key}
			<button
				aria-current={active ? 'page' : undefined}
				onclick={() => go({ view: v.key, project: null, task: null })}
				class="{sideItem} {active
					? 'bg-muted font-medium text-foreground'
					: 'text-muted-foreground hover:bg-muted/50 hover:text-foreground'}"
			>
				<v.icon class="size-4" />
				{v.label}
			</button>
		{/each}

		<div class="mt-4 flex items-center justify-between px-2 pb-1">
			<span class="text-xs font-medium text-muted-foreground">Projects</span>
			<button
				class="text-xs text-muted-foreground hover:text-foreground"
				onclick={() => (addingArea = !addingArea)}
			>
				{addingArea ? 'Cancel' : 'New area'}
			</button>
		</div>
		{#if addingArea}
			<form
				class="px-2 pb-2"
				onsubmit={(e) => {
					e.preventDefault();
					addArea();
				}}
			>
				<input
					bind:value={newArea}
					placeholder="Area name, e.g. Work"
					aria-label="New area"
					class={field}
				/>
			</form>
		{/if}

		{#each grouped as group (group.area?.id ?? 'none')}
			{#if group.area}
				<div class="group mt-2 flex items-center gap-1 px-2">
					{#if renaming === group.area.id}
						<form
							class="flex-1"
							onsubmit={(e) => {
								e.preventDefault();
								renameArea(group.area!.id);
							}}
						>
							<input bind:value={renameTo} aria-label="Area name" class={field} />
						</form>
					{:else}
						<span
							class="flex-1 truncate text-xs font-semibold tracking-wide text-muted-foreground uppercase"
						>
							{group.area.name}
						</span>
						<button
							aria-label="Rename {group.area.name}"
							class="opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
							onclick={() => {
								renaming = group.area!.id;
								renameTo = group.area!.name;
							}}
						>
							<Pencil class="size-3 text-muted-foreground" />
						</button>
						<button
							aria-label="Archive {group.area.name}"
							class="opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
							onclick={() => archiveArea(group.area!)}
						>
							<Archive class="size-3 text-muted-foreground" />
						</button>
					{/if}
				</div>
			{/if}
			{#each group.items as p (p.id)}
				{@const active = projectId === p.id}
				<button
					aria-current={active ? 'page' : undefined}
					onclick={() => go({ project: p.id, view: null, task: null })}
					class="{sideItem} {active
						? 'bg-muted font-medium text-foreground'
						: 'text-muted-foreground hover:bg-muted/50 hover:text-foreground'}"
				>
					{#if p.status === 'done'}
						<Check class="size-4" />
					{:else}
						<FolderOpen class="size-4" />
					{/if}
					<span class="truncate">{p.name}</span>
					{#if p.openTasks > 0}
						<span class="ml-auto text-xs text-muted-foreground">{p.openTasks}</span>
					{/if}
				</button>
			{/each}
		{/each}

		<form
			class="mt-1 flex items-center gap-2 px-2"
			onsubmit={(e) => {
				e.preventDefault();
				if (newProject.trim()) addProject();
			}}
		>
			<Plus class="size-4 shrink-0 text-muted-foreground" />
			<input
				bind:value={newProject}
				placeholder="New project"
				aria-label="New project"
				class="min-w-0 flex-1 bg-transparent py-1 text-sm outline-none placeholder:text-muted-foreground"
			/>
		</form>
	</nav>

	<section
		class="min-w-0 flex-1 flex-col overflow-y-auto px-4 py-4 md:flex md:px-6 md:py-5 {taskId
			? 'hidden'
			: 'flex'}"
	>
		<!-- Phone: the views and projects as one menu instead of the side list. -->
		<select
			aria-label="Show"
			class="mb-4 h-9 rounded-md border border-input bg-background px-2 text-sm md:hidden"
			value={projectId ? `project:${projectId}` : view}
			onchange={(e) => {
				const v = e.currentTarget.value;
				if (v.startsWith('project:')) go({ project: v.slice(8), task: null });
				else go({ view: v, project: null, task: null });
			}}
		>
			{#each views as v (v.key)}
				<option value={v.key}>{v.label}</option>
			{/each}
			{#if projects.length}
				<optgroup label="Projects">
					{#each projects as p (p.id)}
						<option value="project:{p.id}">{p.name}</option>
					{/each}
				</optgroup>
			{/if}
		</select>
		{#if project}
			<div class="flex flex-col gap-2 pb-4">
				<input
					bind:value={projectName}
					onblur={() => saveProject()}
					aria-label="Project name"
					class="bg-transparent text-xl font-semibold outline-none"
				/>
				<textarea
					bind:value={projectDescription}
					onblur={() => saveProject()}
					rows="2"
					placeholder="What this project is about, and what done looks like"
					aria-label="Project description"
					class="resize-none bg-transparent text-sm text-muted-foreground outline-none placeholder:text-muted-foreground/70"
				></textarea>
				<div class="flex flex-wrap items-center gap-3 text-sm">
					<label class="flex items-center gap-2 text-muted-foreground">
						Area
						<select
							class="rounded-md border border-input bg-background px-2 py-1 text-sm"
							value={project.areaId ?? ''}
							onchange={(e) => saveProject(e.currentTarget.value || null)}
						>
							<option value="">None</option>
							{#each areas as a (a.id)}
								<option value={a.id}>{a.name}</option>
							{/each}
						</select>
					</label>
					<button class="text-primary hover:underline" onclick={toggleProjectDone}>
						{project.status === 'done' ? 'Reopen project' : 'Mark project done'}
					</button>
					<button class="text-muted-foreground hover:text-foreground" onclick={archiveProject}>
						Archive project
					</button>
				</div>
			</div>
		{:else}
			<h1 class="pb-4 text-xl font-semibold">{current.label}</h1>
			{#if view === 'today' && todayTotal.minutes > 0}
				<p class="-mt-3 pb-4 text-sm text-muted-foreground">
					About {formatMinutes(todayTotal.minutes)} of work{todayTotal.unestimated
						? `, plus ${todayTotal.unestimated} without an estimate`
						: ''}.
				</p>
			{/if}
		{/if}

		{#if view === 'inbox' && !project}
			<InboxList items={inbox} onprocess={process} />
		{:else}
			{#if project || ['today', 'backlog', 'upcoming'].includes(view)}
				<AddTask
					onadd={addTask}
					placeholder={project
						? `Add a task to ${project.name}`
						: view === 'today'
							? 'Add a task for today'
							: 'Add a task'}
				/>
			{/if}
			<ul class="flex flex-col gap-0.5">
				{#each project ? openTasks : tasks as task (task.id)}
					<TaskRow
						{task}
						{today}
						projectName={project
							? null
							: (task.projectId && projectNames.get(task.projectId)) || null}
						selected={taskId === task.id}
						onopen={() => go({ task: task.id })}
						ontoggle={() => toggle(task)}
					/>
				{/each}
			</ul>
			{#if project && doneTasks.length}
				<h2 class="mt-6 px-3 pb-1 text-xs font-medium text-muted-foreground">Done</h2>
				<ul class="flex flex-col gap-0.5">
					{#each doneTasks as task (task.id)}
						<TaskRow
							{task}
							{today}
							selected={taskId === task.id}
							onopen={() => go({ task: task.id })}
							ontoggle={() => toggle(task)}
						/>
					{/each}
				</ul>
			{/if}
			{#if loaded && tasks.length === 0}
				<p class="px-3 py-6 text-sm text-muted-foreground">
					{project ? 'No tasks in this project yet.' : current.empty}
				</p>
			{/if}
		{/if}
	</section>

	{#if taskId}
		<TaskDetail {taskId} {today} {projects} onclose={() => go({ task: null })} />
	{/if}
</div>
