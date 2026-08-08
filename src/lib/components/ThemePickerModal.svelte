<script lang="ts">
	import { onMount } from 'svelte';
	import { settings, saveSettings, applyTheme, themePickerState } from '$lib/store';
	import { Search, Settings as SettingsIcon, Moon, Folder, Package } from 'lucide-svelte';

	const COLOR_THEMES = [
		'Mayukai Mirage',
		'Mayukai Mirage Gruvbox Darktooth',
		'Mayukai Mono',
		'Mayukai Reversal',
		'Mayukai Semantic Mirage',
		'Mayukai Sunset',
		'Midnight Dracula',
		'Dracula',
		'Monokai',
		'Monokai Dimmed',
		'One Dark Pro',
		'Plum',
		'Tokyo Night',
		'GitHub Dark',
		'Nord',
		'Catppuccin Mocha',
		"SynthWave '84",
		'Cyberpunk 2077',
		'Gruvbox Dark',
		'Solarized Light'
	];

	const FILE_ICON_THEMES = [
		'Material Icon Theme',
		'VS Code (Minimal)',
		'Seti (Monokai)',
		'Fluent Icons'
	];

	const PRODUCT_ICON_THEMES = [
		'Default (Codicon)',
		'Minimalist',
		'Fluent UI'
	];

	let mode = $derived($themePickerState.mode || 'color');

	let themesList = $derived(() => {
		if (mode === 'file-icon') return FILE_ICON_THEMES;
		if (mode === 'product-icon') return PRODUCT_ICON_THEMES;
		return COLOR_THEMES;
	});

	let titleText = $derived(() => {
		if (mode === 'file-icon') return 'Select File Icon Theme';
		if (mode === 'product-icon') return 'Select Product Icon Theme';
		return 'Select Color Theme (detect system color mode disabled)';
	});

	let searchQuery = $state('');
	let selectedIndex = $state(0);
	let initialTheme = $state($settings.theme || 'One Dark Pro');

	let filteredThemes = $derived(() => {
		const list = themesList();
		if (!searchQuery.trim()) return list;
		return list.filter(t => t.toLowerCase().includes(searchQuery.toLowerCase()));
	});

	function close() {
		if (mode === 'color') {
			applyTheme(initialTheme);
		}
		themePickerState.set({ isOpen: false, mode: 'color' });
	}

	async function selectTheme(themeName: string) {
		let updated = { ...$settings };
		if (mode === 'color') {
			applyTheme(themeName);
			updated.theme = themeName;
		} else if (mode === 'file-icon') {
			updated.file_icon_theme = themeName;
		} else if (mode === 'product-icon') {
			updated.product_icon_theme = themeName;
		}
		await saveSettings(updated);
		themePickerState.set({ isOpen: false, mode: 'color' });
	}

	function handlePreview(themeName: string) {
		if (mode === 'color') {
			applyTheme(themeName);
		}
	}

	function handleKeyDown(e: KeyboardEvent) {
		const list = filteredThemes();
		if (list.length === 0) return;

		if (e.key === 'ArrowDown') {
			e.preventDefault();
			selectedIndex = (selectedIndex + 1) % list.length;
			handlePreview(list[selectedIndex]);
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			selectedIndex = (selectedIndex - 1 + list.length) % list.length;
			handlePreview(list[selectedIndex]);
		} else if (e.key === 'Enter') {
			e.preventDefault();
			if (list[selectedIndex]) {
				selectTheme(list[selectedIndex]);
			}
		} else if (e.key === 'Escape') {
			e.preventDefault();
			close();
		}
	}

	onMount(() => {
		initialTheme = $settings.theme || 'One Dark Pro';
		const current = mode === 'file-icon' ? $settings.file_icon_theme : (mode === 'product-icon' ? $settings.product_icon_theme : initialTheme);
		const idx = themesList().findIndex(t => t.toLowerCase() === (current || '').toLowerCase());
		if (idx >= 0) selectedIndex = idx;
	});
