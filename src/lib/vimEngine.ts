import { writable, get } from 'svelte/store';
import { activeTab, saveActiveTab, saveAllTabs, closeTab, tabs, activeTabIndex } from '$lib/store';
import type { EditorView } from 'codemirror';

export type VimMode = 'NORMAL' | 'INSERT' | 'VISUAL' | 'VISUAL_LINE' | 'COMMAND';

export const currentVimMode = writable<VimMode>('NORMAL');
export const exCommandText = writable<string>('');
export const showExPrompt = writable<boolean>(false);
export const vimStatusMessage = writable<string>('');

let clipboardBuffer = '';
let keySequence = '';
let sequenceTimer: ReturnType<typeof setTimeout> | null = null;

export function initVimKeymap(view: EditorView) {
	return {
		handleKey: (e: KeyboardEvent): boolean => {
			const mode = get(currentVimMode);

			// Ex Command mode
			if (get(showExPrompt)) {
				return false; // let ex prompt input handle typing
			}

			// Escape always returns to NORMAL mode
			if (e.key === 'Escape') {
				currentVimMode.set('NORMAL');
				keySequence = '';
				showExPrompt.set(false);
				return true;
			}

			// If in INSERT mode, allow normal typing until Escape
			if (mode === 'INSERT') {
				return false;
			}

			// NORMAL & VISUAL Mode Vim Key Engine
			if (mode === 'NORMAL' || mode === 'VISUAL') {
				const key = e.key;

				// Ex command line trigger ':'
				if (key === ':' && mode === 'NORMAL') {
					e.preventDefault();
					showExPrompt.set(true);
					exCommandText.set(':');
					return true;
				}

				// Switch to INSERT mode
				if (key === 'i') {
					currentVimMode.set('INSERT');
					e.preventDefault();
					return true;
				}
				if (key === 'a') {
					// move cursor 1 right then insert
					const pos = view.state.selection.main.head;
					view.dispatch({ selection: { anchor: Math.min(pos + 1, view.state.doc.length) } });
					currentVimMode.set('INSERT');
					e.preventDefault();
					return true;
				}
				if (key === 'o') {
					// open line below
					const line = view.state.doc.lineAt(view.state.selection.main.head);
					view.dispatch({
						changes: { from: line.to, insert: '\n' },
						selection: { anchor: line.to + 1 }
					});
					currentVimMode.set('INSERT');
					e.preventDefault();
					return true;
				}
				if (key === 'O') {
					// open line above
					const line = view.state.doc.lineAt(view.state.selection.main.head);
					view.dispatch({
						changes: { from: line.from, insert: '\n' },
						selection: { anchor: line.from }
					});
					currentVimMode.set('INSERT');
					e.preventDefault();
					return true;
				}

				// VISUAL mode trigger
				if (key === 'v') {
					currentVimMode.set(mode === 'VISUAL' ? 'NORMAL' : 'VISUAL');
					e.preventDefault();
					return true;
				}

				// Movement: h, j, k, l
				if (key === 'h') {
					const pos = view.state.selection.main.head;
					view.dispatch({ selection: { anchor: Math.max(0, pos - 1) } });
					e.preventDefault();
					return true;
				}
				if (key === 'l') {
					const pos = view.state.selection.main.head;
					view.dispatch({ selection: { anchor: Math.min(view.state.doc.length, pos + 1) } });
					e.preventDefault();
					return true;
				}
				if (key === 'j') {
					const line = view.state.doc.lineAt(view.state.selection.main.head);
					if (line.number < view.state.doc.lines) {
						const nextLine = view.state.doc.line(line.number + 1);
						const col = view.state.selection.main.head - line.from;
						view.dispatch({ selection: { anchor: Math.min(nextLine.to, nextLine.from + col) } });
					}
					e.preventDefault();
					return true;
				}
				if (key === 'k') {
					const line = view.state.doc.lineAt(view.state.selection.main.head);
					if (line.number > 1) {
						const prevLine = view.state.doc.line(line.number - 1);
						const col = view.state.selection.main.head - line.from;
						view.dispatch({ selection: { anchor: Math.min(prevLine.to, prevLine.from + col) } });
					}
					e.preventDefault();
					return true;
				}

				// Line movements: 0, $
				if (key === '0') {
					const line = view.state.doc.lineAt(view.state.selection.main.head);
					view.dispatch({ selection: { anchor: line.from } });
					e.preventDefault();
					return true;
				}
				if (key === '$') {
					const line = view.state.doc.lineAt(view.state.selection.main.head);
					view.dispatch({ selection: { anchor: line.to } });
					e.preventDefault();
					return true;
				}

				// Delete / Yank combinations: dd, yy, x, p
				if (key === 'x') {
					const pos = view.state.selection.main.head;
					if (pos < view.state.doc.length) {
						view.dispatch({ changes: { from: pos, to: pos + 1 } });
					}
					e.preventDefault();
					return true;
				}

				// Multi-key sequences: dd, yy, gg, G
				keySequence += key;
				if (sequenceTimer) clearTimeout(sequenceTimer);
				sequenceTimer = setTimeout(() => keySequence = '', 1000);

				if (keySequence === 'dd') {
					const line = view.state.doc.lineAt(view.state.selection.main.head);
					const from = line.from;
					const to = line.number < view.state.doc.lines ? line.to + 1 : line.to;
					clipboardBuffer = line.text + '\n';
					view.dispatch({ changes: { from, to } });
					keySequence = '';
					e.preventDefault();
					return true;
				}

				if (keySequence === 'yy') {
					const line = view.state.doc.lineAt(view.state.selection.main.head);
					clipboardBuffer = line.text + '\n';
					vimStatusMessage.set(`1 line yanked`);
					setTimeout(() => vimStatusMessage.set(''), 2000);
					keySequence = '';
					e.preventDefault();
					return true;
				}

				if (keySequence === 'gg') {
					view.dispatch({ selection: { anchor: 0 }, scrollIntoView: true });
					keySequence = '';
					e.preventDefault();
					return true;
				}

				if (key === 'G') {
					view.dispatch({ selection: { anchor: view.state.doc.length }, scrollIntoView: true });
					e.preventDefault();
					return true;
				}

				if (key === 'p') {
					if (clipboardBuffer) {
						const pos = view.state.selection.main.head;
						view.dispatch({ changes: { from: pos, insert: clipboardBuffer } });
					}
					e.preventDefault();
					return true;
				}

				if (key === 'u') {
					// Trigger undo
					(view as any).dom.dispatchEvent(new KeyboardEvent('keydown', { key: 'z', ctrlKey: true }));
					e.preventDefault();
					return true;
				}
			}

			return false;
		}
	};
}

