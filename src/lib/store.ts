import { writable, derived, get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { open, save, ask } from '@tauri-apps/plugin-dialog';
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
	extensionData?: Extension;
}

export interface ChatMessage {
	role: 'user' | 'assistant' | 'system' | 'tool' | 'diff';
	content: string;
	diffData?: { path: string, original: string, new: string, resolved?: boolean };
}

export interface DiagnosticError {
	id?: string;
	path: string;
	message: string;
	severity: 'error' | 'warning' | 'info';
	startLine: number;
	endLine: number;
	source?: string;
}

export interface OutputEntry {
	channel: string; // 'LSP Server' | 'Tasks' | 'Git' | 'AI Agent' | 'System'
	text: string;
	timestamp: string;
}

export interface DebugLogEntry {
	id: string;
	type: 'input' | 'log' | 'info' | 'warn' | 'error';
	text: string;
	timestamp: string;
}

export interface PortEntry {
	port: number;
	process_name: string;
	pid: number;
	address: string;
}

export interface GitCommitLog {
	hash: string;
	author: string;
	date: string;
	message: string;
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
export const diagnosticsStore = writable<DiagnosticError[]>([]);
export const activeCursorPosition = writable<{ path: string; line: number }>({ path: '', line: 1 });
export const showThemePicker = writable<boolean>(false);
export const themePickerState = writable<{ isOpen: boolean; mode: 'color' | 'file-icon' | 'product-icon' }>({
	isOpen: false,
	mode: 'color'
});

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

export const isDebugging = writable<boolean>(false);
export const debugFrame = writable<string>('main() line 1');
export const isVimMode = writable<boolean>(true);

export function toggleVimMode() {
	isVimMode.update(v => !v);
}

export function openBrowserPreviewTab(url: string = 'http://localhost:5173') {
	const path = `browser://${encodeURIComponent(url)}`;
	const currentTabs = get(tabs);
	const existingIndex = currentTabs.findIndex(t => t.path.startsWith('browser://'));

	if (existingIndex >= 0) {
		activeTabIndex.set(existingIndex);
		return;
	}

	const newTab: Tab = {
		path,
		name: `Browser: ${url.replace('http://', '').replace('https://', '')}`,
		content: url,
		language: 'html',
		isDirty: false,
	};

	tabs.update(ts => [...ts, newTab]);
	activeTabIndex.set(get(tabs).length - 1);
}

export function openRestClientTab() {
	const path = 'rest-client://thunder';
	const currentTabs = get(tabs);
	const existingIndex = currentTabs.findIndex(t => t.path === path);

	if (existingIndex >= 0) {
		activeTabIndex.set(existingIndex);
		return;
	}

	const newTab: Tab = {
		path,
		name: '⚡ REST API Client',
		content: '',
		language: 'json',
		isDirty: false,
	};

	tabs.update(ts => [...ts, newTab]);
	activeTabIndex.set(get(tabs).length - 1);
}

export function openDatabaseViewerTab() {
	const path = 'database://sqlite';
	const currentTabs = get(tabs);
	const existingIndex = currentTabs.findIndex(t => t.path === path);

	if (existingIndex >= 0) {
		activeTabIndex.set(existingIndex);
		return;
	}

	const newTab: Tab = {
		path,
		name: '🗄️ SQLite Explorer',
		content: '',
		language: 'sql',
		isDirty: false,
	};

	tabs.update(ts => [...ts, newTab]);
	activeTabIndex.set(get(tabs).length - 1);
}

export function openExtensionDetailTab(ext: Extension) {
	const path = `extension://${ext.id}`;
	const currentTabs = get(tabs);
	const existingIndex = currentTabs.findIndex(t => t.path === path);

	if (existingIndex >= 0) {
		activeTabIndex.set(existingIndex);
		return;
	}

	const newTab: Tab = {
		path,
		name: `Extension: ${ext.name}`,
		content: ext.description,
		language: 'markdown',
		isDirty: false,
		extensionData: ext
	};

	tabs.update(ts => [...ts, newTab]);
	activeTabIndex.set(get(tabs).length - 1);
}

export async function saveTab(tabPath: string, content: string) {
	await invoke('write_file', { path: tabPath, content });
	tabs.update(ts => ts.map(t => t.path === tabPath ? { ...t, content, isDirty: false } : t));
	await loadGitStatus();
}

export async function saveActiveTab(content: string) {
	const current = get(activeTab);
	const path = current?.path ?? '';
	if (!path) return;
	await saveTab(path, content);
}

export async function saveAllTabs() {
	const currentTabs = get(tabs);
	for (const tab of currentTabs) {
		await saveTab(tab.path, tab.content);
	}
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

let autoSaveTimers: Record<string, ReturnType<typeof setTimeout>> = {};

export function markDirty(path: string, content: string) {
	tabs.update(ts => ts.map(t => t.path === path ? { ...t, isDirty: true, content } : t));

	const currentSettings = get(settings);
	if (currentSettings.auto_save || (currentSettings.auto_save_delay && currentSettings.auto_save_delay > 0)) {
		if (autoSaveTimers[path]) {
			clearTimeout(autoSaveTimers[path]);
		}
		const delay = currentSettings.auto_save_delay || 1000;
		autoSaveTimers[path] = setTimeout(async () => {
			await saveTab(path, content);
			delete autoSaveTimers[path];
		}, delay);
	}
}

export async function closeTab(index: number) {
	const currentTabs = get(tabs);
	const targetTab = currentTabs[index];
	
	if (targetTab && targetTab.isDirty) {
		const response = await ask(
			`You have unsaved changes in '${targetTab.name}'. Do you want to save before closing?`,
			{
				title: 'Unsaved Changes',
				kind: 'warning',
				okLabel: 'Save',
				cancelLabel: 'Discard'
			}
		);
		
		if (response) {
			await saveTab(targetTab.path, targetTab.content);
		}
	}
	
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
	await runActiveFileWithOptions();
}

export async function runActiveFileWithOptions(option?: string) {
	const current = get(activeTab);
	if (!current) return;
	
	await saveActiveTab(current.content);
	
	const path = current.path;
	const ext = path.split('.').pop()?.toLowerCase() ?? '';
	
	let cmd = '';
	if (option === 'python-dedicated' || option === 'python-file') {
		cmd = `python "${path}"`;
	} else if (option === 'python-debug') {
		cmd = `python -m pdb "${path}"`;
	} else if (option === 'python-launch') {
		cmd = `python "${path}"`;
	} else if (option === 'cargo-run') {
		cmd = `cargo run`;
	} else if (option === 'cargo-test') {
		cmd = `cargo test`;
	} else if (option === 'cargo-check') {
		cmd = `cargo check`;
	} else if (option === 'node-run') {
		cmd = `node "${path}"`;
	} else if (option === 'bun-run') {
		cmd = `bun "${path}"`;
	} else if (option === 'npm-dev') {
		cmd = `npm run dev`;
	} else if (option === 'npm-build') {
		cmd = `npm run build`;
	} else {
		if (ext === 'py') cmd = `python "${path}"`;
		else if (ext === 'js') cmd = `node "${path}"`;
		else if (ext === 'ts') cmd = `npx tsx "${path}"`;
		else if (ext === 'rs') {
			if (path.includes('src')) cmd = `cargo run`;
			else cmd = `rustc "${path}" -o temp.exe; .\\temp.exe`;
		}
		else if (ext === 'go') cmd = `go run "${path}"`;
		else if (ext === 'java') cmd = `java "${path}"`;
		else if (ext === 'cpp' || ext === 'c') cmd = `gcc "${path}" -o temp.exe; .\\temp.exe`;
		else if (ext === 'html') cmd = `start "${path}"`;
		else if (ext === 'ps1') cmd = `powershell -ExecutionPolicy Bypass -File "${path}"`;
		else if (ext === 'sh') cmd = `bash "${path}"`;
	}
	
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
	auto_save?: boolean;
	auto_save_delay?: number;
	theme?: string;
	file_icon_theme?: string;
	product_icon_theme?: string;
	ai_provider?: 'openai' | 'gemini' | 'anthropic' | 'ollama' | 'custom';
	ai_model?: string;
	gemini_api_key?: string;
	anthropic_api_key?: string;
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
	'Color Theme': 'Mod+K Mod+T',
	'File Icon Theme': 'Mod+K Mod+F',
	'Preferences: Color Theme': 'Mod+K Mod+T',
	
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
	theme: 'One Dark Pro',
	file_icon_theme: 'Material Icon Theme',
	product_icon_theme: 'Default (Codicon)',
	ai_provider: 'openai',
	ai_model: 'gpt-4o',
	gemini_api_key: '',
	anthropic_api_key: '',
	openai_api_key: '',
	openai_base_url: 'https://api.openai.com/v1',
	custom_tools: [],
	keybindings: { ...defaultKeybindings }
});

export function applyTheme(themeName: string = 'One Dark') {
	if (typeof document === 'undefined') return;
	document.documentElement.setAttribute('data-theme', themeName.toLowerCase().replace(/\s+/g, '-'));
}

export async function loadSettings() {
	const s = await invoke<Settings>('get_settings');
	if (!s.theme) s.theme = 'One Dark Pro';
	if (!s.file_icon_theme) s.file_icon_theme = 'Material Icon Theme';
	if (!s.product_icon_theme) s.product_icon_theme = 'Default (Codicon)';
	if (!s.ai_provider) s.ai_provider = 'openai';
	if (!s.ai_model) s.ai_model = 'gpt-4o';
	if (!s.gemini_api_key) s.gemini_api_key = '';
	if (!s.anthropic_api_key) s.anthropic_api_key = '';
	// Ensure we don't wipe out defaults if backend has empty map
	if (!s.keybindings || Object.keys(s.keybindings).length === 0) {
		s.keybindings = { ...defaultKeybindings };
	} else {
		s.keybindings = { ...defaultKeybindings, ...s.keybindings };
	}
	settings.set(s);
	applyTheme(s.theme);
}

export async function saveSettings(s: Settings) {
	await invoke('save_settings', { settings: s });
	settings.set(s);
	applyTheme(s.theme);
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

import { Channel } from '@tauri-apps/api/core';

export async function sendMessage(content: string) {
	chatHistory.update(h => [...h, { role: 'user', content }]);
	isAgentThinking.set(true);
	
	try {
		const context = await invoke<string>('rag_context', { query: content });
		const augmented = context
			? `${content}\n\n[CODEBASE CONTEXT - most relevant snippets]:\n\`\`\`\n${context}\n\`\`\``
			: content;

		const onEvent = new Channel<{ type: string; payload: any }>();
		onEvent.onmessage = (event) => {
			if (event.type === 'Token') {
				const text = event.payload as string;
				chatHistory.update(h => {
					const newH = [...h];
					const last = newH[newH.length - 1];
					if (last && last.role === 'assistant' && !last.diffData) {
						last.content += text;
					} else {
						newH.push({ role: 'assistant', content: text });
					}
					return newH;
				});
			} else if (event.type === 'ToolStarted') {
				const text = event.payload as string;
				chatHistory.update(h => [...h, { role: 'tool', content: text }]);
			} else if (event.type === 'DiffProposal') {
				chatHistory.update(h => [...h, { role: 'diff', content: 'Agent proposed a change', diffData: event.payload }]);
			}
		};

		await invoke('agent_chat', { message: augmented, onEvent });
	} catch (e: any) {
		chatHistory.update(h => [...h, { role: 'assistant', content: `⚠️ Error: ${e}` }]);
	} finally {
		isAgentThinking.set(false);
	}
}

export async function resolveDiff(accepted: boolean) {
	await invoke('resolve_diff', { accepted });
}

export async function clearChat() {
	await invoke('clear_agent_history');
	chatHistory.set([{ role: 'assistant', content: 'Chat cleared. How can I help you?' }]);
}

// ─── Problems Helper ────────────────────────────────────────────────────────────

export async function jumpToProblem(path: string, line: number) {
	await openFile(path);
	window.dispatchEvent(new CustomEvent('editor-goto-line', { detail: { path, line } }));
}

export async function askAiToFixProblem(problem: DiagnosticError) {
	const prompt = `Fix this ${problem.severity} issue in ${problem.path} (line ${problem.startLine}):\n"${problem.message}"`;
	await sendMessage(prompt);
}

export async function initDiagnosticsWatcher() {
	try {
		await listen<DiagnosticError[]>('diagnostics-update', (event) => {
			if (event.payload && Array.isArray(event.payload)) {
				const formatted: DiagnosticError[] = event.payload.map(d => ({
					id: `cargo-${d.path}-${d.startLine}`,
					path: d.path,
					message: d.message,
					severity: (d.severity === 'error' || d.severity === 'warning') ? d.severity : 'info',
					startLine: d.startLine,
					endLine: d.endLine,
					source: d.source || 'Compiler'
				}));
				diagnosticsStore.set(formatted);
				appendOutput('Tasks', `Background diagnostics updated. ${formatted.length} problem(s) found.`);
			}
		});
	} catch (e) {
		console.error('Failed to init diagnostics watcher:', e);
	}
}

export async function checkProjectWorkspace() {
	try {
		appendOutput('Tasks', 'Running background compiler diagnostics check...');
		await invoke('run_diagnostics');
	} catch (e: any) {
		appendOutput('Tasks', `Workspace check error: ${e}`);
	}
}

// ─── Output Channels Store ──────────────────────────────────────────────────────

export const outputLogsStore = writable<OutputEntry[]>([
	{ channel: 'System', text: 'Potato IDE System initialized.', timestamp: new Date().toLocaleTimeString() }
]);

export function appendOutput(channel: string, text: string) {
	const timestamp = new Date().toLocaleTimeString();
	outputLogsStore.update(logs => [...logs, { channel, text, timestamp }]);
}

export function clearOutput(channel: string) {
	outputLogsStore.update(logs => logs.filter(l => l.channel !== channel));
}

// ─── Debug Console Store ────────────────────────────────────────────────────────

export const debugLogsStore = writable<DebugLogEntry[]>([
	{ id: '1', type: 'info', text: 'Debug Console initialized. Type JS/Python expressions or commands.', timestamp: new Date().toLocaleTimeString() }
]);

export async function evalDebugCommand(cmd: string) {
	if (!cmd.trim()) return;
	const timestamp = new Date().toLocaleTimeString();
	const id = Date.now().toString();

	debugLogsStore.update(logs => [...logs, { id, type: 'input', text: `> ${cmd}`, timestamp }]);

	try {
		let result = '';
		if (cmd.startsWith('python ') || cmd.startsWith('node ') || cmd.startsWith('cargo ')) {
			result = await runTerminalCommand(cmd);
		} else {
			// Direct JS evaluation
			result = String(eval(cmd));
		}
		debugLogsStore.update(logs => [...logs, { id: `${id}-res`, type: 'log', text: result, timestamp }]);
	} catch (err: any) {
		debugLogsStore.update(logs => [...logs, { id: `${id}-err`, type: 'error', text: err?.message || String(err), timestamp }]);
	}
}

export function clearDebugConsole() {
	debugLogsStore.set([]);
}

// ─── Ports Store ────────────────────────────────────────────────────────────────

export const portsStore = writable<PortEntry[]>([]);

export async function loadActivePorts() {
	try {
		const ports = await invoke<PortEntry[]>('get_active_ports');
		portsStore.set(ports);
	} catch (e: any) {
		console.error("Failed to load active ports:", e);
	}
}

export async function killPortProcess(pid: number) {
	await invoke('kill_port_process', { pid });
	await loadActivePorts();
}

// ─── GitLens Store ──────────────────────────────────────────────────────────────

export const gitCommitsStore = writable<GitCommitLog[]>([]);
export const gitStashesStore = writable<string[]>([]);

export async function loadGitHistory() {
	try {
		const commits = await invoke<GitCommitLog[]>('git_log', { limit: 30 });
		gitCommitsStore.set(commits);
	} catch {
		gitCommitsStore.set([]);
	}
}

export async function loadGitStashes() {
	try {
		const stashes = await invoke<string[]>('git_stashes');
		gitStashesStore.set(stashes);
	} catch {
		gitStashesStore.set([]);
	}
}

// ─── Extensions Store & VSIX Manager ──────────────────────────────────────────

export interface Extension {
	id: string;
	name: string;
	publisher: string;
	version: string;
	description: string;
	icon: string;
	category: string;
	is_installed: boolean;
	is_enabled: boolean;
	theme_colors?: Record<string, string>;
}

export const extensionsStore = writable<Extension[]>([]);

export async function loadExtensions() {
	try {
		const exts = await invoke<Extension[]>('get_installed_extensions');
		extensionsStore.set(exts);
	} catch {
		extensionsStore.set([]);
	}
}

export async function installExtension(id: string) {
	const exts = await invoke<Extension[]>('install_extension', { id });
	extensionsStore.set(exts);
}

export async function uninstallExtension(id: string) {
	const exts = await invoke<Extension[]>('uninstall_extension', { id });
	extensionsStore.set(exts);
}

export async function toggleExtension(id: string, enabled: boolean) {
	const exts = await invoke<Extension[]>('toggle_extension', { id, enabled });
	extensionsStore.set(exts);
}

export async function installVsixFile() {
	const selected = await open({
		multiple: false,
		filters: [{ name: 'VS Code Extension Package (*.vsix)', extensions: ['vsix'] }]
	});
	if (selected && typeof selected === 'string') {
		const exts = await invoke<Extension[]>('install_vsix_file', { path: selected });
		extensionsStore.set(exts);
	}
}

// ─── Live FS Watcher ────────────────────────────────────────────────────────────

export async function initFsWatcher() {
	try {
		await invoke('start_file_watcher');
		await listen<{ path: string; kind: string }>('fs-change', async (event) => {
			console.log('[FS Watcher Event]', event.payload);
			await refreshWorkspace();
			await loadGitStatus();
			await invoke('run_diagnostics');
		});
	} catch (e) {
		console.error('Failed to init FS watcher:', e);
	}
}
