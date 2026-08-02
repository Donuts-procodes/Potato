<script lang="ts">
	import { invoke } from '@tauri-apps/api/core';
	import type { Settings } from '$lib/store';
	import { settings, loadSettings, saveSettings } from '$lib/store';

	let { onClose }: { onClose: () => void } = $props();

	let local = $state<Settings>(JSON.parse(JSON.stringify($settings)));
	let saved = $state(false);
	
	let activeTab = $state('General');
	let editingAction = $state<string | null>(null);

	async function save() {
		await saveSettings(local);
		saved = true;
		setTimeout(() => saved = false, 2000);
	}

	async function pickWorkspace() {
		const path = prompt('Enter full path to workspace folder:');
		if (path) {
			try {
				await invoke('set_workspace', { path });
			} catch (e: any) {
				alert(`Error: ${e}`);
			}
		}
	}
	
	function handleKeydown(e: KeyboardEvent, action: string) {
		e.preventDefault();
		e.stopPropagation();
		
		if (e.key === 'Escape') {
			editingAction = null;
			return;
		}
		
		let parts = [];
		if (e.ctrlKey) parts.push('Ctrl');
		if (e.metaKey) parts.push('Cmd');
		if (e.shiftKey) parts.push('Shift');
		if (e.altKey) parts.push('Alt');
		
		// don't record just modifiers
		if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return;
		
		let key = e.key;
		if (key === ' ') key = 'Space';
		else if (key.length === 1) key = key.toUpperCase();
		
		parts.push(key);
		
		// translate for generic storage
		let str = parts.join('+');
		str = str.replace('Ctrl', 'Mod').replace('Cmd', 'Mod');
		
		local.keybindings[action] = str;
		editingAction = null;
	}
	
	function displayKey(str: string) {
		const isMac = navigator.platform.toUpperCase().indexOf('MAC') >= 0;
		return str.replace(/Mod/g, isMac ? 'Cmd' : 'Ctrl');
	}
</script>