export async function executeExCommand(commandStr: string, view?: EditorView): Promise<string> {
	const cmd = commandStr.trim().replace(/^:/, '');

	if (cmd === 'w' || cmd === 'write') {
		const cur = get(activeTab);
		if (cur) {
			await saveActiveTab(cur.content);
			return `"${cur.name}" written to disk.`;
		}
		return 'No active file.';
	}

	if (cmd === 'q' || cmd === 'quit') {
		const idx = get(activeTabIndex);
		closeTab(idx);
		return 'Tab closed.';
	}

	if (cmd === 'wq' || cmd === 'x') {
		const cur = get(activeTab);
		if (cur) await saveActiveTab(cur.content);
		closeTab(get(activeTabIndex));
		return 'Saved and closed.';
	}

	if (cmd === 'wqa' || cmd === 'xa') {
		await saveAllTabs();
		tabs.set([]);
		return 'All files written and closed.';
	}

	// Regex substitute :%s/old/new/g
	const subMatch = cmd.match(/^%s\/([^\/]+)\/([^\/]*)\/([g|i]*)/);
	if (subMatch && view) {
		const [_, searchPattern, replaceWith, flags] = subMatch;
		const regex = new RegExp(searchPattern, flags.includes('g') ? 'g' : '');
		const currentText = view.state.doc.toString();
		const count = (currentText.match(regex) || []).length;
		const newText = currentText.replace(regex, replaceWith);
		view.dispatch({
			changes: { from: 0, to: view.state.doc.length, insert: newText }
		});
		return `${count} substitutions on 1 line.`;
	}

	return `Not an editor command: :${cmd}`;
}
