<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { activeTab, markDirty, saveActiveTab, tabs, settings, workspace, diagnosticsStore, activeCursorPosition } from '$lib/store';
	import { get } from 'svelte/store';
	import { getLspExtension } from '$lib/lspClient';
	import { forEachDiagnostic } from '@codemirror/lint';

	import { EditorView, basicSetup } from 'codemirror';
	import { EditorState, Compartment } from '@codemirror/state';
	import { oneDark } from '@codemirror/theme-one-dark';
	import { keymap, type KeyBinding } from '@codemirror/view';
	import { 
		indentWithTab, moveLineUp, moveLineDown, copyLineUp, copyLineDown,
		deleteLine, insertNewlineAndIndent, toggleComment, toggleBlockComment
	} from '@codemirror/commands';
	import { languages } from '@codemirror/language-data';
	import { LanguageDescription } from '@codemirror/language';
	import { initVimKeymap, currentVimMode } from '$lib/vimEngine';
	import VimStatusBar from '$lib/components/VimStatusBar.svelte';

	let editorContainer: HTMLElement;
	let view: EditorView;
	let loadedPath = '';
	let isVimMode = $state(true); // Enabled by default or via Settings

	// Cache of EditorStates per file path so we don't lose cursor/undo history on tab switch
	const editorStates = new Map<string, EditorState>();

	async function getLanguageExtension(path: string, ext: string) {
		// First try matching by full filename (like Makefile, Dockerfile)
		let langDesc = LanguageDescription.matchFilename(languages, path.split(/[/\\]/).pop() || path);
		// If no match, try matching by extension
		if (!langDesc && ext) {
			langDesc = LanguageDescription.matchLanguageName(languages, ext, true);
		}
		
		if (langDesc) {
			try {
				const support = await langDesc.load();
				return support;
			} catch(e) {
				console.warn(`Failed to load syntax for ${ext}:`, e);
			}
		}
		return [];
	}

	// Dynamic keymap compartment
	const keymapCompartment = new Compartment();

	function toCmKey(str: string): string {
		if (!str) return '';
		return str.split('+').map(p => {
			const lp = p.trim().toLowerCase();
			if (lp === 'mod') return 'Mod';
			if (lp === 'ctrl') return 'Ctrl';
			if (lp === 'meta' || lp === 'cmd') return 'Meta';
			if (lp === 'shift') return 'Shift';
			if (lp === 'alt' || lp === 'option') return 'Alt';
			if (lp === 'arrowup') return 'ArrowUp';
			if (lp === 'arrowdown') return 'ArrowDown';
			if (lp === 'enter') return 'Enter';
			if (lp.length === 1 && /[a-z]/.test(lp)) return lp;
			return p.trim(); // fallback
		}).join('-');
	}

	function buildKeybindings(s: any): readonly KeyBinding[] {
		const b = s.keybindings || {};
		return [
			indentWithTab,
			{ key: "Mod-s", run: () => { saveActiveTab(view.state.doc.toString()); return true; } },
			{ key: "F5", run: () => { import('$lib/store').then(({ runActiveFile }) => runActiveFile()); return true; } },
			{ key: toCmKey(b['Move Line Up']), run: moveLineUp },
			{ key: toCmKey(b['Move Line Down']), run: moveLineDown },
			{ key: toCmKey(b['Copy Line Up']), run: copyLineUp },
			{ key: toCmKey(b['Copy Line Down']), run: copyLineDown },
			{ key: toCmKey(b['Delete Line']), run: deleteLine },
			{ key: toCmKey(b['Insert Line Below']), run: insertNewlineAndIndent }, // simplistic fallback
			{ key: toCmKey(b['Toggle Line Comment']), run: toggleComment },
			{ key: toCmKey(b['Toggle Block Comment']), run: toggleBlockComment }
		];
	}

	onMount(() => {
		let currentSettings = $settings;
		const unsubSettings = settings.subscribe(s => {
			currentSettings = s;
			if (view) {
				view.dispatch({ effects: keymapCompartment.reconfigure(keymap.of(buildKeybindings(s))) });
			}
		});

		view = new EditorView({
			parent: editorContainer,
		});

		const unsub = activeTab.subscribe(async (tab) => {
			if (!tab) {
				// No tabs open, hide editor
				if (view && loadedPath !== '') {
					view.setState(EditorState.create({ doc: '' }));
					loadedPath = '';
				}
				return;
			}
			
			if (tab.path === loadedPath) return; // Already viewing this tab

			// 1. Save current state to cache before switching
			if (loadedPath && view.state) {
				editorStates.set(loadedPath, view.state);
			}
			
			loadedPath = tab.path;

			// 2. Check if we already have a cached state for this file
			if (editorStates.has(tab.path)) {
				view.setState(editorStates.get(tab.path)!);
				return;
			}

			// 3. Create fresh state
			const ext = tab.path.split('.').pop() || '';
			const syntaxExt = await getLanguageExtension(tab.path, ext);
			const lspExt = await getLspExtension(ext, tab.path, get(workspace));

			// Check if we switched tabs again while waiting for LSP
			if (loadedPath !== tab.path) return;

			try {
				const state = EditorState.create({
					doc: tab.content,
					extensions: [
						basicSetup,
						oneDark,
						syntaxExt,
						lspExt,
						keymapCompartment.of(keymap.of(buildKeybindings(currentSettings))),
						EditorView.updateListener.of((update) => {
							if (update.docChanged) {
								markDirty(tab.path, update.state.doc.toString());
							}
							
							if (update.selectionSet || update.docChanged) {
								const headPos = update.state.selection.main.head;
								const currentLine = update.state.doc.lineAt(headPos).number;
								activeCursorPosition.set({ path: tab.path, line: currentLine });
							}
							
							// Extract diagnostics if they changed
							if (update.docChanged || update.selectionSet) {
								const currentDiags: import('$lib/store').DiagnosticError[] = [];
								forEachDiagnostic(update.state, (diag) => {
									currentDiags.push({
										path: tab.path,
										message: diag.message,
										severity: diag.severity === 'hint' ? 'info' : (diag.severity as 'error' | 'warning' | 'info'),
										startLine: update.state.doc.lineAt(diag.from).number,
										endLine: update.state.doc.lineAt(diag.to).number
									});
								});
								
								diagnosticsStore.update(all => {
									// Remove old diags for this file
									const filtered = all.filter(d => d.path !== tab.path);
									return [...filtered, ...currentDiags];
								});
							}
						}),
						EditorView.theme({
							"&": { height: "100%", fontSize: "14px", fontFamily: "'JetBrains Mono', monospace" },
							".cm-scroller": { overflow: "auto" },
							".cm-gutters": { backgroundColor: "var(--bg-base)", borderRight: "none" }
						})
					]
				});

				view.setState(state);
				editorStates.set(tab.path, state);
				console.log(`[Editor] Successfully mounted ${tab.path}`);
			} catch (err) {
				console.error("[Editor] Failed to create EditorState:", err);
			}
		});

		// Listen for jump to line events
		const handleGotoLine = (e: Event) => {
			const detail = (e as CustomEvent).detail;
			const current = get(activeTab);
			if (detail && current && detail.path === current.path && view) {
				try {
					const lineNum = Math.min(Math.max(1, detail.line), view.state.doc.lines);
					const line = view.state.doc.line(lineNum);
					view.dispatch({
						selection: { anchor: line.from, head: line.to },
						scrollIntoView: true
					});
					view.focus();
				} catch (err) {
					console.error("Goto line error:", err);
				}
			}
		};

		window.addEventListener('editor-goto-line', handleGotoLine);

		// Attach Vim / Neovim Modal Keymap Engine
		let vimKeymap = initVimKeymap(view);
		const handleVimKey = (e: KeyboardEvent) => {
			if (isVimMode && view) {
				if (vimKeymap.handleKey(e)) {
					e.stopPropagation();
				}
			}
		};
		editorContainer.addEventListener('keydown', handleVimKey, true);

		// Clean up cache when tabs are closed
		const unsubTabs = tabs.subscribe($tabs => {
			const openPaths = new Set($tabs.map(t => t.path));
			for (const path of editorStates.keys()) {
				if (!openPaths.has(path)) {
					editorStates.delete(path);
				}
			}
		});

		return () => {
			editorContainer?.removeEventListener('keydown', handleVimKey, true);
			window.removeEventListener('editor-goto-line', handleGotoLine);
			unsub();
			unsubTabs();
			unsubSettings();
			if (view) view.destroy();
		};
	});
</script>

<div class="editor-container" bind:this={editorContainer}></div>
{#if isVimMode}
	<VimStatusBar />
{/if}

<style>
	.editor-container {
		flex: 1;
		width: 100%;
		height: 100%;
		background-color: var(--bg-base);
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}
	/* Force CodeMirror to fill the flex container */
	:global(.editor-container > .cm-editor) {
		flex: 1;
		height: 100%;
	}
</style>
