import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { languageServerWithTransport } from 'codemirror-languageserver';
import { diagnosticsStore, appendOutput, type DiagnosticError } from './store';

const connectedExts = new Set<string>();
const unlisteners = new Map<string, UnlistenFn>();
const messageCallbacks = new Map<string, Set<(data: any) => void>>();

function handleLspDiagnostics(params: any) {
	if (!params || !params.uri || !params.diagnostics) return;
	const rawUri: string = params.uri;
	const filePath = rawUri.replace(/^file:\/\/\//, '').replace(/\//g, '\\');

	const mapped: DiagnosticError[] = params.diagnostics.map((d: any, idx: number) => ({
		id: `lsp-${filePath}-${d.range?.start?.line ?? 0}-${idx}`,
		path: filePath,
		message: d.message || 'LSP error',
		severity: d.severity === 1 ? 'error' : d.severity === 2 ? 'warning' : 'info',
		startLine: (d.range?.start?.line ?? 0) + 1,
		endLine: (d.range?.end?.line ?? 0) + 1,
		source: 'LSP'
	}));

	diagnosticsStore.update(all => {
		const filtered = all.filter(item => item.path !== filePath);
		return [...filtered, ...mapped];
	});
}

function pathToUri(filePath: string): string {
	let p = filePath.replace(/\\/g, '/');
	if (p.startsWith('/')) {
		return `file://${p}`;
	}
	return `file:///${p}`;
}

export async function getLspExtension(ext: string, documentPath: string, workspaceRoot: string): Promise<any> {
	// Only certain extensions map to LSPs we support right now
	const supported = ['rs', 'ts', 'js', 'py', 'go', 'svelte', 'c', 'cpp', 'html', 'css'];
	if (!supported.includes(ext)) return [];

	if (!connectedExts.has(ext)) {
		try {
			await invoke('lsp_start', { ext });
			connectedExts.add(ext);
			messageCallbacks.set(ext, new Set());
			console.log(`[LSP] Started language server for .${ext}`);
		} catch (e) {
			console.error(`[LSP] Failed to start LSP for .${ext}:`, e);
			return [];
		}
	}

	const docUri = documentPath ? pathToUri(documentPath) : `file:///virtual_document.${ext}`;
	const rootUri = workspaceRoot ? pathToUri(workspaceRoot) : 'file:///';

	// CodeMirror LanguageServer options using a custom transport (Tauri IPC)
	const options: any = {
		serverUri: `tauri://lsp/${ext}`, // dummy URI
		rootUri: rootUri, 
		workspaceFolders: workspaceRoot ? [{ name: 'workspace', uri: rootUri }] : null,
		documentUri: docUri,
		languageId: ext,
		transport: {
			// This method is called by CodeMirror when it wants to send JSON-RPC to the server
			send: async (msg: string) => {
				try {
					await invoke('lsp_send', { ext, message: msg });
				} catch (e) {
					console.error(`[LSP] Send error:`, e);
				}
			},
			// This method provides us a callback to push messages from the server into CodeMirror
			onMessage: (cb: any) => {
				const callbacks = messageCallbacks.get(ext);
				if (callbacks) {
					callbacks.add(cb);
				}
				
				if (!unlisteners.has(ext)) {
					listen<any>(`lsp_message_${ext}`, (event: any) => {
						const rawPayload = event.payload;
						
						// Append to Output channel
						if (typeof rawPayload === 'string') {
							appendOutput('LSP Server', `[.${ext}] ${rawPayload.slice(0, 300)}`);
							try {
								const parsed = JSON.parse(rawPayload);
								if (parsed?.method === 'textDocument/publishDiagnostics') {
									handleLspDiagnostics(parsed.params);
								}
							} catch {}
						} else if (typeof rawPayload === 'object') {
							if (rawPayload?.method === 'textDocument/publishDiagnostics') {
								handleLspDiagnostics(rawPayload.params);
							}
						}

						const currentCallbacks = messageCallbacks.get(ext);
						if (currentCallbacks) {
							for (const callback of currentCallbacks) {
								callback(rawPayload);
							}
						}
					}).then((unlisten: any) => {
						unlisteners.set(ext, unlisten);
					});
				}
			},
			onError: (cb: any) => {
			},
			onClose: (cb: any) => {
				const callbacks = messageCallbacks.get(ext);
				if (callbacks) {
					callbacks.delete(cb);
				}
			}
		}
	};

	return languageServerWithTransport(options);
}