<div class="settings-panel">
	<div class="settings-header">
		<span>SETTINGS</span>
		<button class="close-btn" onclick={onClose}>✕</button>
	</div>
	
	<div class="settings-tabs">
		<button class="tab-btn" class:active={activeTab === 'General'} onclick={() => activeTab = 'General'}>General</button>
		<button class="tab-btn" class:active={activeTab === 'Shortcuts'} onclick={() => activeTab = 'Shortcuts'}>Shortcuts</button>
	</div>

	<div class="settings-body">
		{#if activeTab === 'General'}
			<section>
				<h3>Editor</h3>
				<label>
					Font Size
					<input type="number" bind:value={local.font_size} min={10} max={28} />
				</label>
				<label>
					Tab Size
					<input type="number" bind:value={local.tab_spaces} min={1} max={8} />
				</label>
				<label class="checkbox-label">
					<input type="checkbox" bind:checked={local.word_wrap} />
					Word Wrap
				</label>
			</section>

			<section>
				<h3>AI Agent</h3>
				<label>
					OpenAI API Key
					<input type="password" bind:value={local.openai_api_key} placeholder="sk-..." />
				</label>
				<label>
					Base URL
					<input type="text" bind:value={local.openai_base_url} placeholder="https://api.openai.com/v1" />
				</label>
			</section>

			<section>
				<h3>Workspace</h3>
				<button class="pick-btn" onclick={pickWorkspace}>Change Workspace Folder</button>
			</section>
		{:else if activeTab === 'Shortcuts'}
			<section class="shortcuts-section">
				<p class="hint">Click a binding to edit. Press Esc to cancel.</p>
				<div class="shortcuts-list">
					{#each Object.entries(local.keybindings) as [action, shortcut]}
						<div class="shortcut-row">
							<span class="action-name">{action}</span>
							{#if editingAction === action}
								<!-- svelte-ignore a11y_autofocus -->
								<input 
									type="text" 
									class="shortcut-input editing" 
									value="Press keys..." 
									autofocus 
									onkeydown={(e) => handleKeydown(e, action)}
									onblur={() => editingAction = null}
								/>
							{:else}
								<button class="shortcut-input" onclick={() => editingAction = action}>
									{displayKey(shortcut)}
								</button>
							{/if}
						</div>
					{/each}
				</div>
			</section>
		{/if}

		<div class="actions">
			<button class="save-btn" onclick={save}>
				{saved ? '✓ Saved!' : 'Save Settings'}
			</button>
		</div>
	</div>
</div>

<style>
	.settings-panel {
		display: flex;
		flex-direction: column;
		height: 100%;
		background-color: var(--bg-panel);
	}
	.settings-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 8px 12px;
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 1px;
		color: var(--fg-muted);
		border-bottom: 1px solid var(--border-color);
	}
	.settings-tabs {
		display: flex;
		border-bottom: 1px solid var(--border-color);
		background-color: rgba(0,0,0,0.1);
	}
	.tab-btn {
		flex: 1;
		background: none;
		border: none;
		padding: 8px;
		color: var(--fg-muted);
		font-size: 12px;
		cursor: pointer;
		border-bottom: 2px solid transparent;
	}
	.tab-btn.active {
		color: var(--fg-base);
		border-bottom-color: var(--accent);
		background-color: var(--bg-panel);
	}
	.close-btn {
		background: none;
		border: none;
		color: var(--fg-muted);
		cursor: pointer;
		font-size: 14px;
	}
	.close-btn:hover { color: var(--fg-base); }
	.settings-body {
		flex: 1;
		overflow-y: auto;
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 24px;
	}
	section {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	.shortcuts-section {
		flex: 1;
		display: flex;
		flex-direction: column;
		overflow: hidden;
	}
	.hint {
		font-size: 11px;
		color: var(--fg-muted);
		margin: 0;
	}
	.shortcuts-list {
		display: flex;
		flex-direction: column;
		gap: 4px;
		overflow-y: auto;
		flex: 1;
		padding-right: 4px;
	}
	.shortcut-row {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 6px;
		background-color: var(--bg-base);
		border-radius: 4px;
		font-size: 12px;
	}
	.action-name {
		color: var(--fg-base);
	}
	.shortcut-input {
		background-color: rgba(255,255,255,0.05);
		border: 1px solid var(--border-color);
		color: var(--fg-accent);
		padding: 4px 8px;
		border-radius: 4px;
		font-family: monospace;
		font-size: 11px;
		min-width: 100px;
		text-align: center;
		cursor: pointer;
		outline: none;
	}
	.shortcut-input:hover {
		background-color: rgba(255,255,255,0.1);
	}
	.shortcut-input.editing {
		background-color: var(--accent);
		color: #fff;
		border-color: var(--accent);
		cursor: text;
	}
	h3 {
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 1px;
		color: var(--fg-accent);
		text-transform: uppercase;
		margin: 0;
		padding-bottom: 8px;
		border-bottom: 1px solid var(--border-color);
	}
	label {
		display: flex;
		flex-direction: column;
		gap: 4px;
		font-size: 12px;
		color: var(--fg-muted);
	}
	.checkbox-label {
		flex-direction: row;
		align-items: center;
		gap: 8px;
		cursor: pointer;
	}
	input[type="text"]:not(.shortcut-input), input[type="password"], input[type="number"] {
		background-color: var(--bg-base);
		border: 1px solid var(--border-color);
		color: var(--fg-base);
		padding: 6px 10px;
		border-radius: 4px;
		outline: none;
		font-size: 13px;
		font-family: var(--font-sans);
	}
	input:focus:not(.shortcut-input) { border-color: var(--fg-accent); }
	input[type="checkbox"] {
		width: 16px;
		height: 16px;
		accent-color: var(--fg-accent);
	}
	.pick-btn, .save-btn {
		padding: 8px 16px;
		border-radius: 4px;
		border: none;
		cursor: pointer;
		font-size: 13px;
		font-family: var(--font-sans);
	}
	.pick-btn {
		background-color: var(--bg-active);
		color: var(--fg-base);
	}
	.save-btn {
		background-color: var(--fg-accent);
		color: white;
		margin-top: auto;
	}
	.save-btn:hover { filter: brightness(1.2); }
	.actions { padding-top: 8px; display: flex; flex-direction: column; }
</style>
