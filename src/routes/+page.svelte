<script lang="ts">
	import { onMount } from 'svelte';
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import { Folder, Search, GitBranch, Settings, Bot, TerminalSquare, X, Replace, ChevronDown, FilePlus, FolderPlus, RotateCw, Copy, Menu, MoreHorizontal, PanelLeft, PanelBottom, PanelRight, LayoutPanelLeft } from 'lucide-svelte';
	import Editor from '$lib/components/Editor.svelte';
	import TerminalComp from '$lib/components/Terminal.svelte';
	import FileTree from '$lib/components/FileTree.svelte';
	import AgentChat from '$lib/components/AgentChat.svelte';
	import SettingsPanel from '$lib/components/SettingsPanel.svelte';
	import CommandPalette from '$lib/components/CommandPalette.svelte';
	import DiffViewer from '$lib/components/DiffViewer.svelte';
	import FindReplace from '$lib/components/FindReplace.svelte';
	import TitlebarMenu, { type MenuItemType } from '$lib/components/TitlebarMenu.svelte';
	import PromptModal from '$lib/components/PromptModal.svelte';

	const appWindow = getCurrentWindow();
	import { invoke } from '@tauri-apps/api/core';

	import {
		fileTree, tabs, activeTabIndex, activeTab,
		closeTab, openFile, loadFileTree, loadSettings, refreshWorkspace,
		searchResults, searchWorkspace, loadGitStatus, 
		gitStatus, gitCommit, workspace, settings, checkShortcut, promptUser,
		createNewFile, openNativeFile, openNativeFolder, saveFileAs, saveActiveTab
	} from '$lib/store';

	// ─── Panel state ────────────────────────────────────────────────────────────
	let sidebarTab = $state<'explorer' | 'search' | 'replace' | 'git' | 'settings' | ''>('explorer');
	let showTerminal = $state(true);
	let showRightPanel = $state(false);
	let showPalette = $state(false);
	let isTerminalMaximized = $state(false);

	// ─── Titlebar Menus ─────────────────────────────────────────────────────────
	const menus: Record<string, MenuItemType[]> = {
		'File': [
			{ label: 'New Text File', shortcut: 'Ctrl+N', action: () => createNewFile() },
			{ label: 'New File...', shortcut: 'Ctrl+Alt+Windows+N' },
			{ label: 'New Window', shortcut: 'Ctrl+Shift+N' },
			{ label: 'New Window with Profile', submenu: [{ label: 'Default' }] },
			{ separator: true },
			{ label: 'Open File...', shortcut: 'Ctrl+O', action: () => openNativeFile() },
			{ label: 'Open Folder...', shortcut: 'Ctrl+K Ctrl+O', action: () => openNativeFolder() },
			{ label: 'Open Workspace from File...' },
			{ label: 'Open Recent', submenu: [{ label: 'potato' }] },
			{ separator: true },
			{ label: 'Add Folder to Workspace...' },
			{ label: 'Save Workspace As...' },
			{ label: 'Duplicate Workspace' },
			{ separator: true },
			{ label: 'Save', shortcut: 'Ctrl+S', action: () => { if ($activeTab) saveActiveTab($activeTab.content) } },
			{ label: 'Save As...', shortcut: 'Ctrl+Shift+S', action: () => saveFileAs() },
			{ label: 'Save All', shortcut: 'Ctrl+K S' },
			{ separator: true },
			{ label: 'Share', submenu: [{ label: 'Export' }] },
			{ separator: true },
			{ label: 'Auto Save' },
			{ label: 'Preferences', submenu: [{ label: 'Settings', shortcut: 'Ctrl+,' }] },
			{ separator: true },
			{ label: 'Revert File' },
			{ label: 'Close Editor', shortcut: 'Ctrl+F4', action: () => { closeTab($activeTabIndex) } },
			{ label: 'Close Folder', shortcut: 'Ctrl+K F' },
			{ label: 'Close Window', shortcut: 'Alt+F4', action: () => appWindow.close() },
			{ separator: true },
			{ label: 'Exit', action: () => appWindow.close() }
		],
		'Edit': [
			{ label: 'Undo', shortcut: 'Ctrl+Z' },
			{ label: 'Redo', shortcut: 'Ctrl+Y' },
			{ separator: true },
			{ label: 'Cut', shortcut: 'Ctrl+X' },
			{ label: 'Copy', shortcut: 'Ctrl+C' },
			{ label: 'Paste', shortcut: 'Ctrl+V' },
			{ separator: true },
			{ label: 'Find', shortcut: 'Ctrl+F', action: () => setSidebar('replace') },
			{ label: 'Replace', shortcut: 'Ctrl+H', action: () => setSidebar('replace') },
			{ separator: true },
			{ label: 'Find in Files', shortcut: 'Ctrl+Shift+F', action: () => setSidebar('search') },
			{ label: 'Replace in Files', shortcut: 'Ctrl+Shift+H', action: () => setSidebar('search') },
			{ separator: true },
			{ label: 'Toggle Line Comment', shortcut: 'Ctrl+/' },
			{ label: 'Toggle Block Comment', shortcut: 'Shift+Alt+A' },
			{ label: 'Emmet: Expand Abbreviation', shortcut: 'Tab' }
		],
		'Selection': [
			{ label: 'Select All', shortcut: 'Ctrl+A' },
			{ label: 'Expand Selection', shortcut: 'Shift+Alt+RightArrow' },
			{ label: 'Shrink Selection', shortcut: 'Shift+Alt+LeftArrow' },
			{ separator: true },
			{ label: 'Copy Line Up', shortcut: 'Shift+Alt+UpArrow' },
			{ label: 'Copy Line Down', shortcut: 'Shift+Alt+DownArrow' },
			{ label: 'Move Line Up', shortcut: 'Alt+UpArrow' },
			{ label: 'Move Line Down', shortcut: 'Alt+DownArrow' },
			{ label: 'Duplicate Selection' },
			{ separator: true },
			{ label: 'Add Cursor Above', shortcut: 'Ctrl+Alt+UpArrow' },
			{ label: 'Add Cursor Below', shortcut: 'Ctrl+Alt+DownArrow' },
			{ label: 'Add Cursors to Line Ends', shortcut: 'Shift+Alt+I' },
			{ label: 'Add Next Occurrence', shortcut: 'Ctrl+D' },
			{ label: 'Add Previous Occurrence' },
			{ label: 'Select All Occurrences' },
			{ separator: true },
			{ label: 'Switch to Ctrl+Click for Multi-Cursor' },
			{ label: 'Column Selection Mode' }
		],
		'View': [
			{ label: 'Command Palette...', shortcut: 'Ctrl+Shift+P', action: () => showPalette = true },
			{ label: 'Open View...' },
			{ separator: true },
			{ label: 'Appearance', submenu: [{ label: 'Full Screen' }] },
			{ label: 'Editor Layout', submenu: [{ label: 'Split Up' }] },
			{ separator: true },
			{ label: 'Explorer', shortcut: 'Ctrl+Shift+E', action: () => setSidebar('explorer') },
			{ label: 'Search', shortcut: 'Ctrl+Shift+F', action: () => setSidebar('search') },
			{ label: 'Source Control', shortcut: 'Ctrl+Shift+G G', action: () => setSidebar('git') },
			{ label: 'Run', shortcut: 'Ctrl+Shift+D' },
			{ label: 'Extensions', shortcut: 'Ctrl+Shift+X' },
			{ separator: true },
			{ label: 'Problems', shortcut: 'Ctrl+Shift+M' },
			{ label: 'Output', shortcut: 'Ctrl+Shift+U' },
			{ label: 'Debug Console', shortcut: 'Ctrl+Shift+Y' },
			{ label: 'Terminal', shortcut: 'Ctrl+`', action: () => showTerminal = !showTerminal },
			{ separator: true },
			{ label: 'Word Wrap', shortcut: 'Alt+Z' }
		],
		'Go': [
			{ label: 'Back', shortcut: 'Alt+LeftArrow' },
			{ label: 'Forward', shortcut: 'Alt+RightArrow' },
			{ label: 'Last Edit Location', shortcut: 'Ctrl+K Ctrl+Q' },
			{ separator: true },
			{ label: 'Switch Editor', submenu: [{ label: 'Next Editor' }] },
			{ label: 'Switch Group', submenu: [{ label: 'Next Group' }] },
			{ separator: true },
			{ label: 'Go to File...', shortcut: 'Ctrl+P', action: () => showPalette = true },
			{ label: 'Go to Symbol in Workspace...', shortcut: 'Ctrl+T' },
			{ separator: true },
			{ label: 'Go to Symbol in Editor...', shortcut: 'Ctrl+Shift+O' },
			{ label: 'Go to Definition', shortcut: 'F12' },
			{ label: 'Go to Declaration' },
			{ label: 'Go to Type Definition' },
			{ label: 'Go to Implementations', shortcut: 'Ctrl+F12' },
			{ label: 'Go to References', shortcut: 'Shift+F12' },
			{ separator: true },
			{ label: 'Go to Line/Column...', shortcut: 'Ctrl+G' },
			{ label: 'Go to Bracket', shortcut: 'Ctrl+Shift+\\' },
			{ separator: true },
			{ label: 'Next Problem', shortcut: 'F8' },
			{ label: 'Previous Problem', shortcut: 'Shift+F8' },
			{ separator: true },
			{ label: 'Next Change', shortcut: 'Alt+F3' },
			{ label: 'Previous Change', shortcut: 'Shift+Alt+F3' }
		],
		'Run': [
			{ label: 'Start Debugging', shortcut: 'F5' },
			{ label: 'Run Without Debugging', shortcut: 'Ctrl+F5' },
			{ label: 'Stop Debugging', shortcut: 'Shift+F5' },
			{ label: 'Restart Debugging', shortcut: 'Ctrl+Shift+F5' },
			{ separator: true },
			{ label: 'Open Configurations' },
			{ label: 'Add Configuration...' },
			{ separator: true },
			{ label: 'Step Over', shortcut: 'F10' },
			{ label: 'Step Into', shortcut: 'F11' },
			{ label: 'Step Out', shortcut: 'Shift+F11' },
			{ label: 'Continue', shortcut: 'F5' },
			{ separator: true },
			{ label: 'Toggle Breakpoint', shortcut: 'F9' },
			{ label: 'New Breakpoint', submenu: [{ label: 'Conditional Breakpoint...' }] },
			{ separator: true },
			{ label: 'Enable All Breakpoints' },
			{ label: 'Disable All Breakpoints' },
			{ label: 'Remove All Breakpoints' },
			{ separator: true },
			{ label: 'Install Additional Debuggers...' }
		],
		'Terminal': [
			{ label: 'New Terminal', shortcut: 'Ctrl+Shift+`' },
			{ label: 'Split Terminal', shortcut: 'Ctrl+Shift+5' },
			{ label: 'New Terminal Window', shortcut: 'Ctrl+Shift+Alt+`' },
			{ separator: true },
			{ label: 'Run Task...' },
			{ label: 'Run Build Task...', shortcut: 'Ctrl+Shift+B' },
			{ label: 'Run Active File' },
			{ label: 'Run Selected Text' },
			{ separator: true },
			{ label: 'Show Running Tasks...' },
			{ label: 'Restart Running Task...' },
			{ label: 'Terminate Task...' },
			{ separator: true },
			{ label: 'Configure Tasks...' },
			{ label: 'Configure Default Build Task...' }
		],
		'Help': [
			{ label: 'Welcome' },
			{ label: 'Show All Commands', shortcut: 'Ctrl+Shift+P', action: () => showPalette = true },
			{ label: 'Documentation' },
			{ label: 'Editor Playground' },
			{ label: 'Show Release Notes' },
			{ separator: true },
			{ label: 'Keyboard Shortcuts Reference', shortcut: 'Ctrl+K Ctrl+R' },
			{ label: 'Video Tutorials' },
			{ label: 'Tips and Tricks' },
			{ separator: true },
			{ label: 'Join Us on Social' },
			{ label: 'Search Feature Requests' },
			{ label: 'Report Issue' },
			{ separator: true },
			{ label: 'View License' },
			{ label: 'Privacy Statement' },
			{ separator: true },
			{ label: 'Toggle Developer Tools' },
			{ label: 'Open Process Explorer' },
			{ separator: true },
			{ label: 'Check for Updates...' },
			{ separator: true },
			{ label: 'About' }
		]
	};

	let openMenu = $state<string | null>(null);

	function toggleMenu(menuName: string, e: MouseEvent) {
		e.stopPropagation();
		openMenu = openMenu === menuName ? null : menuName;
	}

	function handleMenuEnter(menuName: string) {
		if (openMenu !== null && openMenu !== menuName) {
			openMenu = menuName;
		}
	}

	// ─── Git Diff state ──────────────────────────────────────────────────────────
	let diffFile = $state<string | null>(null); // relative path for diff

	// ─── Search ──────────────────────────────────────────────────────────────────
	let searchQuery = $state('');
	let searchTimeout: ReturnType<typeof setTimeout>;
	function onSearchInput() {
		clearTimeout(searchTimeout);
		searchTimeout = setTimeout(() => searchWorkspace(searchQuery), 300);
	}

	// ─── Workspace Actions ───────────────────────────────────────────────────────
	let rootTree = $state<any>(null);

	async function newFileInWorkspace() {
		if (rootTree) rootTree.startCreateFile();
	}

	async function newFolderInWorkspace() {
		if (rootTree) rootTree.startCreateFolder();
	}
	
	// Local refreshWorkspace was here, now imported from store

	// ─── Git ─────────────────────────────────────────────────────────────────────
	let commitMsg = $state('');
	async function doCommit() {
		if (!commitMsg.trim()) return;
		await gitCommit(commitMsg);
		commitMsg = '';
		await refreshWorkspace();
	}

	// ─── Lifecycle ───────────────────────────────────────────────────────────────
	onMount(async () => {
		await loadSettings();
		await refreshWorkspace();
	});

	function setSidebar(tab: typeof sidebarTab) {
		sidebarTab = sidebarTab === tab ? '' : tab;
	}

	// Keyboard shortcuts
	function onKeydown(e: KeyboardEvent) {
		const s = $settings.keybindings;
		
		if (checkShortcut(e, s['Toggle Integrated Terminal'])) {
			showTerminal = !showTerminal;
			e.preventDefault();
		} else if (checkShortcut(e, s['Toggle Side Bar'])) {
			sidebarTab = sidebarTab === 'explorer' ? '' : 'explorer';
			e.preventDefault();
		} else if (checkShortcut(e, s['Command Palette'])) {
			showPalette = !showPalette;
			e.preventDefault();
		} else if (checkShortcut(e, s['Replace'])) {
			sidebarTab = sidebarTab === 'search' ? 'explorer' : 'search';
			e.preventDefault();
		} else if (checkShortcut(e, s['Global Search'])) {
			sidebarTab = sidebarTab === 'search' ? 'explorer' : 'search';
			e.preventDefault();
		} else if (checkShortcut(e, s['Open Settings'])) {
			sidebarTab = sidebarTab === 'settings' ? 'explorer' : 'settings';
			e.preventDefault();
		} else if (checkShortcut(e, s['Start Debugging'])) { // Map Run to Start Debugging F5
			import('$lib/store').then(({ runActiveFile }) => runActiveFile());
			showTerminal = true;
			e.preventDefault();
		}
	}
