import { writable, derived, get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';

// ─── Types ─────────────────────────────────────────────────────────────────────

export interface FileNode {
	name: string;
	path: string;
	is_dir: boolean;
	children: FileNode[];
}

export interface Tab {
	path: string;
	name: string;
	content: string;
	language: string;
	isDirty: boolean;
}

export interface ChatMessage {
	role: 'user' | 'assistant' | 'system';
	content: string;
}

export interface SearchMatch {
	path: string;
	line: number;
	text: string;
}

export interface GitStatus {
	branch: string;
	changes: Array<{ status: string; path: string }>;
}

// ─── File Tree Store ───────────────────────────────────────────────────────────

export const fileTree = writable<FileNode | null>(null);
export const workspace = writable<string>('');

export async function loadFileTree() {
	const [tree, ws] = await Promise.all([
		invoke<FileNode>('get_file_tree'),
		invoke<string>('get_workspace'),
	]);
	fileTree.set(tree);
	workspace.set(ws);
}

export async function refreshWorkspace() {
	await loadFileTree();
	await loadGitStatus();
}

export async function openNativeFolder() {
	const selected = await open({
		multiple: false,
		directory: true,
	});
	if (selected && typeof selected === 'string') {
		tabs.set([]);
		activeTabIndex.set(0);
		await invoke('set_workspace', { path: selected });
		await refreshWorkspace();
	}
}

interface PromptState {
	isOpen: boolean;
	message: string;
	value: string;
	resolve: (val: string | null) => void;
}

export const promptState = writable<PromptState>({
	isOpen: false,
	message: '',
	value: '',
	resolve: () => {}
});

export function promptUser(message: string, defaultValue = ''): Promise<string | null> {
	return new Promise(resolve => {
		promptState.set({
			isOpen: true,
			message,
			value: defaultValue,
			resolve
		});
	});
}


// ─── Editor / Tab Store ────────────────────────────────────────────────────────

export const tabs = writable<Tab[]>([]); 
export const activeTabIndex = writable<number>(0);

export const activeTab = derived(
	[tabs, activeTabIndex],
	([$tabs, $idx]) => $tabs[$idx] ?? null
);

function getLanguage(filename: string): string {
	const ext = filename.split('.').pop()?.toLowerCase() ?? '';
	const map: Record<string, string> = {
		rs: 'rust', ts: 'typescript', js: 'javascript', svelte: 'html',
		py: 'python', json: 'json', toml: 'toml', md: 'markdown',
		html: 'html', css: 'css', yaml: 'yaml', yml: 'yaml',
		sh: 'shell', txt: 'plaintext', lock: 'plaintext',
	};
	return map[ext] ?? 'plaintext';
}

export async function openFile(path: string) {
	// Don't duplicate tabs
	let existingIdx = -1;
	tabs.update(ts => {
		existingIdx = ts.findIndex(t => t.path === path);
		return ts;
	});
	if (existingIdx >= 0) {
		activeTabIndex.set(existingIdx);
		return;
	}

	try {
		const content = await invoke<string>('read_file', { path });
		const name = path.split(/[\\/]/).pop() ?? path;
		tabs.update(ts => {
			const newTab: Tab = { path, name, content, language: getLanguage(name), isDirty: false };
			const newTabs = [...ts, newTab];
			activeTabIndex.set(newTabs.length - 1);
			return newTabs;
		});
	} catch (e) {
		console.error('Failed to open file:', e);
	}
}

export async function saveActiveTab(content: string) {
	const current = get(activeTab);
	const path = current?.path ?? '';

	if (!path) return;
	await invoke('write_file', { path, content });
	tabs.update(ts => ts.map(t => t.path === path ? { ...t, content, isDirty: false } : t));
	await loadGitStatus();
}

export async function createNewFile() {
	const filePath = await save({
		defaultPath: 'Untitled.txt',
	});
	if (filePath && typeof filePath === 'string') {
		await invoke('write_file', { path: filePath, content: '' });
		await openFile(filePath);
		await refreshWorkspace();
	}
}

export async function openNativeFile() {
	const selected = await open({
		multiple: false,
		directory: false,
	});
	if (selected && typeof selected === 'string') {
		await openFile(selected);
	}
}

export async function saveFileAs() {
	const currentTab = get(activeTab);

	const filePath = await save({
		defaultPath: currentTab?.name ?? 'Untitled.txt',
	});
	
	if (filePath && typeof filePath === 'string') {
		await invoke('write_file', { path: filePath, content: currentTab?.content ?? '' });
		await openFile(filePath);
		await refreshWorkspace();
	}
}

export function markDirty(path: string) {
	tabs.update(ts => ts.map(t => t.path === path ? { ...t, isDirty: true } : t));
}

export function closeTab(index: number) {
	tabs.update(ts => {
		const newTabs = ts.filter((_, i) => i !== index);
		activeTabIndex.update(idx => Math.min(idx, Math.max(0, newTabs.length - 1)));
		return newTabs;
	});
}

// ─── Terminal Store ────────────────────────────────────────────────────────────

export const terminalCommandQueue = writable<string | null>(null);

export async function runTerminalCommand(cmd: String, shell: string = 'powershell'): Promise<string> {
	return invoke<string>('run_command', { cmd, shell });
}

export function executeInTerminal(cmd: string) {
	terminalCommandQueue.set(cmd);
	// immediately reset so the same command can be triggered again
	setTimeout(() => terminalCommandQueue.set(null), 50);
}

export async function runActiveFile() {
	const current = get(activeTab);
	if (!current) return;
	
	await saveActiveTab(current.content);
	
	const path = current.path;
	const ext = path.split('.').pop()?.toLowerCase() ?? '';
	
	let cmd = '';
	if (ext === 'py') cmd = `python "${path}"`;
	else if (ext === 'js') cmd = `node "${path}"`;
	else if (ext === 'ts') cmd = `npx ts-node "${path}"`;
	else if (ext === 'rs') {
		// Try to use cargo run if it's in a cargo project, otherwise just rustc and run
		if (path.includes('src')) cmd = `cargo run`;
		else cmd = `rustc "${path}" -o temp.exe && .\\temp.exe`;
	}
	else if (ext === 'go') cmd = `go run "${path}"`;
	else if (ext === 'java') cmd = `java "${path}"`;
	else if (ext === 'cpp' || ext === 'c') cmd = `gcc "${path}" -o temp.exe && .\\temp.exe`;
	else if (ext === 'html') cmd = `start "${path}"`;
	
	if (cmd) {
		executeInTerminal(cmd);
	}
}

// ─── Search Store ──────────────────────────────────────────────────────────────

export const searchResults = writable<SearchMatch[]>([]);

export async function searchWorkspace(query: string) {
	if (!query) {
		searchResults.set([]);
		return;
	}
	const results = await invoke<SearchMatch[]>('search_workspace', { query });
	searchResults.set(results);
}

export async function replaceSingleMatch(path: string, line: number, oldText: string, newText: string) {
	await invoke('replace_single_match', { path, line, oldText, newText });
}

// ─── Git Store ─────────────────────────────────────────────────────────────────

export const gitStatus = writable<GitStatus>({ branch: '', changes: [] });

export async function loadGitStatus() {
	try {
		const status = await invoke<GitStatus>('git_status');
		gitStatus.set(status);
	} catch {
		gitStatus.set({ branch: 'not a git repo', changes: [] });
	}
}

export async function gitCommit(message: string): Promise<string> {
	return invoke<string>('git_commit', { message });
}

// ─── Settings Store ────────────────────────────────────────────────────────────

export interface Settings {
	font_size: number;
	tab_spaces: number;
	word_wrap: boolean;
	openai_api_key: string;
	openai_base_url: string;
	custom_tools: Array<{ name: string; description: string; command: string }>;
	keybindings: Record<string, string>;
}

export const defaultKeybindings: Record<string, string> = {
	'Command Palette': 'Mod+Shift+P',
	'Quick Open': 'Mod+P',
	'Toggle Side Bar': 'Mod+B',
	'Toggle Integrated Terminal': 'Mod+`',
	'Open Settings': 'Mod+,',
	'Open Keyboard Shortcuts': 'Mod+K Mod+S',
	
	'Cut Line': 'Mod+X',
	'Copy Line': 'Mod+C',
	'Move Line Up': 'Alt+ArrowUp',
	'Move Line Down': 'Alt+ArrowDown',
	'Copy Line Up': 'Shift+Alt+ArrowUp',
	'Copy Line Down': 'Shift+Alt+ArrowDown',
	'Delete Line': 'Mod+Shift+K',
	'Insert Line Below': 'Mod+Enter',
	'Insert Line Above': 'Mod+Shift+Enter',
	'Toggle Line Comment': 'Mod+/',
	'Toggle Block Comment': 'Shift+Alt+A',
	'Format Document': 'Shift+Alt+F',
	
	'Insert Additional Cursor': 'Alt+Click',
	'Add Cursor Above': 'Mod+Alt+ArrowUp',
	'Add Cursor Below': 'Mod+Alt+ArrowDown',
	'Select Next Occurrence': 'Mod+D',
	'Select All Occurrences': 'Mod+Shift+L',
	'Undo Last Cursor': 'Mod+U',
	
	'Find': 'Mod+F',
	'Replace': 'Mod+H', // Will adapt for Mac automatically if using standard CodeMirror bindings or handled explicitly
	'Global Search': 'Mod+Shift+F',
	'Go to Symbol': 'Mod+Shift+O',
	'Rename Symbol': 'F2',
	'Go to Definition': 'F12',
	'Peek Definition': 'Alt+F12',
	
	'Close Active Tab': 'Mod+W',
	'Reopen Closed Tab': 'Mod+Shift+T',
	'Split Active Editor': 'Mod+\\',
	'Switch Editor Group 1': 'Mod+1',
	'Switch Editor Group 2': 'Mod+2',
	'Switch Editor Group 3': 'Mod+3',
	'Fold Region': 'Mod+Shift+[',
	'Unfold Region': 'Mod+Shift+]',
	
	'Toggle Breakpoint': 'F9',
	'Start Debugging': 'F5',
	'Step Into': 'F11',
	'Step Over': 'F10',
	'Step Out': 'Shift+F11',
	'Stop Debugging': 'Shift+F5'
};

export const settings = writable<Settings>({
	font_size: 14,
	tab_spaces: 4,
	word_wrap: false,
	openai_api_key: '',
	openai_base_url: 'https://api.openai.com/v1',
	custom_tools: [],
	keybindings: { ...defaultKeybindings }
});

export async function loadSettings() {
	const s = await invoke<Settings>('get_settings');
	// Ensure we don't wipe out defaults if backend has empty map
	if (!s.keybindings || Object.keys(s.keybindings).length === 0) {
		s.keybindings = { ...defaultKeybindings };
	} else {
		s.keybindings = { ...defaultKeybindings, ...s.keybindings };
	}
	settings.set(s);
}

export async function saveSettings(s: Settings) {
	await invoke('save_settings', { settings: s });
	settings.set(s);
}

// ─── Utilities ─────────────────────────────────────────────────────────────────

export function checkShortcut(e: KeyboardEvent, shortcutStr: string | undefined): boolean {
	if (!shortcutStr) return false;
	
	const parts = shortcutStr.split('+').map(p => p.trim().toLowerCase());
	const isMac = navigator.platform.toUpperCase().indexOf('MAC') >= 0;
	
	let ctrl = false;
	let meta = false;
	let shift = false;
	let alt = false;
	let key = '';
	
	for (const p of parts) {
		if (p === 'mod') {
			if (isMac) meta = true;
			else ctrl = true;
		}
		else if (p === 'ctrl') ctrl = true;
		else if (p === 'meta' || p === 'cmd') meta = true;
		else if (p === 'shift') shift = true;
		else if (p === 'alt' || p === 'option') alt = true;
		else key = p;
	}
	
	if (e.ctrlKey !== ctrl) return false;
	if (e.metaKey !== meta) return false;
	if (e.shiftKey !== shift) return false;
	if (e.altKey !== alt) return false;
	
	if (key === 'space' && e.key === ' ') return true;
	if (key && e.key.toLowerCase() === key) return true;
	// some keys like arrowup are parsed directly
	if (key && e.key.toLowerCase() === key.toLowerCase()) return true;
	
	return false;
}

// ─── Agent Chat Store ──────────────────────────────────────────────────────────

export const chatHistory = writable<ChatMessage[]>([
	{ role: 'assistant', content: 'Hello! I\'m your AI coding assistant. Open a workspace and ask me anything about your code.' }
]);
export const isAgentThinking = writable(false);

export async function sendMessage(content: string) {
	chatHistory.update(h => [...h, { role: 'user', content }]);
	isAgentThinking.set(true);
	try {
		// RAG-lite: pull relevant code snippets and inject invisibly
		const context = await invoke<string>('rag_context', { query: content });
		const augmented = context
			? `${content}\n\n[CODEBASE CONTEXT - most relevant snippets]:\n\`\`\`\n${context}\n\`\`\``
			: content;

		const reply = await invoke<string>('agent_chat', { message: augmented });
		chatHistory.update(h => [...h, { role: 'assistant', content: reply }]);
	} catch (e: any) {
		chatHistory.update(h => [...h, { role: 'assistant', content: `⚠️ Error: ${e}` }]);
	} finally {
		isAgentThinking.set(false);
	}
}

export async function clearChat() {
	await invoke('clear_agent_history');
	chatHistory.set([{ role: 'assistant', content: 'Chat cleared. How can I help you?' }]);
}
