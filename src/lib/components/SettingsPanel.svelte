<script lang="ts">
	import { onMount } from 'svelte';
	import { Search, X, Sliders, Check, Folder, Key, Bot, Monitor, Code } from 'lucide-svelte';
	import { invoke } from '@tauri-apps/api/core';
	import type { Settings } from '$lib/store';
	import { settings, saveSettings, applyTheme } from '$lib/store';

	let { onClose }: { onClose: () => void } = $props();

	let local = $state<Settings>(JSON.parse(JSON.stringify($settings)));
	let saved = $state(false);
	
	let activeScope = $state<'User' | 'Workspace' | 'Potato IDE Settings'>('User');
	let activeCategory = $state('Commonly Used');
	let searchQuery = $state('');
	let editingAction = $state<string | null>(null);

	const categories = [
		{ id: 'Commonly Used', label: 'Commonly Used', icon: Sliders },
		{ id: 'Text Editor', label: 'Text Editor', icon: Code },
		{ id: 'Workbench', label: 'Workbench', icon: Monitor },
		{ id: 'Features', label: 'AI & Features', icon: Bot },
		{ id: 'Keyboard Shortcuts', label: 'Shortcuts', icon: Key },
	];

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
		
		if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return;
		
		let key = e.key;
		if (key === ' ') key = 'Space';
		else if (key.length === 1) key = key.toUpperCase();
		
		parts.push(key);
		
		let str = parts.join('+');
		str = str.replace('Ctrl', 'Mod').replace('Cmd', 'Mod');
		
		local.keybindings[action] = str;
		editingAction = null;
	}
	
	function displayKey(str: string) {
		const isMac = navigator.platform.toUpperCase().indexOf('MAC') >= 0;
		return str.replace(/Mod/g, isMac ? 'Cmd' : 'Ctrl');
	}

	function handleGlobalKeyDown(e: KeyboardEvent) {
		if (e.key === 'Escape' && !editingAction) {
			onClose();
		}
	}

	onMount(() => {
		window.addEventListener('keydown', handleGlobalKeyDown);
		return () => window.removeEventListener('keydown', handleGlobalKeyDown);
	});
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div class="modal-backdrop" role="dialog" aria-modal="true" tabindex="-1" onclick={onClose} onkeydown={(e) => e.key === 'Escape' && onClose()}>
	<!-- svelte-ignore a11y_click_events_have_key_events -->
	<div class="settings-dialog" role="document" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()}>
		<!-- Search Header -->
		<div class="dialog-header">
			<div class="search-bar-container">
				<Search size={16} class="search-icon" />
				<input 
					type="text" 
					class="search-input" 
					placeholder="Search settings" 
					bind:value={searchQuery}
				/>
				<button class="dialog-close-btn" onclick={onClose} title="Close (Esc)">
					<X size={18} />
				</button>
			</div>

			<!-- Scope Navigation Tabs -->
			<div class="scope-tabs">
				<button 
					class="scope-tab" 
					class:active={activeScope === 'User'} 
					onclick={() => activeScope = 'User'}
				>
					User
				</button>
				<button 
					class="scope-tab" 
					class:active={activeScope === 'Workspace'} 
					onclick={() => activeScope = 'Workspace'}
				>
					Workspace
				</button>
				<button 
					class="scope-tab" 
					class:active={activeScope === 'Potato IDE Settings'} 
					onclick={() => activeScope = 'Potato IDE Settings'}
				>
					Potato IDE Settings
				</button>
			</div>
		</div>

		<!-- Dialog Main Body -->
		<div class="dialog-body">
			<!-- Left Navigation Sidebar -->
			<nav class="categories-sidebar">
				{#each categories as cat}
					<button 
						class="category-btn" 
						class:active={activeCategory === cat.id && !searchQuery} 
						onclick={() => { activeCategory = cat.id; searchQuery = ''; }}
					>
						<span class="cat-label">{cat.label}</span>
					</button>
				{/each}
			</nav>

			<!-- Right Content Settings Panel -->
			<div class="settings-content">
				{#if searchQuery}
					<h2 class="section-title">Search Results for "{searchQuery}"</h2>
				{:else}
					<h2 class="section-title">{activeCategory}</h2>
				{/if}

				<div class="settings-scroll-area">
					{#if (!searchQuery && activeCategory === 'Commonly Used') || (searchQuery && 'font size tab auto save word wrap'.includes(searchQuery.toLowerCase()))}
						<!-- Commonly Used Section -->
						<div class="setting-item">
							<div class="setting-header">
								<span class="setting-title">Editor: Font Size</span>
								<span class="setting-desc">Controls the font size in pixels across all open editor windows.</span>
							</div>
							<div class="setting-control">
								<input type="number" bind:value={local.font_size} min={10} max={32} class="number-input" />
							</div>
						</div>

						<div class="setting-item">
							<div class="setting-header">
								<span class="setting-title">Editor: Tab Size</span>
								<span class="setting-desc">The number of spaces a tab is equal to in source files.</span>
							</div>
							<div class="setting-control">
								<input type="number" bind:value={local.tab_spaces} min={1} max={8} class="number-input" />
							</div>
						</div>

						<div class="setting-item">
							<div class="setting-header">
								<span class="setting-title">Editor: Word Wrap</span>
								<span class="setting-desc">Controls how lines should wrap in the CodeMirror editor view.</span>
							</div>
							<div class="setting-control">
								<label class="checkbox-wrapper">
									<input type="checkbox" bind:checked={local.word_wrap} />
									<span>Enable soft line wrapping</span>
								</label>
							</div>
						</div>
					{/if}

					{#if (!searchQuery && activeCategory === 'Text Editor') || (searchQuery && 'font tab editor wrap'.includes(searchQuery.toLowerCase()))}
						<div class="setting-item">
							<div class="setting-header">
								<span class="setting-title">Editor: Font Family</span>
								<span class="setting-desc">Controls the font family used in editor code views.</span>
							</div>
							<div class="setting-control">
								<input type="text" value="'JetBrains Mono', Consolas, monospace" readonly class="text-input" />
							</div>
						</div>
					{/if}

					{#if (!searchQuery && activeCategory === 'Features') || (searchQuery && 'ai openai gemini anthropic claude model key api url provider'.includes(searchQuery.toLowerCase()))}
						<!-- AI Provider Selector -->
						<div class="setting-item">
							<div class="setting-header">
								<span class="setting-title">AI Provider</span>
								<span class="setting-desc">Choose your preferred AI service (OpenAI, Google Gemini, Anthropic Claude, Ollama, or Custom).</span>
							</div>
							<div class="setting-control">
								<select bind:value={local.ai_provider} onchange={() => {
									if (local.ai_provider === 'openai') local.ai_model = 'gpt-4o';
									else if (local.ai_provider === 'gemini') local.ai_model = 'gemini-2.5-flash';
									else if (local.ai_provider === 'anthropic') local.ai_model = 'claude-3-7-sonnet';
									else if (local.ai_provider === 'ollama') local.ai_model = 'deepseek-r1';
									else local.ai_model = 'custom-model';
								}} class="text-input">
									<option value="openai">OpenAI</option>
									<option value="gemini">Google Gemini</option>
									<option value="anthropic">Anthropic Claude</option>
									<option value="ollama">Ollama / Local LLM</option>
									<option value="custom">Custom / OpenAI Compatible</option>
								</select>
							</div>
						</div>

						<!-- AI Model Selector -->
						<div class="setting-item">
							<div class="setting-header">
								<span class="setting-title">AI Model</span>
								<span class="setting-desc">Select the specific LLM model version for code assistance and generation.</span>
							</div>
							<div class="setting-control">
								{#if local.ai_provider === 'openai'}
									<select bind:value={local.ai_model} class="text-input">
										<option value="gpt-4o">gpt-4o (Recommended)</option>
										<option value="gpt-4o-mini">gpt-4o-mini</option>
										<option value="o1">o1 (Advanced Reasoning)</option>
										<option value="o1-mini">o1-mini</option>
										<option value="o3-mini">o3-mini</option>
										<option value="gpt-4-turbo">gpt-4-turbo</option>
									</select>
								{:else if local.ai_provider === 'gemini'}
									<select bind:value={local.ai_model} class="text-input">
										<option value="gemini-2.5-flash">gemini-2.5-flash (Fast & Capable)</option>
										<option value="gemini-2.5-pro">gemini-2.5-pro (Highest Quality)</option>
										<option value="gemini-2.0-flash">gemini-2.0-flash</option>
										<option value="gemini-1.5-pro">gemini-1.5-pro</option>
										<option value="gemini-1.5-flash">gemini-1.5-flash</option>
									</select>
								{:else if local.ai_provider === 'anthropic'}
									<select bind:value={local.ai_model} class="text-input">
										<option value="claude-3-7-sonnet">claude-3-7-sonnet (Hybrid Reasoning)</option>
										<option value="claude-3-5-sonnet">claude-3-5-sonnet (SOTA Coding)</option>
										<option value="claude-3-5-haiku">claude-3-5-haiku (Lightning Fast)</option>
										<option value="claude-3-opus">claude-3-opus</option>
									</select>
								{:else if local.ai_provider === 'ollama'}
									<select bind:value={local.ai_model} class="text-input">
										<option value="deepseek-r1">deepseek-r1 (Local Reasoning)</option>
										<option value="llama3.3">llama3.3:70b</option>
										<option value="qwen2.5-coder">qwen2.5-coder:32b</option>
										<option value="mistral">mistral:7b</option>
									</select>
								{:else}
									<input type="text" bind:value={local.ai_model} placeholder="e.g. llama3-70b-instruct" class="text-input" />
								{/if}
							</div>
						</div>

						<!-- Provider Specific Keys & Endpoints -->
						{#if local.ai_provider === 'gemini'}
							<div class="setting-item">
								<div class="setting-header">
									<span class="setting-title">Google Gemini API Key</span>
									<span class="setting-desc">Enter your Google AI Studio secret API key (`AIzaSy...`).</span>
								</div>
								<div class="setting-control">
									<input type="password" bind:value={local.gemini_api_key} placeholder="AIzaSy..." class="text-input" />
								</div>
							</div>
						{:else if local.ai_provider === 'anthropic'}
							<div class="setting-item">
								<div class="setting-header">
									<span class="setting-title">Anthropic API Key</span>
									<span class="setting-desc">Enter your Anthropic secret API key (`sk-ant-...`).</span>
								</div>
								<div class="setting-control">
									<input type="password" bind:value={local.anthropic_api_key} placeholder="sk-ant-api03-..." class="text-input" />
								</div>
							</div>
						{:else if local.ai_provider === 'ollama'}
							<div class="setting-item">
								<div class="setting-header">
									<span class="setting-title">Ollama API Endpoint</span>
									<span class="setting-desc">Configure your local Ollama server address.</span>
								</div>
								<div class="setting-control">
									<input type="text" bind:value={local.openai_base_url} placeholder="http://localhost:11434/v1" class="text-input" />
								</div>
							</div>
						{:else}
							<div class="setting-item">
								<div class="setting-header">
									<span class="setting-title">OpenAI API Key</span>
									<span class="setting-desc">Enter your secret API key (`sk-...`) to activate local AI copilot.</span>
								</div>
								<div class="setting-control">
									<input type="password" bind:value={local.openai_api_key} placeholder="sk-proj-..." class="text-input" />
								</div>
							</div>

							<div class="setting-item">
								<div class="setting-header">
									<span class="setting-title">API Base URL</span>
									<span class="setting-desc">Configure custom endpoint URL for OpenAI or compatible proxies.</span>
								</div>
								<div class="setting-control">
									<input type="text" bind:value={local.openai_base_url} placeholder="https://api.openai.com/v1" class="text-input" />
								</div>
							</div>
						{/if}
					{/if}

					{#if (!searchQuery && activeCategory === 'Workbench') || (searchQuery && 'workspace folder project theme color icon product dark dracula monokai'.includes(searchQuery.toLowerCase()))}
						<div class="setting-item">
							<div class="setting-header">
								<span class="setting-title">Workbench: Color Theme</span>
								<span class="setting-desc">Specifies the color theme used in the Potato IDE user interface. (Shortcut: Ctrl+K Ctrl+T)</span>
							</div>
							<div class="setting-control">
								<select bind:value={local.theme} onchange={() => applyTheme(local.theme)} class="text-input">
									<option value="One Dark Pro">One Dark Pro (Default)</option>
									<option value="Dracula">Dracula</option>
									<option value="Midnight Dracula">Midnight Dracula</option>
									<option value="Tokyo Night">Tokyo Night</option>
									<option value="GitHub Dark">GitHub Dark</option>
									<option value="Monokai">Monokai</option>
									<option value="Monokai Dimmed">Monokai Dimmed</option>
									<option value="Mayukai Mirage">Mayukai Mirage</option>
									<option value="Mayukai Mirage Gruvbox Darktooth">Mayukai Mirage Gruvbox Darktooth</option>
									<option value="Mayukai Mono">Mayukai Mono</option>
									<option value="Mayukai Reversal">Mayukai Reversal</option>
									<option value="Mayukai Semantic Mirage">Mayukai Semantic Mirage</option>
									<option value="Mayukai Sunset">Mayukai Sunset</option>
									<option value="Plum">Plum</option>
									<option value="Nord">Nord</option>
									<option value="Catppuccin Mocha">Catppuccin Mocha</option>
									<option value="SynthWave '84">SynthWave '84</option>
									<option value="Cyberpunk 2077">Cyberpunk 2077</option>
									<option value="Gruvbox Dark">Gruvbox Dark</option>
									<option value="Solarized Light">Solarized Light</option>
								</select>
							</div>
						</div>

						<div class="setting-item">
							<div class="setting-header">
								<span class="setting-title">Workbench: File Icon Theme</span>
								<span class="setting-desc">Specifies the file icon theme used in the file tree explorer.</span>
							</div>
							<div class="setting-control">
								<select bind:value={local.file_icon_theme} class="text-input">
									<option value="Material Icon Theme">Material Icon Theme (Default)</option>
									<option value="VS Code (Minimal)">VS Code (Minimal)</option>
									<option value="Seti (Monokai)">Seti (Monokai)</option>
									<option value="Fluent Icons">Fluent Icons</option>
								</select>
							</div>
						</div>

						<div class="setting-item">
							<div class="setting-header">
								<span class="setting-title">Workbench: Product Icon Theme</span>
								<span class="setting-desc">Specifies the icon theme used for UI actions and titlebars.</span>
							</div>
							<div class="setting-control">
								<select bind:value={local.product_icon_theme} class="text-input">
									<option value="Default (Codicon)">Default (Codicon)</option>
									<option value="Minimalist">Minimalist</option>
									<option value="Fluent UI">Fluent UI</option>
								</select>
							</div>
						</div>

						<div class="setting-item">
							<div class="setting-header">
								<span class="setting-title">Workspace: Root Directory</span>
								<span class="setting-desc">Change current workspace folder path for Potato IDE.</span>
							</div>
							<div class="setting-control">
								<button class="action-btn-primary" onclick={pickWorkspace}>
									<Folder size={14} /> Change Workspace Folder
								</button>
							</div>
						</div>
					{/if}

					{#if (!searchQuery && activeCategory === 'Keyboard Shortcuts') || (searchQuery && 'shortcut key keybinding hotkey'.includes(searchQuery.toLowerCase()))}
						<div class="shortcuts-container">
							<p class="shortcuts-hint">Click any keybinding box to record a new shortcut combination. Press Esc to cancel.</p>
							<div class="shortcuts-grid">
								{#each Object.entries(local.keybindings) as [action, shortcut]}
									<div class="shortcut-item">
										<span class="shortcut-action">{action}</span>
										{#if editingAction === action}
											<!-- svelte-ignore a11y_autofocus -->
											<input 
												type="text" 
												class="key-box editing" 
												value="Press key combination..." 
												autofocus 
												onkeydown={(e) => handleKeydown(e, action)}
												onblur={() => editingAction = null}
											/>
										{:else}
											<button class="key-box" onclick={() => editingAction = action}>
												{displayKey(shortcut)}
											</button>
										{/if}
									</div>
								{/each}
							</div>
						</div>
					{/if}
				</div>

				<!-- Footer Save Bar -->
				<div class="dialog-footer">
					<button class="save-button" onclick={save}>
						{#if saved}
							<Check size={14} /> Saved Settings!
						{:else}
							Save Changes
						{/if}
					</button>
				</div>
			</div>
		</div>
	</div>
</div>

<style>
	/* Fullscreen Modal Backdrop Overlay */
	.modal-backdrop {
		position: fixed;
		top: 0;
		left: 0;
		right: 0;
		bottom: 0;
		background-color: rgba(0, 0, 0, 0.7);
		backdrop-filter: blur(4px);
		z-index: 9999;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 24px;
	}

	/* Dialog Window Container */
	.settings-dialog {
		width: 900px;
		max-width: 95vw;
		height: 650px;
		max-height: 90vh;
		background-color: var(--bg-panel, #1e1e2e);
		border: 1px solid var(--border-color, #313244);
		border-radius: 8px;
		box-shadow: 0 16px 40px rgba(0, 0, 0, 0.6);
		display: flex;
		flex-direction: column;
		overflow: hidden;
	}

	/* Header with Search and Scope Tabs */
	.dialog-header {
		display: flex;
		flex-direction: column;
		background-color: var(--bg-primary, #181825);
		border-bottom: 1px solid var(--border-color, #313244);
	}

	.search-bar-container {
		display: flex;
		align-items: center;
		padding: 12px 16px;
		gap: 10px;
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
	}

	.search-input {
		flex: 1;
		background: transparent;
		border: none;
		outline: none;
		color: var(--fg-base, #cdd6f4);
		font-size: 14px;
		font-family: inherit;
	}

	.dialog-close-btn {
		background: none;
		border: none;
		color: var(--fg-muted, #9399b2);
		cursor: pointer;
		padding: 4px;
		border-radius: 4px;
		display: flex;
		align-items: center;
		justify-content: center;
		transition: all 0.2s;
	}

	.dialog-close-btn:hover {
		background-color: var(--bg-hover, rgba(255, 255, 255, 0.1));
		color: var(--fg-base, #ffffff);
	}

	/* Scope Tabs (User, Workspace, Potato IDE Settings) */
	.scope-tabs {
		display: flex;
		gap: 24px;
		padding: 0 16px;
	}

	.scope-tab {
		background: none;
		border: none;
		color: var(--fg-muted, #a6adc8);
		padding: 10px 0;
		font-size: 13px;
		cursor: pointer;
		position: relative;
		transition: color 0.2s;
	}

	.scope-tab:hover {
		color: var(--fg-base, #cdd6f4);
	}

	.scope-tab.active {
		color: var(--fg-base, #ffffff);
		font-weight: 600;
	}

	.scope-tab.active::after {
		content: '';
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 2px;
		background-color: var(--accent, #89b4fa);
	}

	/* Dialog Main Split Layout */
	.dialog-body {
		display: flex;
		flex: 1;
		overflow: hidden;
	}

	/* Left Navigation Sidebar */
	.categories-sidebar {
		width: 220px;
		border-right: 1px solid var(--border-color, #313244);
		background-color: var(--bg-primary, #181825);
		padding: 12px 8px;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.category-btn {
		display: flex;
		align-items: center;
		gap: 10px;
		background: none;
		border: none;
		color: var(--fg-muted, #a6adc8);
		padding: 8px 12px;
		border-radius: 6px;
		font-size: 13px;
		cursor: pointer;
		text-align: left;
		transition: all 0.2s;
	}

	.category-btn:hover {
		background-color: var(--bg-hover, rgba(255, 255, 255, 0.05));
		color: var(--fg-base, #cdd6f4);
	}

	.category-btn.active {
		background-color: rgba(137, 180, 250, 0.15);
		color: var(--accent, #89b4fa);
		font-weight: 600;
	}

	/* Right Content Panel */
	.settings-content {
		flex: 1;
		display: flex;
		flex-direction: column;
		padding: 20px 24px;
		overflow: hidden;
		background-color: var(--bg-panel, #1e1e2e);
	}

	.section-title {
		font-size: 20px;
		font-weight: 600;
		color: var(--fg-base, #cdd6f4);
		margin: 0 0 16px 0;
	}

	.settings-scroll-area {
		flex: 1;
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		gap: 24px;
		padding-right: 8px;
	}

	/* Setting Item Card */
	.setting-item {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding-bottom: 16px;
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
	}

	.setting-header {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.setting-title {
		font-size: 14px;
		font-weight: 600;
		color: var(--fg-base, #cdd6f4);
	}

	.setting-desc {
		font-size: 12px;
		color: var(--fg-muted, #9399b2);
		line-height: 1.4;
	}

	.setting-control {
		margin-top: 4px;
	}

	.number-input, .text-input {
		background-color: var(--bg-primary, #181825);
		border: 1px solid var(--border-color, #313244);
		color: var(--fg-base, #cdd6f4);
		padding: 8px 12px;
		border-radius: 6px;
		font-size: 13px;
		width: 320px;
		max-width: 100%;
		outline: none;
	}

	.number-input:focus, .text-input:focus {
		border-color: var(--accent, #89b4fa);
	}

	.checkbox-wrapper {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 13px;
		color: var(--fg-base);
		cursor: pointer;
	}

	.action-btn-primary {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		background-color: var(--accent, #89b4fa);
		color: #11111b;
		border: none;
		padding: 8px 16px;
		border-radius: 6px;
		font-size: 13px;
		font-weight: 600;
		cursor: pointer;
		transition: filter 0.2s;
	}

	.action-btn-primary:hover {
		filter: brightness(1.1);
	}

	/* Shortcuts Grid */
	.shortcuts-container {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.shortcuts-hint {
		font-size: 12px;
		color: var(--fg-muted);
		margin: 0;
	}

	.shortcuts-grid {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.shortcut-item {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 8px 12px;
		background-color: var(--bg-primary, #181825);
		border-radius: 6px;
	}

	.shortcut-action {
		font-size: 13px;
		color: var(--fg-base);
	}

	.key-box {
		background-color: rgba(255, 255, 255, 0.08);
		border: 1px solid var(--border-color, #313244);
		color: var(--accent, #89b4fa);
		padding: 4px 10px;
		border-radius: 4px;
		font-family: monospace;
		font-size: 12px;
		cursor: pointer;
	}

	.key-box.editing {
		background-color: var(--accent, #89b4fa);
		color: #11111b;
		border-color: var(--accent, #89b4fa);
	}

	/* Footer Bar */
	.dialog-footer {
		display: flex;
		justify-content: flex-end;
		padding-top: 16px;
		border-top: 1px solid rgba(255, 255, 255, 0.05);
	}

	.save-button {
		display: flex;
		align-items: center;
		gap: 6px;
		background-color: var(--accent, #89b4fa);
		color: #11111b;
		border: none;
		padding: 8px 20px;
		border-radius: 6px;
		font-size: 13px;
		font-weight: 600;
		cursor: pointer;
		transition: filter 0.2s;
	}

	.save-button:hover {
		filter: brightness(1.1);
	}
</style>