</script>

<svelte:window onkeydown={onKeydown} />

<div class="app-window">
	<!-- Native VS Code style titlebar -->
	<div class="titlebar">
		<div class="titlebar-left">
			<img src="/favicon.png" alt="Logo" class="logo" />
			{#each Object.keys(menus) as menuName}
				<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
				<div 
					class="menu-item" 
					class:active={openMenu === menuName}
					onclick={(e) => toggleMenu(menuName, e)}
					onmouseenter={() => handleMenuEnter(menuName)}
					role="button"
					tabindex="0"
				>
					{menuName}
					{#if openMenu === menuName}
						<div class="menu-anchor">
							<TitlebarMenu 
								items={menus[menuName]} 
								onClose={() => openMenu = null} 
							/>
						</div>
					{/if}
				</div>
			{/each}
		</div>
		<div class="titlebar-center" data-tauri-drag-region>
			<button class="search-bar" onclick={() => showPalette = true}>
				<Search size={14} />
				<span>potato - Antigravity IDE{#if $activeTab} - {$activeTab.name}{/if}</span>
			</button>
		</div>
		<div class="titlebar-right">
			<div class="layout-controls">
				<button class="layout-btn" onclick={() => sidebarTab = sidebarTab ? '' : 'explorer'}><PanelLeft size={16} /></button>
				<button class="layout-btn" onclick={() => showTerminal = !showTerminal}><PanelBottom size={16} /></button>
				<button class="layout-btn" onclick={() => showRightPanel = !showRightPanel}><PanelRight size={16} /></button>
				<button class="layout-btn"><LayoutPanelLeft size={16} /></button>
			</div>
			<button class="window-control minimize" onclick={async () => { try { await appWindow.minimize(); } catch(e) { alert(e); } }} title="Minimize"><div class="line"></div></button>
			<button class="window-control maximize" onclick={async () => { try { await appWindow.toggleMaximize(); } catch(e) { alert(e); } }} title="Maximize"><div class="square"></div></button>
			<button class="window-control close" onclick={async () => { try { await appWindow.close(); } catch(e) { alert(e); } }} title="Close"><X size={16} /></button>
		</div>
	</div>

	<div class="ide">
		<!-- Activity Bar -->
		<nav class="activity-bar">
			<div class="top-icons">
				<button class:active={sidebarTab === 'explorer'} title="Explorer (Ctrl+Shift+E)"
					onclick={() => setSidebar('explorer')}>
					<Folder size={22} strokeWidth={1.5} />
				</button>
				<button class:active={sidebarTab === 'search'} title="Search & Replace (Ctrl+Shift+F)"
					onclick={() => setSidebar('search')}>
					<Search size={22} strokeWidth={1.5} />
				</button>
				<button class:active={sidebarTab === 'git'} title="Source Control (Ctrl+Shift+G)"
					onclick={() => setSidebar('git')}>
					<GitBranch size={22} strokeWidth={1.5} />
					{#if $gitStatus.changes.length > 0}
						<span class="badge">{$gitStatus.changes.length}</span>
					{/if}
				</button>
			</div>
			<div class="bottom-icons">
				<button class:active={showTerminal} title="Toggle Terminal (Ctrl+`)"
					onclick={() => showTerminal = !showTerminal}>
					<TerminalSquare size={22} strokeWidth={1.5} />
				</button>
				<button class:active={showRightPanel} title="Agent Chat (Ctrl+Shift+A)"
					onclick={() => showRightPanel = !showRightPanel}>
					<Bot size={22} strokeWidth={1.5} />
				</button>
				<button class:active={sidebarTab === 'settings'} title="Settings"
					onclick={() => setSidebar('settings')}>
					<Settings size={22} strokeWidth={1.5} />
				</button>
			</div>
		</nav>

		<!-- Sidebar -->
		{#if sidebarTab !== ''}
			<aside class="sidebar">
			{#if sidebarTab === 'explorer'}
					<div class="sidebar-header vs-explorer-header">
						<span>Explorer</span>
						<div class="header-actions">
							<div class="action-btn"><MoreHorizontal size={14} /></div>
						</div>
					</div>
					<div class="sidebar-sub-header">
						<div class="ws-title">
							<ChevronDown size={14} />
							{#if $workspace}<span class="ws-name">{$workspace.split(/[\\/]/).pop()}</span>{/if}
						</div>
						<div class="ws-actions">
							<button class="action-btn" title="New File" onclick={newFileInWorkspace}><FilePlus size={14} /></button>
							<button class="action-btn" title="New Folder" onclick={newFolderInWorkspace}><FolderPlus size={14} /></button>
							<button class="action-btn" title="Refresh" onclick={refreshWorkspace}><RotateCw size={14} /></button>
							<button class="action-btn" title="Collapse All" onclick={refreshWorkspace}><Copy size={14} /></button>
						</div>
					</div>
					<div class="sidebar-body">
					{#if $fileTree}
						<FileTree bind:this={rootTree} node={$fileTree} depth={0} />
					{:else}
						<div class="sidebar-empty">Loading...</div>
					{/if}
				</div>

			{:else if sidebarTab === 'search'}
				<FindReplace />

			{:else if sidebarTab === 'git'}
				<div class="sidebar-header">
					SOURCE CONTROL
					{#if $gitStatus.branch}<span class="branch-name"> ⎇ {$gitStatus.branch}</span>{/if}
				</div>
				<div class="sidebar-body">
					<div class="git-changes">
						{#each $gitStatus.changes as c}
							<div class="git-change">
								<span class="git-status" data-status={c.status}>{c.status}</span>
								<button class="git-path-btn" onclick={() => diffFile = c.path}>{c.path}</button>
							</div>
						{/each}
						{#if $gitStatus.changes.length === 0}
							<div class="sidebar-empty">No changes.</div>
						{/if}
					</div>
					<div class="commit-area">
						<textarea
							class="commit-input"
							placeholder="Commit message..."
							bind:value={commitMsg}
							rows={3}
						></textarea>
						<button class="commit-btn" onclick={doCommit} disabled={!commitMsg.trim()}>
							Commit All
						</button>
					</div>
				</div>

			{:else if sidebarTab === 'settings'}
				<SettingsPanel onClose={() => sidebarTab = ''} />
			{/if}
		</aside>
	{/if}

	<!-- Main Area -->
	<main class="main">
		<!-- Tabs Bar -->
		<div class="tabs-bar">
			<div class="tabs-list">
				{#each $tabs as tab, i}
					<div
						class="tab"
						role="button"
						tabindex="0"
						class:active={i === $activeTabIndex}
						onclick={() => activeTabIndex.set(i)}
						onkeydown={(e) => e.key === 'Enter' && activeTabIndex.set(i)}
					>
						<span class="tab-name">{tab.name}{tab.isDirty ? ' ●' : ''}</span>
						<button class="tab-close" type="button" aria-label="Close tab" onclick={(e) => { e.stopPropagation(); closeTab(i); }}>
							<X size={12} />
						</button>
					</div>
				{/each}
				{#if $tabs.length === 0}
					<div class="tabs-placeholder">Open a file from the Explorer</div>
				{/if}
			</div>
			{#if $activeTab}
			<div class="tabs-actions">
				<span class="language-badge">{$activeTab.language}</span>
				<button class="run-btn" title="Run Active File (F5)" onclick={() => { import('$lib/store').then(({ runActiveFile }) => runActiveFile()); showTerminal = true; }}>
					▶ Run
				</button>
			</div>
			{/if}
		</div>

		<!-- Editor -->
		<div class="editor-wrap">
			{#if $tabs.length > 0}
				<Editor />
			{:else}
				<div class="welcome">
					<div class="welcome-logo">🥔</div>
					<h2>Potato IDE</h2>
					<p>Open a file from the Explorer to start editing</p>
					<p class="hint">Ctrl+P → Files &nbsp;|&nbsp; Ctrl+` → Terminal &nbsp;|&nbsp; Ctrl+Shift+A → Agent</p>
				</div>
			{/if}
		</div>

		<!-- Terminal -->
		{#if showTerminal}
			<div class="terminal-panel" class:maximized={isTerminalMaximized}>
				<div class="terminal-body">
					<TerminalComp 
						onClose={() => showTerminal = false} 
						onMaximize={() => isTerminalMaximized = !isTerminalMaximized} 
					/>
				</div>
			</div>
		{/if}
	</main>

	<!-- Right Panel (Agent Chat) -->
	{#if showRightPanel}
		<div class="right-panel">
			<AgentChat />
		</div>
	{/if}
</div>
</div>

<!-- Command Palette (rendered outside ide div so z-index works cleanly) -->
<CommandPalette bind:isOpen={showPalette} />
<PromptModal />

<!-- Git Diff Modal -->
{#if diffFile}
	<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
	<div class="diff-overlay" onclick={() => diffFile = null} role="button" tabindex="0">
		<div class="diff-modal" onclick={(e) => e.stopPropagation()} role="dialog" tabindex="-1">
			<div class="diff-header">
				<span>DIFF: {diffFile}</span>
				<button class="diff-close" onclick={() => diffFile = null}>✕</button>
			</div>
			<div class="diff-body">
				<DiffViewer path={diffFile} currentContent={''} />
			</div>
		</div>
	</div>
{/if}

<style>
	:global(body) {
		margin: 0;
		font-family: var(--font-sans);
		background-color: var(--bg-base);
		color: var(--fg-base);
	}
	:global(*) { box-sizing: border-box; }

	.app-window {
		display: flex;
		flex-direction: column;
		width: 100vw;
		height: 100vh;
		overflow: hidden;
		background-color: var(--bg-base);
	}

	/* Titlebar */
	.titlebar {
		height: 30px;
		background-color: var(--bg-panel);
		display: flex;
		justify-content: space-between;
		align-items: center;
		border-bottom: 1px solid var(--border-color);
		user-select: none;
		flex-shrink: 0;
	}
	.titlebar-left {
		display: flex;
		align-items: center;
		padding-left: 8px;
		gap: 4px;
		flex-shrink: 0;
	}
	.logo {
		width: 16px;
		height: 16px;
		margin-right: 8px;
	}
	.menu-item {
		font-size: 13px;
		color: var(--fg-muted);
		padding: 4px 10px;
		border-radius: 6px;
		cursor: pointer;
		position: relative;
		transition: background-color var(--transition-fast), color var(--transition-fast);
	}
	.menu-item:hover, .menu-item.active {
		color: var(--fg-base);
		background-color: var(--bg-hover);
	}
	.menu-anchor {
		position: absolute;
		top: 100%;
		left: 0;
		z-index: 9999;
	}
	.titlebar-center {
		flex: 1;
		display: flex;
		justify-content: center;
		align-items: center;
		min-width: 0;
		padding: 0 16px;
	}
	.search-bar {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		background-color: rgba(255, 255, 255, 0.08);
		border: 1px solid transparent;
		border-radius: 6px;
		padding: 4px 16px;
		width: 100%;
		max-width: 500px;
		color: var(--fg-muted);
		font-size: 12px;
		cursor: pointer;
		transition: all var(--transition-fast);
		min-width: 0;
	}
	.search-bar span {
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.search-bar:hover {
		background-color: var(--bg-hover);
		border-color: var(--border-color);
		color: var(--fg-base);
		box-shadow: var(--shadow-sm);
	}
	.layout-controls {
		display: flex;
		align-items: center;
		gap: 4px;
		margin-right: 16px;
	}
	.layout-btn {
		background: none;
		border: none;
		color: var(--fg-muted);
		cursor: pointer;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 6px;
		border-radius: 6px;
		transition: all var(--transition-fast);
	}
	.layout-btn:hover {
		color: var(--fg-base);
		background-color: var(--bg-hover);
		transform: translateY(-1px);
	}
	.titlebar-right {
		display: flex;
		align-items: center;
		height: 100%;
		flex-shrink: 0;
	}
	.window-control {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 46px;
		height: 100%;
		color: var(--fg-muted);
		background: transparent;
		border: none;
		outline: none;
		cursor: pointer;
		transition: background-color var(--transition-fast), color var(--transition-fast);
	}
	.window-control:hover {
		background-color: var(--bg-hover);
		color: var(--fg-base);
	}
	.window-control.close:hover {
		background-color: #e81123;
		color: white;
	}
	.window-control .line { width: 10px; height: 1px; background-color: currentColor; }
	.window-control .square { width: 10px; height: 10px; border: 1px solid currentColor; }

	.ide {
		display: flex;
		flex: 1;
		overflow: hidden;
	}

	/* Activity Bar */
	.activity-bar {
		width: 48px;
		background-color: var(--bg-panel);
		border-right: 1px solid var(--border-color);
		display: flex;
		flex-direction: column;
		justify-content: space-between;
		align-items: center;
		padding: 8px 0;
	}
	.activity-bar button {
		background: none;
		border: none;
		color: var(--fg-muted);
		cursor: pointer;
		padding: 12px 10px;
		position: relative;
		display: flex;
		justify-content: center;
		align-items: center;
		width: 100%;
		transition: color var(--transition-fast), transform var(--transition-fast);
	}
	.activity-bar button:hover { 
		color: var(--fg-base); 
	}
	.activity-bar button:active {
		transform: scale(0.95);
	}
	.activity-bar button.active {
		color: var(--fg-base);
	}
	.activity-bar button.active::before {
		content: '';
		position: absolute;
		left: 0;
		top: 10%;
		height: 80%;
		width: 3px;
		background-color: var(--fg-accent);
		border-radius: 0 4px 4px 0;
	}
	.badge {
		position: absolute;
		bottom: 4px;
		right: 4px;
		background-color: var(--fg-accent);
		color: var(--bg-base);
		font-size: 9px;
	}

	.vs-explorer-header {
		padding: 10px 16px 4px 20px;
		text-transform: none;
		font-weight: 400;
		font-size: 11px;
	}
	.header-actions, .ws-actions {
		display: flex;
		gap: 4px;
		opacity: 0;
		transition: opacity 0.2s;
	}
	.sidebar:hover .header-actions,
	.sidebar-sub-header:hover .ws-actions {
		opacity: 1;
	}
	.action-btn {
		background: none;
		border: none;
		outline: none;
		cursor: pointer;
		padding: 4px;
		border-radius: 4px;
		display: flex;
		align-items: center;
		justify-content: center;
		color: var(--fg-muted);
		transition: all 0.2s;
	}
	.action-btn:hover {
		background-color: rgba(255, 255, 255, 0.1);
		color: var(--fg-base);
	}
	.sidebar-sub-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 4px 12px 4px 4px;
		cursor: pointer;
	}
	.ws-title {
		display: flex;
		align-items: center;
		gap: 2px;
		font-weight: 700;
		font-size: 11px;
		color: var(--fg-base);
	}
	.ws-name, .branch-name {
		color: var(--fg-base);
		font-weight: 700;
		font-size: 11px;
		text-transform: uppercase;
	}

	/* ─── Sidebar ──────────────────────────────────────────────── */
	.sidebar {
		width: 260px;
		background-color: var(--bg-panel);
		border-right: 1px solid var(--border-color);
		display: flex;
		flex-direction: column;
		flex-shrink: 0;
		box-shadow: var(--shadow-md);
		z-index: 10;
	}
	.sidebar-header {
		padding: 12px 16px;
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.5px;
		color: var(--fg-muted);
		display: flex;
		justify-content: space-between;
		align-items: center;
	}
	.ws-name, .branch-name {
		color: var(--fg-accent);
		font-weight: 400;
		font-size: 11px;
	}
	.sidebar-body {
		flex: 1;
		overflow-y: auto;
		padding: 4px 0;
	}
	.sidebar-empty {
		padding: 16px;
		font-size: 12px;
		color: var(--fg-muted);
		text-align: center;
	}

	/* Git */
	.git-changes { padding: 8px; display: flex; flex-direction: column; gap: 4px; }
	.git-change { display: flex; gap: 8px; font-size: 12px; padding: 2px 0; }
	.git-status { font-family: var(--font-mono); font-weight: 700; }
	.git-status[data-status="M"] { color: var(--fg-accent); }
	.git-status[data-status="A"] { color: #98c379; }
	.git-status[data-status="D"] { color: var(--fg-error); }
	.git-status[data-status="??"] { color: var(--fg-muted); }
	.commit-area { padding: 8px; display: flex; flex-direction: column; gap: 8px; }
	.commit-input {
		width: 100%;
		background-color: var(--bg-base);
		border: 1px solid var(--border-color);
		color: var(--fg-base);
		padding: 6px 10px;
		border-radius: 4px;
		font-family: var(--font-sans);
		font-size: 12px;
		resize: vertical;
		outline: none;
	}
	.commit-input:focus { border-color: var(--fg-accent); }
	.commit-btn {
		padding: 6px 12px;
		background-color: var(--fg-accent);
		border: none;
		color: white;
		border-radius: 4px;
		cursor: pointer;
		font-size: 12px;
	}
	.commit-btn:disabled { opacity: 0.4; cursor: not-allowed; }

	/* ─── Main ─────────────────────────────────────────────────── */
	.main {
		flex: 1;
		display: flex;
		flex-direction: column;
		min-width: 0;
		overflow: hidden;
	}

	/* Tabs */
	.tabs-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		background-color: var(--bg-panel);
		height: 35px;
		flex-shrink: 0;
		padding-right: 8px;
		overflow: hidden;
	}
	.tabs-list {
		display: flex;
		height: 100%;
		overflow-x: auto;
		overflow-y: hidden;
		flex: 1;
	}
	/* Hide scrollbar for tabs list */
	.tabs-list::-webkit-scrollbar {
		display: none;
	}
	
	.tabs-actions {
		display: flex;
		align-items: center;
		gap: 12px;
		padding-left: 12px;
		border-left: 1px solid var(--border-color);
	}
	
	.language-badge {
		font-size: 11px;
		color: var(--fg-muted);
		text-transform: uppercase;
		letter-spacing: 0.5px;
		background: rgba(255, 255, 255, 0.05);
		padding: 2px 6px;
		border-radius: 4px;
	}
	
	.run-btn {
		display: flex;
		align-items: center;
		background: none;
		border: none;
		color: #98c379; /* Green run color */
		font-size: 12px;
		cursor: pointer;
		padding: 4px 8px;
		border-radius: 4px;
		transition: background-color var(--transition-fast);
	}
	.run-btn:hover {
		background-color: rgba(152, 195, 121, 0.15);
	}

	.tab {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 8px 14px;
		background-color: var(--bg-panel);
		border: none;
		border-right: 1px solid var(--border-color);
		color: var(--fg-muted);
		font-size: 13px;
		cursor: pointer;
		white-space: nowrap;
		flex-shrink: 0;
	}
	.tab:hover { background-color: var(--bg-active); color: var(--fg-base); }
	.tab.active {
		background-color: var(--bg-base);
		color: var(--fg-base);
		border-top: 1px solid var(--fg-accent);
	}
	.tab-close {
		display: flex;
		align-items: center;
		opacity: 0.5;
		margin-left: 2px;
		background: none;
		border: none;
		color: inherit;
		cursor: pointer;
		padding: 2px;
	}
	.tab-close:hover { opacity: 1; color: var(--fg-error); }
	.tabs-placeholder {
		padding: 8px 16px;
		font-size: 12px;
		color: var(--fg-muted);
	}

	/* Editor */
	.editor-wrap {
		flex: 1;
		min-height: 0;
		background-color: var(--bg-base);
		position: relative;
		overflow: hidden;
	}
	.welcome {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		gap: 12px;
		color: var(--fg-muted);
		user-select: none;
	}
	.welcome-logo { font-size: 48px; }
	.welcome h2 { color: var(--fg-base); font-size: 20px; margin: 0; }
	.welcome p { font-size: 13px; }
	.welcome .hint { font-size: 11px; font-family: var(--font-mono); color: var(--fg-muted); }

	/* Terminal */
	.terminal-panel {
		height: 260px;
		min-height: 100px;
		flex-shrink: 0;
		border-top: 1px solid var(--border-color);
		background-color: var(--bg-panel);
		display: flex;
		flex-direction: column;
	}
	.terminal-panel.maximized {
		height: 100%;
		flex: 1;
		min-height: 100%;
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		z-index: 100;
	}

	.terminal-body {
		flex: 1;
		overflow: hidden;
	}

	/* ─── Right Panel ──────────────────────────────────────────── */
	.right-panel {
		width: 340px;
		flex-shrink: 0;
		border-left: 1px solid var(--border-color);
		display: flex;
		flex-direction: column;
		overflow: hidden;
	}

	/* ─── Git path button ──────────────────────────────────────── */
	.git-path-btn {
		background: none;
		border: none;
		color: var(--fg-base);
		font-family: var(--font-mono);
		font-size: 12px;
		cursor: pointer;
		text-align: left;
		padding: 0;
		text-decoration: underline;
		text-decoration-color: var(--border-color);
	}
	.git-path-btn:hover { color: var(--fg-accent); }

	/* ─── Diff Modal ───────────────────────────────────────────── */
	.diff-overlay {
		position: fixed;
		inset: 0;
		z-index: 900;
		background: rgba(0,0,0,0.6);
		display: flex;
		align-items: center;
		justify-content: center;
	}
	.diff-modal {
		width: 90vw;
		height: 80vh;
		background: var(--bg-panel);
		border: 1px solid var(--border-color);
		border-radius: 6px;
		display: flex;
		flex-direction: column;
		overflow: hidden;
		box-shadow: 0 24px 64px rgba(0,0,0,0.5);
	}
	.diff-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 8px 16px;
		font-size: 12px;
		font-family: var(--font-mono);
		color: var(--fg-muted);
		border-bottom: 1px solid var(--border-color);
		flex-shrink: 0;
	}
	.diff-close {
		background: none;
		border: none;
		color: var(--fg-muted);
		cursor: pointer;
		font-size: 16px;
		padding: 2px 6px;
	}
	.diff-close:hover { color: var(--fg-error); }
	.diff-body { flex: 1; overflow: hidden; }
</style>
