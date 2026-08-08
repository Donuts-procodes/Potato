<script lang="ts">
	import { 
		currentVimMode, showExPrompt, exCommandText, 
		vimStatusMessage, executeExCommand 
	} from '$lib/vimEngine';
	import { isVimMode, toggleVimMode } from '$lib/store';
	import { Keyboard, Check, Terminal, ToggleLeft, ToggleRight } from 'lucide-svelte';

	let inputEl = $state<HTMLInputElement | null>(null);
	let outputMessage = $state<string | null>(null);

	$effect(() => {
		if ($showExPrompt && inputEl) {
			inputEl.focus();
		}
	});

	async function handleExSubmit() {
		const res = await executeExCommand($exCommandText);
		outputMessage = res;
		showExPrompt.set(false);
		exCommandText.set('');
		setTimeout(() => outputMessage = null, 3000);
	}

	function handleExKeyDown(e: KeyboardEvent) {
		if (e.key === 'Enter') {
			handleExSubmit();
		} else if (e.key === 'Escape') {
			showExPrompt.set(false);
			exCommandText.set('');
		}
	}
</script>

<div class="vim-status-wrapper">
	<!-- Ex Command Prompt Line (Active when : is pressed) -->
	{#if $showExPrompt}
		<div class="ex-command-line">
			<span class="ex-colon">:</span>
			<!-- svelte-ignore a11y_autofocus -->
			<input 
				type="text" 
				class="ex-input" 
				bind:this={inputEl}
				bind:value={$exCommandText} 
				onkeydown={handleExKeyDown}
				autofocus
				placeholder="type :w, :q, :wq, or :%s/find/replace/g"
			/>
		</div>
	{/if}

	<!-- Vim / VS Code Mode Switcher & Status Footer -->
	<div class="vim-status-bar">
		<div class="mode-group">
			<button class="toggle-mode-btn" onclick={toggleVimMode} title="Click to toggle between Vim Modal and VS Code Keybindings">
				{#if $isVimMode}
					<span class="mode-indicator vim">🟢 Vim / Neovim</span>
				{:else}
					<span class="mode-indicator vscode">⌨️ VS Code</span>
				{/if}
			</button>

			{#if $isVimMode}
				<div class="vim-mode-badge" class:normal={$currentVimMode === 'NORMAL'} class:insert={$currentVimMode === 'INSERT'} class:visual={$currentVimMode === 'VISUAL'}>
					-- {$currentVimMode} --
				</div>
			{/if}
		</div>

		{#if outputMessage || $vimStatusMessage}
			<div class="vim-msg">
				{outputMessage || $vimStatusMessage}
			</div>
		{/if}

		<div class="vim-hints">
			{#if $isVimMode}
				<span>Press <strong>Esc</strong> for Normal, <strong>i</strong> for Insert, <strong>:w</strong> to Save</span>
			{:else}
				<span>Standard VS Code Shortcuts active (Ctrl+S, Ctrl+P, Ctrl+F, Ctrl+Z)</span>
			{/if}
		</div>
	</div>
</div>

<style>
	.vim-status-wrapper {
		display: flex;
		flex-direction: column;
		background-color: #181a1f;
		border-top: 1px solid var(--border-color);
		font-family: var(--font-mono);
		font-size: 11px;
	}

	.ex-command-line {
		display: flex;
		align-items: center;
		padding: 4px 12px;
		background-color: #121417;
		border-bottom: 1px solid var(--border-color);
	}
	.ex-colon {
		color: #e5c07b;
		font-weight: 700;
		font-size: 13px;
		margin-right: 6px;
	}
	.ex-input {
		flex: 1;
		background: none;
		border: none;
		color: #ffffff;
		font-family: var(--font-mono);
		font-size: 12px;
		outline: none;
	}

	.vim-status-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 3px 12px;
		height: 24px;
		color: var(--fg-muted);
	}

	.mode-group {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.toggle-mode-btn {
		background: #21262d;
		border: 1px solid var(--border-color);
		border-radius: 4px;
		padding: 1px 7px;
		cursor: pointer;
		font-family: var(--font-mono);
		font-size: 11px;
		transition: all 0.15s ease;
		display: flex;
		align-items: center;
	}
	.toggle-mode-btn:hover {
		background: #30363d;
		border-color: #58a6ff;
	}

	.mode-indicator.vim {
		color: #4ade80;
		font-weight: 600;
	}
	.mode-indicator.vscode {
		color: #60a5fa;
		font-weight: 600;
	}

	.vim-mode-badge {
		font-weight: 700;
		letter-spacing: 0.5px;
		padding: 1px 6px;
		border-radius: 3px;
	}
	.vim-mode-badge.normal {
		background-color: #22c55e;
		color: #000000;
	}
	.vim-mode-badge.insert {
		background-color: #3b82f6;
		color: #ffffff;
	}
	.vim-mode-badge.visual {
		background-color: #a855f7;
		color: #ffffff;
	}

	.vim-msg {
		color: #e5c07b;
		font-weight: 500;
	}

	.vim-hints {
		font-size: 10px;
		color: var(--fg-muted);
	}
	.vim-hints strong { color: var(--fg-base); }
</style>
