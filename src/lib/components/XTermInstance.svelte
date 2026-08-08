<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { workspace, settings } from '$lib/store';
	import { invoke } from '@tauri-apps/api/core';
	import { listen, type UnlistenFn } from '@tauri-apps/api/event';
	import 'xterm/css/xterm.css';

	let { id = 1, selectedShell = 'powershell', isActive = true, onFocus = () => {} } = $props<{ id?: number, selectedShell?: string, isActive?: boolean, onFocus?: () => void }>();

	let container: HTMLElement;
	let term: any;
	let ws = '';
	let unlistenData: UnlistenFn;
	let unlistenExit: UnlistenFn;
	let fitAddon: any;

	function getTerminalTheme() {
		if (typeof document === 'undefined') return {};
		const styles = getComputedStyle(document.documentElement);
		
		const bg = styles.getPropertyValue('--bg-panel').trim() || styles.getPropertyValue('--bg-base').trim() || '#181825';
		const fg = styles.getPropertyValue('--fg-base').trim() || '#cdd6f4';
		const accent = styles.getPropertyValue('--fg-accent').trim() || '#89b4fa';
		const muted = styles.getPropertyValue('--fg-muted').trim() || '#9399b2';
		const error = styles.getPropertyValue('--fg-error').trim() || '#f38ba8';

		return {
			background: bg,
			foreground: fg,
			cursor: accent,
			cursorAccent: bg,
			selectionBackground: 'rgba(255, 255, 255, 0.18)',
			black: bg,
			brightBlack: muted,
			red: error,
			green: '#a6e3a1',
			yellow: '#f9e2af',
			blue: accent,
			magenta: '#cba6f7',
			cyan: '#94e2d5',
			white: fg,
			brightWhite: '#ffffff',
		};
	}

	function updateTerminalTheme() {
		if (term) {
			term.options.theme = getTerminalTheme();
		}
	}

	workspace.subscribe(v => {
		ws = v;
	});

	settings.subscribe(() => {
		setTimeout(updateTerminalTheme, 50);
	});

	export function clearTerminal() {
		if (term) {
			term.clear();
		}
	}

	export function switchShell(newShell: string) {
		if (term) {
			term.write(`\r\n\x1b[33mCannot hot-swap running PTY shell. Please open a new terminal tab.\x1b[0m\r\n`);
		}
	}

	onMount(() => {
		let unmounted = false;
		let observer: MutationObserver | null = null;
		
		(async () => {
			const { Terminal } = await import('xterm');
			const { FitAddon } = await import('@xterm/addon-fit');
		
			if (unmounted) return;

			term = new Terminal({
				theme: getTerminalTheme(),
				fontFamily: "'JetBrains Mono', 'Fira Code', monospace",
				fontSize: 13,
				cursorBlink: true,
			});

			fitAddon = new FitAddon();
			term.loadAddon(fitAddon);
			term.open(container);
			fitAddon.fit();

			// Listen for theme attribute mutations on html element
			observer = new MutationObserver(() => {
				updateTerminalTheme();
			});
			observer.observe(document.documentElement, {
				attributes: true,
				attributeFilter: ['data-theme', 'style']
			});

			// Listen for PTY data
			unlistenData = await listen<number[]>(`pty-data-${id}`, (event) => {
				const data = new Uint8Array(event.payload);
				term.write(data);
			});

			unlistenExit = await listen(`pty-exit-${id}`, () => {
				term.write('\r\n\x1b[31m[Process exited]\x1b[0m\r\n');
			});

			// Spawn PTY in Rust
			try {
				await invoke('spawn_pty', {
					id,
					shell: selectedShell,
					cols: term.cols,
					rows: term.rows,
					cwd: ws || '.'
				});
			} catch (e: any) {
				term.write(`\r\n\x1b[31mFailed to spawn PTY: ${e}\x1b[0m\r\n`);
			}

			// Send input to PTY
			term.onData((data: string) => {
				invoke('write_pty', { id, data }).catch(console.error);
			});

			const ro = new ResizeObserver(() => {
				fitAddon.fit();
				invoke('resize_pty', { id, cols: term.cols, rows: term.rows }).catch(console.error);
			});
			ro.observe(container);
			
			container.addEventListener('focusin', onFocus);
			container.addEventListener('click', onFocus);

			(container as any).cleanup = () => {
				if (observer) observer.disconnect();
				ro.disconnect();
				container.removeEventListener('focusin', onFocus);
				container.removeEventListener('click', onFocus);
				term.dispose();
				if (unlistenData) unlistenData();
				if (unlistenExit) unlistenExit();
			};
		})();

		return () => {
			unmounted = true;
			if ((container as any)?.cleanup) {
				(container as any).cleanup();
			}
		};
	});
</script>

<div class="xterm-wrap" bind:this={container}></div>

<style>
	.xterm-wrap {
		flex: 1;
		min-width: 0;
		padding: 8px 16px;
		overflow: hidden;
		border-right: 1px solid var(--border-color);
	}
	.xterm-wrap:last-child {
		border-right: none;
	}
	
	:global(.xterm-viewport) {
		overflow-y: auto !important;
	}
</style>
