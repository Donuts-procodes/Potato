import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { languageServerWithTransport } from 'codemirror-languageserver';

const connectedExts = new Set<string>();
const unlisteners = new Map<string, UnlistenFn>();

export async function getLspExtension(ext: string): Promise<any> {
	// Only certain extensions map to LSPs we support right now
	const supported = ['rs', 'ts', 'js', 'py', 'go', 'svelte'];
	if (!supported.includes(ext)) return [];

	if (!connectedExts.has(ext)) {
		try {
			await invoke('lsp_start', { ext });
			connectedExts.add(ext);
			console.log(`[LSP] Started language server for .${ext}`);
		} catch (e) {
			console.error(`[LSP] Failed to start LSP for .${ext}:`, e);
			return [];
		}
	}

	// CodeMirror LanguageServer options using a custom transport (Tauri IPC)
	const options: any = {
		serverUri: `tauri://lsp/${ext}`, // dummy URI
		rootUri: 'file:///', // This should ideally be the absolute path to the workspace root
		workspaceFolders: null,
		documentUri: `file:///virtual_document.${ext}`, // Will be overridden by the plugin per-file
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
				if (unlisteners.has(ext)) return;
				
				listen<any>(`lsp_message_${ext}`, (event: any) => {
					cb(event.payload);
				}).then((unlisten: any) => {
					unlisteners.set(ext, unlisten);
				});
			},
			onError: (cb: any) => {
				// We don't have a dedicated error channel right now, but this is required by the interface
			},
			onClose: (cb: any) => {
				// We don't have a specific backend close event right now, but we'll clean up our listeners if needed
				// The CodeMirror client registers a callback here for when the transport is closed.
				const unlisten = unlisteners.get(ext);
				if (unlisten) unlisten();
				unlisteners.delete(ext);
				connectedExts.delete(ext);
			}
		}
	};

	return languageServerWithTransport(options);
}
