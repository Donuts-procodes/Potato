<script lang="ts">
	import { onMount } from 'svelte';
	import { runTerminalCommand, workspace } from '$lib/store';
	import 'xterm/css/xterm.css';

	let { selectedShell = 'powershell', isActive = true, onFocus = () => {} } = $props<{ selectedShell?: string, isActive?: boolean, onFocus?: () => void }>();

	let container: HTMLElement;
	let term: any;
	let currentLine = '';
	let ws = '';
	
	let promptFn: () => void = () => {};

	workspace.subscribe(v => {
		ws = v;
	});

	export function clearTerminal() {
		if (term) {
			term.clear();
			term.write('\x1b[2J\x1b[3J\x1b[H');
			promptFn();
		}
	}

	export function switchShell(newShell: string) {
		term.write(`\r\n\x1b[33mSwitched shell to ${newShell}\x1b[0m`);
		promptFn();
	}

	onMount(() => {
		let unmounted = false;
		let fit: any;
		
		(async () => {
			const { Terminal } = await import('xterm');
			const { FitAddon } = await import('@xterm/addon-fit');
		
			if (unmounted) return;

			term = new Terminal({
				theme: {
					background: '#21252b',
					foreground: '#abb2bf',
					cursor: '#528bff',
					black: '#282c34',
					brightBlack: '#4b5263',
					red: '#e06c75',
					green: '#98c379',
					yellow: '#e5c07b',
					blue: '#61afef',
					magenta: '#c678dd',
					cyan: '#56b6c2',
					white: '#abb2bf',
					brightWhite: '#ffffff',
				},
				fontFamily: "'JetBrains Mono', 'Fira Code', monospace",
				fontSize: 13,
				cursorBlink: true,
				convertEol: true,
			});

			fit = new FitAddon();
			term.loadAddon(fit);
			term.open(container);
			fit.fit();

			promptFn = () => {
				const displayWs = ws || '~';
				if (selectedShell === 'powershell') {
					term.write(`\r\nPS ${displayWs}> `);
				} else if (selectedShell === 'bash') {
					term.write(`\r\n\x1b[32m${displayWs}\x1b[0m $ `);
				} else {
					term.write(`\r\n${displayWs}> `);
				}
			};

			term.write('  \x1b[36mPotato IDE Terminal\x1b[0m — type commands below\r\n');
			promptFn();

			let history: string[] = [];
			let historyIndex = -1;

			term.onKey(async ({ key, domEvent }: any) => {
				const ev = domEvent as KeyboardEvent;

				if (ev.ctrlKey && ev.key === 'c') {
					currentLine = '';
					term.write('^C\r\n');
					promptFn();
					return;
				}

				if (ev.ctrlKey && ev.key === 'v') {
					try {
						const text = await navigator.clipboard.readText();
						currentLine += text;
						term.write(text);
					} catch(e) {}
					return;
				}

				const code = ev.keyCode;

				if (code === 13) { // Enter
					term.write('\r\n');
					if (currentLine.trim()) {
						const cmd = currentLine.trim();
						history.push(cmd);
						historyIndex = history.length;
						currentLine = '';
						try {
							const out = await runTerminalCommand(cmd, selectedShell);
							if (out) term.write(out.replace(/\n/g, '\r\n'));
						} catch (e: any) {
							term.write(`\x1b[31m${e}\x1b[0m`);
						}
					}
					promptFn();
				} else if (code === 8) { // Backspace
					if (currentLine.length > 0) {
						currentLine = currentLine.slice(0, -1);
						term.write('\b \b');
					}
				} else if (code === 38) { // Up Arrow
					if (historyIndex > 0) {
						while(currentLine.length > 0) { term.write('\b \b'); currentLine = currentLine.slice(0, -1); }
						historyIndex--;
						currentLine = history[historyIndex];
						term.write(currentLine);
					}
				} else if (code === 40) { // Down Arrow
					if (historyIndex < history.length - 1) {
						while(currentLine.length > 0) { term.write('\b \b'); currentLine = currentLine.slice(0, -1); }
						historyIndex++;
						currentLine = history[historyIndex];
						term.write(currentLine);
					} else if (historyIndex === history.length - 1) {
						while(currentLine.length > 0) { term.write('\b \b'); currentLine = currentLine.slice(0, -1); }
						historyIndex++;
						currentLine = '';
					}
				} else if (!ev.altKey && !ev.ctrlKey && !ev.metaKey && key.length === 1) {
					currentLine += key;
					term.write(key);
				}
			});

			import('$lib/store').then(({ terminalCommandQueue }) => {
				const unsub = terminalCommandQueue.subscribe(cmd => {
					// Hack: when a command is queued, run it in the currently active group's first or active terminal.
					// We'll just check if this terminal's container is visible/attached.
					if (cmd && container && container.offsetParent !== null && isActive) {
						term.write(cmd + '\r\n');
						
						// Try to run it natively via backend
						runTerminalCommand(cmd, selectedShell).then(out => {
							if (out) term.write(out.replace(/\n/g, '\r\n'));
							promptFn();
						}).catch((e: any) => {
							term.write(`\x1b[31m${e}\x1b[0m`);
							promptFn();
						});
					}
				});
				(container as any).cleanupQueue = unsub;
			});

			const ro = new ResizeObserver(() => fit.fit());
			ro.observe(container);
			
			container.addEventListener('focusin', onFocus);
			container.addEventListener('click', onFocus);

			// Save cleanup
			(container as any).cleanup = () => {
				ro.disconnect();
				container.removeEventListener('focusin', onFocus);
				container.removeEventListener('click', onFocus);
				term.dispose();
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
	
	/* Xterm overrides */
	:global(.xterm-viewport) {
		overflow-y: auto !important;
	}
</style>
