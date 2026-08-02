<script lang="ts">
	import { ChevronRight, ChevronDown, File, Folder, FilePlus, FolderPlus, Trash2, Pencil } from 'lucide-svelte';
	import type { FileNode } from '$lib/store';
	import { openFile, refreshWorkspace, gitStatus, workspace, promptUser } from '$lib/store';
	import { invoke } from '@tauri-apps/api/core';
	import FileTree from './FileTree.svelte';

	let { node, depth = 0 }: { node: FileNode; depth?: number } = $props();

	let expanded = $state(false);
	let showCtx = $state(false);
	let ctxX = $state(0);
	let ctxY = $state(0);
	let renaming = $state(false);
	let newName = $state('');
	
	let creatingType = $state<'file' | 'folder' | null>(null);
	let createName = $state('');

	$effect(() => {
		if (depth === 0 && !expanded) expanded = true;
	});

	function toggle() {
		if (node.is_dir) expanded = !expanded;
		else openFile(node.path);
	}

	function onContextMenu(e: MouseEvent) {
		e.preventDefault();
		ctxX = e.clientX;
		ctxY = e.clientY;
		showCtx = true;
	}

	function closeCtx() { showCtx = false; }

	export function startCreateFile() {
		closeCtx();
		if (!node.is_dir) return;
		expanded = true;
		creatingType = 'file';
		createName = '';
	}

	export function startCreateFolder() {
		closeCtx();
		if (!node.is_dir) return;
		expanded = true;
		creatingType = 'folder';
		createName = '';
	}

	async function commitCreate(e: KeyboardEvent | FocusEvent) {
		if (e instanceof KeyboardEvent && e.key !== 'Enter' && e.key !== 'Escape') return;
		if (e instanceof KeyboardEvent && e.key === 'Escape') {
			creatingType = null;
			return;
		}
		if (!createName.trim()) { 
			creatingType = null; 
			return; 
		}
		
		const p = `${node.path}\\${createName}`;
		if (creatingType === 'file') {
			await invoke('create_file', { path: p });
		} else {
			await invoke('create_dir', { path: p });
		}
		creatingType = null;
		await refreshWorkspace();
	}

	async function deleteSelf() {
		closeCtx();
		if (!confirm(`Delete "${node.name}"?`)) return;
		await invoke('delete_path', { path: node.path });
		await refreshWorkspace();
	}

	async function startRename() {
		closeCtx();
		newName = node.name;
		renaming = true;
	}

	async function commitRename(e: KeyboardEvent | FocusEvent) {
		if (e instanceof KeyboardEvent && e.key !== 'Enter') return;
		if (!newName || newName === node.name) { renaming = false; return; }
		const newPath = node.path.replace(/[^\\\/]+$/, '') + newName;
		await invoke('rename_path', { oldPath: node.path, newPath });
		renaming = false;
		await refreshWorkspace();
	}

	// Git status derivation
	let relPath = $derived(node.path.replace($workspace, '').replace(/^[\\\/]/, '').replace(/\\/g, '/'));
	let nodeGitChange = $derived($gitStatus.changes.find(c => {
		if (node.is_dir) return c.path.startsWith(relPath + '/');
		return c.path === relPath;
	}));
</script>