</script>

<svelte:window onkeydown={handleKeyDown} />

<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<div class="picker-backdrop" onclick={close}>
	<div class="picker-modal" onclick={(e) => e.stopPropagation()}>
		<!-- Quick Input Header -->
		<div class="picker-header">
			<div class="picker-title-row">
				<span class="picker-title">{titleText()}</span>
				{#if mode === 'file-icon'}
					<Folder size={15} class="header-icon" />
				{:else if mode === 'product-icon'}
					<Package size={15} class="header-icon" />
				{:else}
					<Moon size={15} class="header-icon" />
				{/if}
			</div>
			<div class="picker-input-container">
				<Search size={14} class="search-icon" />
				<!-- svelte-ignore a11y_autofocus -->
				<input 
					type="text" 
					class="picker-input" 
					placeholder="Type theme name to filter..." 
					bind:value={searchQuery}
					autofocus
				/>
			</div>
		</div>

		<!-- Theme List Options -->
		<div class="picker-list">
			{#each filteredThemes() as themeName, idx}
				{@const isSelected = idx === selectedIndex}
				<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
				<div 
					class="picker-item" 
					class:selected={isSelected} 
					onmouseenter={() => { selectedIndex = idx; handlePreview(themeName); }}
					onclick={() => selectTheme(themeName)}
				>
					<span class="theme-name">{themeName}</span>
					{#if isSelected}
						<SettingsIcon size={14} class="settings-gear" />
					{/if}
				</div>
			{/each}
			{#if filteredThemes().length === 0}
				<div class="picker-empty">No matching themes found</div>
			{/if}
		</div>
	</div>
</div>

<style>
	.picker-backdrop {
		position: fixed;
		top: 0;
		left: 0;
		right: 0;
		bottom: 0;
		background-color: rgba(0, 0, 0, 0.4);
		z-index: 10000;
		display: flex;
		justify-content: center;
		padding-top: 48px;
	}

	.picker-modal {
		width: 600px;
		max-width: 90vw;
		background-color: var(--bg-panel, #1e1e2e);
		border: 1px solid var(--border-color, #313244);
		border-radius: 8px;
		box-shadow: 0 12px 32px rgba(0, 0, 0, 0.6);
		display: flex;
		flex-direction: column;
		overflow: hidden;
		height: fit-content;
		max-height: 480px;
	}

	.picker-header {
		display: flex;
		flex-direction: column;
		padding: 10px 14px;
		background-color: var(--bg-primary, #181825);
		border-bottom: 1px solid var(--border-color, #313244);
		gap: 8px;
	}

	.picker-title-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		color: var(--fg-muted, #9399b2);
		font-size: 12px;
	}

	.picker-input-container {
		display: flex;
		align-items: center;
		gap: 8px;
		background-color: var(--bg-base, #1e1e2e);
		border: 1px solid var(--border-color, #313244);
		border-radius: 4px;
		padding: 6px 10px;
	}

	.picker-input {
		flex: 1;
		background: transparent;
		border: none;
		outline: none;
		color: var(--fg-base, #cdd6f4);
		font-size: 13px;
		font-family: inherit;
	}

	.picker-list {
		display: flex;
		flex-direction: column;
		overflow-y: auto;
		max-height: 380px;
		padding: 4px 0;
	}

	.picker-item {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 8px 16px;
		font-size: 13px;
		color: var(--fg-base, #cdd6f4);
		cursor: pointer;
		transition: background-color 0.1s;
	}

	.picker-item.selected {
		background-color: var(--bg-active, rgba(255, 255, 255, 0.1));
		color: #ffffff;
		font-weight: 500;
	}

	.picker-item:hover {
		background-color: var(--bg-hover, rgba(255, 255, 255, 0.08));
	}

	.picker-empty {
		padding: 16px;
		text-align: center;
		color: var(--fg-muted, #9399b2);
		font-size: 12px;
	}
</style>
