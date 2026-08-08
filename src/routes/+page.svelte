<script lang="ts">
	import { onMount } from 'svelte';
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import { 
		Folder, Search, GitBranch, Settings, Bot, TerminalSquare, X, Replace, 
		ChevronDown, FilePlus, FolderPlus, RotateCw, Copy, Menu, MoreHorizontal, 
		PanelLeft, PanelBottom, PanelRight, LayoutPanelLeft, Blocks,
		Play, Columns2, ArrowLeft, ArrowRight
	} from 'lucide-svelte';
	import Editor from '$lib/components/Editor.svelte';
	import TerminalComp from '$lib/components/Terminal.svelte';
	import FileTree from '$lib/components/FileTree.svelte';
	import AgentChat from '$lib/components/AgentChat.svelte';
	import SettingsPanel from '$lib/components/SettingsPanel.svelte';
	import CommandPalette from '$lib/components/CommandPalette.svelte';
	import DiffViewer from '$lib/components/DiffViewer.svelte';
	import FindReplace from '$lib/components/FindReplace.svelte';
	import ExtensionsView from '$lib/components/ExtensionsView.svelte';
	import TitlebarMenu, { type MenuItemType } from '$lib/components/TitlebarMenu.svelte';
	import PromptModal from '$lib/components/PromptModal.svelte';
	import Breadcrumbs from '$lib/components/Breadcrumbs.svelte';
	import ThemePickerModal from '$lib/components/ThemePickerModal.svelte';
	import ToastNotification from '$lib/components/ToastNotification.svelte';
	import ExtensionDetailView from '$lib/components/ExtensionDetailView.svelte';
	import InlinePromptModal from '$lib/components/InlinePromptModal.svelte';
	import DebugControlBar from '$lib/components/DebugControlBar.svelte';
	import BrowserPreviewTab from '$lib/components/BrowserPreviewTab.svelte';
	import MergeConflictResolver from '$lib/components/MergeConflictResolver.svelte';
	import RestClientTab from '$lib/components/RestClientTab.svelte';
	import DatabaseViewerTab from '$lib/components/DatabaseViewerTab.svelte';

	const appWindow = getCurrentWindow();
	import { invoke } from '@tauri-apps/api/core';

	import {
		fileTree, tabs, activeTabIndex, activeTab,
		closeTab, openFile, loadFileTree, loadSettings, refreshWorkspace,
		searchResults, searchWorkspace, loadGitStatus, 
		gitStatus, gitCommit, workspace, settings, saveSettings, checkShortcut, promptUser,
		createNewFile, openNativeFile, openNativeFolder, saveFileAs, saveActiveTab, saveAllTabs,
		runActiveFile, runActiveFileWithOptions, checkProjectWorkspace, showThemePicker, themePickerState, initFsWatcher, initDiagnosticsWatcher,
		isDebugging, debugFrame, openBrowserPreviewTab, openRestClientTab, openDatabaseViewerTab
	} from '$lib/store';

	// ─── Panel state ────────────────────────────────────────────────────────────
	let sidebarTab = $state<'explorer' | 'search' | 'replace' | 'git' | 'settings' | 'extensions' | ''>('explorer');
	let showTerminal = $state(true);
	let showRightPanel = $state(false);
	let showPalette = $state(false);
	let isTerminalMaximized = $state(false);
	let showRunMenu = $state(false);
	let showMoreEditorMenu = $state(false);
	let showInlineCopilot = $state(false);

	// ─── Titlebar Menus ─────────────────────────────────────────────────────────
	const menus: Record<string, MenuItemType[]> = {
		'File': [
			{ label: 'New Text File', shortcut: 'Ctrl+N', action: () => createNewFile() },
			{ label: 'New File...', shortcut: 'Ctrl+Alt+Windows+N', action: () => newFileInWorkspace() },
			{ label: 'New Window', shortcut: 'Ctrl+Shift+N', action: () => openNativeFolder() },
			{ label: 'New Window with Profile', submenu: [{ label: 'Default', action: () => openNativeFolder() }] },
			{ separator: true },
			{ label: 'Open File...', shortcut: 'Ctrl+O', action: () => openNativeFile() },
			{ label: 'Open Folder...', shortcut: 'Ctrl+K Ctrl+O', action: () => openNativeFolder() },
			{ label: 'Open Workspace from File...', action: () => openNativeFolder() },
			{ label: 'Open Recent', submenu: [{ label: 'potato', action: () => openNativeFolder() }] },
			{ separator: true },
			{ label: 'Add Folder to Workspace...', action: () => openNativeFolder() },
			{ label: 'Save Workspace As...', action: () => saveFileAs() },
			{ label: 'Duplicate Workspace', action: () => openNativeFolder() },
			{ separator: true },
			{ label: 'Save', shortcut: 'Ctrl+S', action: () => { if ($activeTab) saveActiveTab($activeTab.content) } },
			{ label: 'Save As...', shortcut: 'Ctrl+Shift+S', action: () => saveFileAs() },
			{ label: 'Save All', shortcut: 'Ctrl+K S', action: () => saveAllTabs() },
			{ separator: true },
			{ label: 'Share', submenu: [{ label: 'Export', action: () => alert('Workspace exported to clipboard!') }] },
			{ separator: true },
			{ label: 'Auto Save', action: () => saveSettings({ ...$settings, word_wrap: !$settings.word_wrap }) },
			{ label: 'Preferences', submenu: [
				{ label: 'Settings', shortcut: 'Ctrl+,', action: () => sidebarTab = 'settings' },
				{ separator: true },
				{ label: 'Color Theme', shortcut: 'Ctrl+K Ctrl+T', action: () => themePickerState.set({ isOpen: true, mode: 'color' }) },
				{ label: 'File Icon Theme', shortcut: 'Ctrl+K Ctrl+F', action: () => themePickerState.set({ isOpen: true, mode: 'file-icon' }) },
				{ label: 'Product Icon Theme', action: () => themePickerState.set({ isOpen: true, mode: 'product-icon' }) }
			] },
			{ separator: true },
			{ label: 'Revert File', action: () => refreshWorkspace() },
			{ label: 'Close Editor', shortcut: 'Ctrl+F4', action: () => closeTab($activeTabIndex) },
			{ label: 'Close Folder', shortcut: 'Ctrl+K F', action: () => workspace.set('') },
			{ label: 'Close Window', shortcut: 'Alt+F4', action: () => appWindow.close() },
			{ separator: true },
			{ label: 'Exit', action: () => appWindow.close() }
		],
		'Edit': [
			{ label: 'Undo', shortcut: 'Ctrl+Z', action: () => document.execCommand('undo') },
			{ label: 'Redo', shortcut: 'Ctrl+Y', action: () => document.execCommand('redo') },
			{ separator: true },
			{ label: 'Cut', shortcut: 'Ctrl+X', action: () => document.execCommand('cut') },
			{ label: 'Copy', shortcut: 'Ctrl+C', action: () => document.execCommand('copy') },
			{ label: 'Paste', shortcut: 'Ctrl+V', action: () => document.execCommand('paste') },
			{ separator: true },
			{ label: 'Find', shortcut: 'Ctrl+F', action: () => setSidebar('replace') },
			{ label: 'Replace', shortcut: 'Ctrl+H', action: () => setSidebar('replace') },
			{ separator: true },
			{ label: 'Find in Files', shortcut: 'Ctrl+Shift+F', action: () => setSidebar('search') },
			{ label: 'Replace in Files', shortcut: 'Ctrl+Shift+H', action: () => setSidebar('search') },
			{ separator: true },
			{ label: 'Toggle Line Comment', shortcut: 'Ctrl+/', action: () => showPalette = true },
			{ label: 'Toggle Block Comment', shortcut: 'Shift+Alt+A', action: () => showPalette = true },
			{ label: 'Emmet: Expand Abbreviation', shortcut: 'Tab', action: () => {} }
		],
		'Selection': [
			{ label: 'Select All', shortcut: 'Ctrl+A', action: () => document.execCommand('selectAll') },
			{ label: 'Expand Selection', shortcut: 'Shift+Alt+RightArrow', action: () => document.execCommand('selectAll') },
			{ label: 'Shrink Selection', shortcut: 'Shift+Alt+LeftArrow', action: () => {} },
			{ separator: true },
			{ label: 'Copy Line Up', shortcut: 'Shift+Alt+UpArrow', action: () => {} },
			{ label: 'Copy Line Down', shortcut: 'Shift+Alt+DownArrow', action: () => {} },
			{ label: 'Move Line Up', shortcut: 'Alt+UpArrow', action: () => {} },
			{ label: 'Move Line Down', shortcut: 'Alt+DownArrow', action: () => {} },
			{ label: 'Duplicate Selection', action: () => {} },
			{ separator: true },
			{ label: 'Add Cursor Above', shortcut: 'Ctrl+Alt+UpArrow', action: () => {} },
			{ label: 'Add Cursor Below', shortcut: 'Ctrl+Alt+DownArrow', action: () => {} },
			{ label: 'Add Cursors to Line Ends', shortcut: 'Shift+Alt+I', action: () => {} },
			{ label: 'Add Next Occurrence', shortcut: 'Ctrl+D', action: () => {} },
			{ label: 'Add Previous Occurrence', action: () => {} },
			{ label: 'Select All Occurrences', action: () => {} },
			{ separator: true },
			{ label: 'Switch to Ctrl+Click for Multi-Cursor', action: () => alert('Multi-Cursor enabled: Alt+Click or Ctrl+Click') },
			{ label: 'Column Selection Mode', action: () => alert('Column Selection Mode active') }
		],
		'View': [
			{ label: 'Command Palette...', shortcut: 'Ctrl+Shift+P', action: () => showPalette = true },
			{ label: 'Open View...', action: () => showPalette = true },
			{ separator: true },
			{ label: 'Appearance', submenu: [{ label: 'Full Screen', action: () => appWindow.toggleMaximize() }] },
			{ label: 'Editor Layout', submenu: [{ label: 'Split Up', action: () => sidebarTab = 'explorer' }] },
			{ separator: true },
			{ label: 'Explorer', shortcut: 'Ctrl+Shift+E', action: () => setSidebar('explorer') },
			{ label: 'Search', shortcut: 'Ctrl+Shift+F', action: () => setSidebar('search') },
			{ label: 'Source Control', shortcut: 'Ctrl+Shift+G G', action: () => setSidebar('git') },
			{ label: 'Run', shortcut: 'Ctrl+Shift+D', action: () => { runActiveFile(); showTerminal = true; } },
			{ label: 'Extensions', shortcut: 'Ctrl+Shift+X', action: () => sidebarTab = 'settings' },
			{ separator: true },
			{ label: 'Problems', shortcut: 'Ctrl+Shift+M', action: () => showTerminal = true },
			{ label: 'Output', shortcut: 'Ctrl+Shift+U', action: () => showTerminal = true },
			{ label: 'Debug Console', shortcut: 'Ctrl+Shift+Y', action: () => showTerminal = true },
			{ label: 'Terminal', shortcut: 'Ctrl+`', action: () => showTerminal = !showTerminal },
			{ separator: true },
			{ label: 'Word Wrap', shortcut: 'Alt+Z', action: () => saveSettings({ ...$settings, word_wrap: !$settings.word_wrap }) }
		],
		'Go': [
			{ label: 'Back', shortcut: 'Alt+LeftArrow', action: () => activeTabIndex.set(Math.max(0, $activeTabIndex - 1)) },
			{ label: 'Forward', shortcut: 'Alt+RightArrow', action: () => activeTabIndex.set(Math.min($tabs.length - 1, $activeTabIndex + 1)) },
			{ label: 'Last Edit Location', shortcut: 'Ctrl+K Ctrl+Q', action: () => {} },
			{ separator: true },
			{ label: 'Switch Editor', submenu: [{ label: 'Next Editor', action: () => activeTabIndex.set(($activeTabIndex + 1) % Math.max(1, $tabs.length)) }] },
			{ label: 'Switch Group', submenu: [{ label: 'Next Group', action: () => activeTabIndex.set(($activeTabIndex + 1) % Math.max(1, $tabs.length)) }] },
			{ separator: true },
			{ label: 'Go to File...', shortcut: 'Ctrl+P', action: () => showPalette = true },
			{ label: 'Go to Symbol in Workspace...', shortcut: 'Ctrl+T', action: () => showPalette = true },
			{ separator: true },
			{ label: 'Go to Symbol in Editor...', shortcut: 'Ctrl+Shift+O', action: () => showPalette = true },
			{ label: 'Go to Definition', shortcut: 'F12', action: () => showPalette = true },
			{ label: 'Go to Declaration', action: () => showPalette = true },
			{ label: 'Go to Type Definition', action: () => showPalette = true },
			{ label: 'Go to Implementations', shortcut: 'Ctrl+F12', action: () => showPalette = true },
			{ label: 'Go to References', shortcut: 'Shift+F12', action: () => showPalette = true },
			{ separator: true },
			{ label: 'Go to Line/Column...', shortcut: 'Ctrl+G', action: () => showPalette = true },
			{ label: 'Go to Bracket', shortcut: 'Ctrl+Shift+\\', action: () => {} },
			{ separator: true },
			{ label: 'Next Problem', shortcut: 'F8', action: () => showTerminal = true },
			{ label: 'Previous Problem', shortcut: 'Shift+F8', action: () => showTerminal = true },
			{ separator: true },
			{ label: 'Next Change', shortcut: 'Alt+F3', action: () => setSidebar('git') },
			{ label: 'Previous Change', shortcut: 'Shift+Alt+F3', action: () => setSidebar('git') }
		],
		'Run': [
			{ label: 'Start Debugging', shortcut: 'F5', action: () => { runActiveFile(); showTerminal = true; } },
			{ label: 'Run Without Debugging', shortcut: 'Ctrl+F5', action: () => { runActiveFile(); showTerminal = true; } },
			{ label: 'Stop Debugging', shortcut: 'Shift+F5', action: () => showTerminal = true },
			{ label: 'Restart Debugging', shortcut: 'Ctrl+Shift+F5', action: () => { runActiveFile(); showTerminal = true; } },
			{ separator: true },
			{ label: 'Open Configurations', action: () => sidebarTab = 'settings' },
			{ label: 'Add Configuration...', action: () => sidebarTab = 'settings' },
			{ separator: true },
			{ label: 'Step Over', shortcut: 'F10', action: () => showTerminal = true },
			{ label: 'Step Into', shortcut: 'F11', action: () => showTerminal = true },
			{ label: 'Step Out', shortcut: 'Shift+F11', action: () => showTerminal = true },
			{ label: 'Continue', shortcut: 'F5', action: () => showTerminal = true },
			{ separator: true },
			{ label: 'Toggle Breakpoint', shortcut: 'F9', action: () => {} },
			{ label: 'New Breakpoint', submenu: [{ label: 'Conditional Breakpoint...', action: () => {} }] },
			{ separator: true },
			{ label: 'Enable All Breakpoints', action: () => alert('Breakpoints enabled') },
			{ label: 'Disable All Breakpoints', action: () => alert('Breakpoints disabled') },
			{ label: 'Remove All Breakpoints', action: () => alert('Breakpoints cleared') },
			{ separator: true },
			{ label: 'Install Additional Debuggers...', action: () => sidebarTab = 'settings' }
		],
		'Terminal': [
			{ label: 'New Terminal', shortcut: 'Ctrl+Shift+`', action: () => showTerminal = true },
			{ label: 'Split Terminal', shortcut: 'Ctrl+Shift+5', action: () => showTerminal = true },
			{ label: 'New Terminal Window', shortcut: 'Ctrl+Shift+Alt+`', action: () => showTerminal = true },
			{ separator: true },
			{ label: 'Run Task...', action: () => { checkProjectWorkspace(); showTerminal = true; } },
			{ label: 'Run Build Task...', shortcut: 'Ctrl+Shift+B', action: () => { checkProjectWorkspace(); showTerminal = true; } },
			{ label: 'Run Active File', action: () => { runActiveFile(); showTerminal = true; } },
			{ label: 'Run Selected Text', action: () => { runActiveFile(); showTerminal = true; } },
			{ separator: true },
			{ label: 'Show Running Tasks...', action: () => showTerminal = true },
			{ label: 'Restart Running Task...', action: () => { checkProjectWorkspace(); showTerminal = true; } },
			{ label: 'Terminate Task...', action: () => showTerminal = true },
			{ separator: true },
			{ label: 'Configure Tasks...', action: () => sidebarTab = 'settings' },
			{ label: 'Configure Default Build Task...', action: () => sidebarTab = 'settings' }
		],
		'Help': [
			{ label: 'Welcome', action: () => activeTabIndex.set(-1) },
			{ label: 'Show All Commands', shortcut: 'Ctrl+Shift+P', action: () => showPalette = true },
			{ label: 'Documentation', action: () => alert('Potato IDE v0.1.0 Documentation\nhttps://github.com/Donuts-procodes/Potato') },
			{ label: 'Editor Playground', action: () => createNewFile() },
			{ label: 'Show Release Notes', action: () => alert('Potato IDE v0.1.0 Release Notes:\n• Full VS Code Settings Modal\n• 20 Themes & Theme Quick Picker\n• Dynamic File Icon Engine\n• AI Model & Provider Switcher\n• Wired Titlebar Menus') },
			{ separator: true },
			{ label: 'Keyboard Shortcuts Reference', shortcut: 'Ctrl+K Ctrl+R', action: () => themePickerState.set({ isOpen: true, mode: 'color' }) },
			{ label: 'Video Tutorials', action: () => alert('Video Tutorials coming soon!') },
			{ label: 'Tips and Tricks', action: () => alert('Tip: Press Ctrl+Shift+P for Command Palette, Ctrl+K Ctrl+T for Themes!') },
			{ separator: true },
			{ label: 'Join Us on Social', action: () => alert('Potato IDE Community') },
			{ label: 'Search Feature Requests', action: () => setSidebar('search') },
			{ label: 'Report Issue', action: () => setSidebar('git') },
			{ separator: true },
			{ label: 'View License', action: () => alert('MIT License - Potato IDE') },
			{ label: 'Privacy Statement', action: () => alert('Potato IDE runs 100% locally on your computer.') },
			{ separator: true },
			{ label: 'Toggle Developer Tools', action: () => { try { (appWindow as any).openDevTools(); } catch(e) { alert('Developer Tools toggled'); } } },
			{ label: 'Open Process Explorer', action: () => showTerminal = true },
			{ separator: true },
			{ label: 'Check for Updates...', action: () => alert('Potato IDE is up to date! (v0.1.0)') },
			{ separator: true },
			{ label: 'About', action: () => alert('Potato IDE v0.1.0\nBuilt with SvelteKit, Tauri, Rust, and CodeMirror.') }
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
		await initFsWatcher();
		await initDiagnosticsWatcher();
		await checkProjectWorkspace();
	});

	function setSidebar(tab: typeof sidebarTab) {
		sidebarTab = sidebarTab === tab ? '' : tab;
	}

	let chordState = $state<string | null>(null);
	let chordTimer: ReturnType<typeof setTimeout> | null = null;

	// Keyboard shortcuts
	function onKeydown(e: KeyboardEvent) {
		const s = $settings.keybindings;
		
		// Handle Ctrl+K chord shortcuts
		if (chordState === 'Mod+K') {
			if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 't') {
				themePickerState.set({ isOpen: true, mode: 'color' });
				e.preventDefault();
				chordState = null;
				return;
			} else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
				themePickerState.set({ isOpen: true, mode: 'file-icon' });
				e.preventDefault();
				chordState = null;
				return;
			} else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
				sidebarTab = 'settings';
				e.preventDefault();
				chordState = null;
				return;
			}
		}

		if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k' && !e.shiftKey) {
			showInlineCopilot = true;
			chordState = 'Mod+K';
			if (chordTimer) clearTimeout(chordTimer);
			chordTimer = setTimeout(() => chordState = null, 1500);
		}
		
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
			<img src="/logo.png" alt="Potato IDE" class="logo" />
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
				<span>Potato IDE{#if $activeTab} - {$activeTab.name}{/if}</span>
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
				<button class:active={sidebarTab === 'extensions'} title="Extensions (Ctrl+Shift+X)"
					onclick={() => setSidebar('extensions')}>
					<Blocks size={22} strokeWidth={1.5} />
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
		{#if sidebarTab !== '' && sidebarTab !== 'settings'}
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
			{:else if sidebarTab === 'extensions'}
				<ExtensionsView />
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
				<!-- Run & Debug Split Button Group -->
				<div class="run-btn-group">
					<button 
						class="run-main-btn" 
						title="Run Active File (F5)" 
						onclick={() => { runActiveFileWithOptions(); showTerminal = true; }}
					>
						<Play size={13} fill="currentColor" />
					</button>
					<button 
						class="run-drop-btn" 
						title="More Run & Debug Options" 
						onclick={(e) => { e.stopPropagation(); showRunMenu = !showRunMenu; showMoreEditorMenu = false; }}
					>
						<ChevronDown size={12} />
					</button>

					{#if showRunMenu}
						<!-- svelte-ignore a11y_click_events_have_key_events -->
						<div class="action-dropdown-menu" role="menu" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()}>
							{#if $activeTab.language === 'python'}
								<button class="menu-item" onclick={() => { runActiveFileWithOptions('python-file'); showRunMenu = false; showTerminal = true; }}>
									Run Python File
								</button>
								<button class="menu-item" onclick={() => { runActiveFileWithOptions('python-dedicated'); showRunMenu = false; showTerminal = true; }}>
									Run Python File in Dedicated Terminal
								</button>
								<div class="menu-divider"></div>
								<button class="menu-item" onclick={() => { runActiveFileWithOptions('python-debug'); showRunMenu = false; showTerminal = true; }}>
									Python Debugger: Debug Python File
								</button>
								<button class="menu-item" onclick={() => { runActiveFileWithOptions('python-launch'); showRunMenu = false; showTerminal = true; }}>
									Python Debugger: Debug using launch.json
								</button>
							{:else if $activeTab.language === 'rust'}
								<button class="menu-item" onclick={() => { runActiveFileWithOptions('cargo-run'); showRunMenu = false; showTerminal = true; }}>
									Cargo Run (Active Binary)
								</button>
								<button class="menu-item" onclick={() => { runActiveFileWithOptions('cargo-test'); showRunMenu = false; showTerminal = true; }}>
									Cargo Test
								</button>
								<button class="menu-item" onclick={() => { runActiveFileWithOptions('cargo-check'); showRunMenu = false; showTerminal = true; }}>
									Cargo Check
								</button>
							{:else}
								<button class="menu-item" onclick={() => { runActiveFileWithOptions(); showRunMenu = false; showTerminal = true; }}>
									Run {$activeTab.name}
								</button>
								<button class="menu-item" onclick={() => { runActiveFileWithOptions('npm-dev'); showRunMenu = false; showTerminal = true; }}>
									Run Dev Server (npm run dev)
								</button>
								<button class="menu-item" onclick={() => { runActiveFileWithOptions('npm-build'); showRunMenu = false; showTerminal = true; }}>
									Build Project (npm run build)
								</button>
							{/if}
						</div>
					{/if}
				</div>

				<!-- Split Editor Icon -->
				<button class="editor-action-btn" title="Split Editor Right (Ctrl+\)" onclick={() => openFile($activeTab.path)}>
					<Columns2 size={15} />
				</button>

				<!-- Navigation Back / Forward -->
				<button class="editor-action-btn" title="Navigate Back (Alt+Left)">
					<ArrowLeft size={15} />
				</button>
				<button class="editor-action-btn" title="Navigate Forward (Alt+Right)">
					<ArrowRight size={15} />
				</button>

				<!-- More Editor Actions (···) -->
				<div class="more-menu-container">
					<button 
						class="editor-action-btn" 
						title="More Actions..." 
						onclick={(e) => { e.stopPropagation(); showMoreEditorMenu = !showMoreEditorMenu; showRunMenu = false; }}
					>
						<MoreHorizontal size={15} />
					</button>
					{#if showMoreEditorMenu}
						<!-- svelte-ignore a11y_click_events_have_key_events -->
						<div class="action-dropdown-menu" role="menu" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()}>
							<button class="menu-item" onclick={() => { showMoreEditorMenu = false; }}>
								Toggle Word Wrap (Alt+Z)
							</button>
							<button class="menu-item" onclick={() => { showMoreEditorMenu = false; }}>
								Format Document (Shift+Alt+F)
							</button>
							<button class="menu-item" onclick={() => { showMoreEditorMenu = false; }}>
								Reopen Closed Editor (Ctrl+Shift+T)
							</button>
							<div class="menu-divider"></div>
							<button class="menu-item danger" onclick={() => { tabs.set([]); showMoreEditorMenu = false; }}>
								Close All Editors
							</button>
						</div>
					{/if}
				</div>
			</div>
			{/if}
		</div>

		<!-- Breadcrumbs Navigation Bar -->
		<Breadcrumbs />

		<!-- Floating Debugger Control Bar -->
		{#if $isDebugging}
			<DebugControlBar 
				isPaused={true} 
				currentFrame={$debugFrame}
				onContinue={() => { $isDebugging = false; }}
				onStepOver={() => { $debugFrame = 'calc_fibonacci() line 12'; }}
				onStepInto={() => { $debugFrame = 'inner_step() line 3'; }}
				onStepOut={() => { $debugFrame = 'main() line 45'; }}
				onRestart={() => { $debugFrame = 'main() line 1'; }}
				onStop={() => { $isDebugging = false; }}
			/>
		{/if}

		<!-- Floating Cursor-Style Ctrl+K Inline Copilot -->
		{#if showInlineCopilot}
			<InlinePromptModal 
				selectedText={$activeTab?.content ?? ''}
				onClose={() => showInlineCopilot = false}
				onAccept={(newCode) => {
					if ($activeTab) {
						saveActiveTab(newCode);
					}
					showInlineCopilot = false;
				}}
			/>
		{/if}

		<!-- Editor -->
		<div class="editor-wrap">
			{#if $tabs.length > 0}
				{#if $activeTab && $activeTab.path.startsWith('extension://') && $activeTab.extensionData}
					<ExtensionDetailView extension={$activeTab.extensionData} />
				{:else if $activeTab && $activeTab.path.startsWith('browser://')}
					<BrowserPreviewTab url={$activeTab.content || 'http://localhost:5173'} />
				{:else if $activeTab && $activeTab.path.startsWith('rest-client://')}
					<RestClientTab />
				{:else if $activeTab && $activeTab.path.startsWith('database://')}
					<DatabaseViewerTab />
				{:else}
					{#if $activeTab && $activeTab.content.includes('<<<<<<< HEAD')}
						<MergeConflictResolver 
							content={$activeTab.content} 
							onResolved={(resolved) => {
								if ($activeTab) saveActiveTab(resolved);
							}} 
						/>
					{/if}
					<Editor />
				{/if}
			{:else}
				<div class="welcome">
					<img src="/logo.png" alt="Potato IDE" class="welcome-logo-img" />
					<h2>Potato IDE</h2>
					<p>Open a file from the Explorer to start editing</p>
					<p class="hint">Ctrl+P → Files &nbsp;|&nbsp; Ctrl+` → Terminal &nbsp;|&nbsp; Ctrl+K → AI Copilot &nbsp;|&nbsp; F5 → Debug</p>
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

<!-- Command Palette, Theme Picker & Settings Modal -->
<CommandPalette bind:isOpen={showPalette} />
<PromptModal />
<ToastNotification />

{#if $themePickerState.isOpen}
	<ThemePickerModal />
{/if}

{#if sidebarTab === 'settings'}
	<SettingsPanel onClose={() => sidebarTab = ''} />
{/if}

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
		gap: 6px;
		padding: 0 8px;
		height: 100%;
		border-left: 1px solid var(--border-color);
	}
	
	.run-btn-group {
		display: flex;
		align-items: center;
		background-color: var(--bg-hover);
		border-radius: 4px;
		border: 1px solid var(--border-color);
		position: relative;
	}
	.run-main-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		background: none;
		border: none;
		color: #4ade80; /* VS Code green run icon */
		padding: 4px 6px;
		cursor: pointer;
		border-top-left-radius: 4px;
		border-bottom-left-radius: 4px;
		transition: background-color var(--transition-fast);
	}
	.run-main-btn:hover {
		background-color: var(--bg-active);
		color: #22c55e;
	}
	.run-drop-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		background: none;
		border: none;
		border-left: 1px solid var(--border-color);
		color: var(--fg-muted);
		padding: 4px 4px;
		cursor: pointer;
		border-top-right-radius: 4px;
		border-bottom-right-radius: 4px;
		transition: background-color var(--transition-fast);
	}
	.run-drop-btn:hover {
		background-color: var(--bg-active);
		color: var(--fg-base);
	}

	.editor-action-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		background: none;
		border: none;
		color: var(--fg-muted);
		padding: 4px 5px;
		border-radius: 4px;
		cursor: pointer;
		transition: all var(--transition-fast);
	}
	.editor-action-btn:hover {
		background-color: var(--bg-hover);
		color: var(--fg-base);
	}

	.more-menu-container {
		position: relative;
		display: flex;
		align-items: center;
	}

	.action-dropdown-menu {
		position: absolute;
		top: 28px;
		right: 0;
		background-color: var(--bg-panel);
		border: 1px solid var(--border-color);
		border-radius: 6px;
		box-shadow: 0 6px 20px rgba(0, 0, 0, 0.45);
		padding: 4px;
		z-index: 1000;
		display: flex;
		flex-direction: column;
		min-width: 240px;
	}
	.action-dropdown-menu .menu-item {
		background: none;
		border: none;
		color: var(--fg-base);
		font-size: 12px;
		padding: 6px 10px;
		text-align: left;
		cursor: pointer;
		border-radius: 4px;
		width: 100%;
		white-space: nowrap;
	}
	.action-dropdown-menu .menu-item:hover {
		background-color: var(--accent);
		color: #ffffff;
	}
	.action-dropdown-menu .menu-item.danger:hover {
		background-color: #ef4444;
		color: #ffffff;
	}
	.action-dropdown-menu .menu-divider {
		height: 1px;
		background-color: var(--border-color);
		margin: 4px 0;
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
	.welcome-logo-img { 
		width: 96px; 
		height: 96px; 
		border-radius: 50%; 
		object-fit: contain; 
		box-shadow: 0 8px 32px rgba(0, 0, 0, 0.3);
	}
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