<!-- Click-away to close context menu -->
{#if showCtx}
	<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
	<div class="ctx-overlay" onclick={closeCtx} role="button" tabindex="0"></div>
	<div class="ctx-menu" style="top:{ctxY}px;left:{ctxX}px">
		{#if node.is_dir}
			<button onclick={startCreateFile}><FilePlus size={13}/> New File</button>
			<button onclick={startCreateFolder}><FolderPlus size={13}/> New Folder</button>
		{/if}
		<button onclick={startRename}><Pencil size={13}/> Rename</button>
		<button class="danger" onclick={deleteSelf}><Trash2 size={13}/> Delete</button>
	</div>
{/if}

<div class="tree-node" style="padding-left: {depth * 12}px">
	{#if renaming}
		<!-- svelte-ignore a11y_autofocus -->
		<input
			class="rename-input"
			bind:value={newName}
			onkeydown={commitRename}
			onblur={commitRename}
			autofocus
		/>
	{:else}
		<button class="node-row" onclick={toggle} oncontextmenu={onContextMenu}>
			{#if node.is_dir}
				<span class="arrow">
					{#if expanded}<ChevronDown size={14} />{:else}<ChevronRight size={14} />{/if}
				</span>
				<Folder size={14} class="icon folder-icon" />
			{:else}
				<span class="arrow spacer"></span>
				<File size={14} class="icon file-icon" />
			{/if}
			<span class="label" class:git-modified={nodeGitChange && !nodeGitChange.status.includes('??')} class:git-untracked={nodeGitChange && nodeGitChange.status.includes('??')}>
				{node.name}
			</span>
			{#if nodeGitChange && !node.is_dir}
				<span class="git-badge" data-status={nodeGitChange.status}>{nodeGitChange.status.trim()}</span>
			{/if}
		</button>
	{/if}

	{#if node.is_dir && expanded}
		{#if creatingType}
			<div class="tree-node" style="padding-left: {(depth + 1) * 12}px">
				<div class="node-row" style="cursor: default; background: transparent;">
					<span class="arrow spacer"></span>
					{#if creatingType === 'file'}
						<File size={14} class="icon file-icon" />
					{:else}
						<Folder size={14} class="icon folder-icon" />
					{/if}
					<!-- svelte-ignore a11y_autofocus -->
					<input
						class="rename-input"
						bind:value={createName}
						onkeydown={commitCreate}
						onblur={commitCreate}
						autofocus
					/>
				</div>
			</div>
		{/if}
		{#each node.children as child}
			<FileTree node={child} depth={depth + 1} />
		{/each}
	{/if}
</div>

<style>
	.tree-node { width: 100%; }
	.node-row {
		display: flex; align-items: center; gap: 4px;
		width: 100%; padding: 4px 6px;
		background: none; border: none;
		color: var(--fg-muted); font-size: 13px;
		cursor: pointer; text-align: left; border-radius: 4px;
		white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
		transition: all var(--transition-fast);
	}
	.node-row:hover { 
		background-color: var(--bg-hover); 
		color: var(--fg-base);
		transform: translateX(2px);
	}
	.arrow { width: 14px; flex-shrink: 0; display: flex; align-items: center; }
	.spacer { display: inline-block; }
	.label { flex: 1; overflow: hidden; text-overflow: ellipsis; }
	:global(.icon) { flex-shrink: 0; }
	:global(.folder-icon) { color: var(--fg-accent); }
	:global(.file-icon) { color: var(--fg-muted); }

	/* Git Status */
	.git-modified { color: #e2c08d; }
	.git-untracked { color: #73c991; }
	.git-badge {
		font-size: 10px;
		font-weight: bold;
		margin-left: 6px;
		opacity: 0.8;
	}
	.git-badge[data-status="M"], .git-badge[data-status=" M"] { color: #e2c08d; }
	.git-badge[data-status="??"] { color: #73c991; }
	.git-badge[data-status="D"], .git-badge[data-status=" D"] { color: #f14c4c; }

	/* Context menu */
	.ctx-overlay {
		position: fixed; inset: 0; z-index: 999;
		background: transparent;
	}
	.ctx-menu {
		position: fixed; z-index: 1000;
		background: var(--bg-active);
		border: 1px solid var(--border-color);
		border-radius: 4px;
		box-shadow: 0 8px 24px rgba(0,0,0,0.4);
		padding: 4px;
		display: flex; flex-direction: column;
		min-width: 140px;
	}
	.ctx-menu button {
		display: flex; align-items: center; gap: 8px;
		padding: 6px 10px;
		background: none; border: none;
		color: var(--fg-base); font-size: 13px;
		cursor: pointer; text-align: left;
		border-radius: 3px; width: 100%;
	}
	.ctx-menu button:hover { background: var(--bg-selection); }
	.ctx-menu button.danger { color: var(--fg-error); }
	.rename-input {
		width: 100%;
		padding: 2px 6px;
		background: var(--bg-base);
		border: 1px solid var(--fg-accent);
		color: var(--fg-base);
		font-size: 13px;
		border-radius: 3px;
		outline: none;
		margin: 2px 0;
	}
</style>
