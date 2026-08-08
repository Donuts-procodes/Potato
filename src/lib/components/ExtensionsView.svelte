<script lang="ts">
	import { 
		extensionsStore, loadExtensions, installExtension, 
		uninstallExtension, toggleExtension, installVsixFile, applyTheme, settings, saveSettings,
		openExtensionDetailTab
	} from '$lib/store';
	import { Search, Trash2, CheckCircle, PackagePlus, ShieldCheck, Star, Settings as SettingsIcon } from 'lucide-svelte';
	import { onMount } from 'svelte';

	let searchQuery = $state('');
	let activeTab = $state<'all' | 'installed' | 'themes' | 'languages'>('all');
	let activeGearMenuId = $state<string | null>(null);
	let onlineSearchResults = $state<any[]>([]);
	let isSearchingOnline = $state(false);
	let searchTimeout: ReturnType<typeof setTimeout> | null = null;

	onMount(() => {
		loadExtensions();
		const closeMenu = () => activeGearMenuId = null;
		window.addEventListener('click', closeMenu);
		return () => window.removeEventListener('click', closeMenu);
	});

	function handleSearchInput(query: string) {
		searchQuery = query;
		if (searchTimeout) clearTimeout(searchTimeout);
		if (!query.trim()) {
			onlineSearchResults = [];
			isSearchingOnline = false;
			return;
		}

		searchTimeout = setTimeout(async () => {
			isSearchingOnline = true;
			try {
				const res = await fetch(`https://open-vsx.org/api/-/search?q=${encodeURIComponent(query)}&size=20`);
				if (res.ok) {
					const data = await res.json();
					if (data.extensions && Array.isArray(data.extensions)) {
						onlineSearchResults = data.extensions.map((e: any) => {
							const id = `${e.namespace}.${e.name}`;
							const installedMatch = $extensionsStore.find(i => i.id === id);
							return {
								id,
								name: e.displayName || e.name,
								publisher: e.namespace,
								version: e.version,
								description: e.description || '',
								icon: e.iconUrl || '🧩',
								category: e.categories?.[0] || 'General',
								is_installed: installedMatch ? installedMatch.is_installed : false,
								is_enabled: installedMatch ? installedMatch.is_enabled : false,
							};
						});
					}
				}
			} catch (err) {
				console.log('Online marketplace query:', err);
			} finally {
				isSearchingOnline = false;
			}
		}, 350);
	}

	let filteredExtensions = $derived(() => {
		const localMatches = $extensionsStore.filter(ext => {
			const matchesSearch = ext.name.toLowerCase().includes(searchQuery.toLowerCase()) || 
				ext.publisher.toLowerCase().includes(searchQuery.toLowerCase()) ||
				ext.description.toLowerCase().includes(searchQuery.toLowerCase());
			
			if (!matchesSearch) return false;

			if (activeTab === 'installed') return ext.is_installed;
			if (activeTab === 'themes') return ext.category.includes('Theme');
			if (activeTab === 'languages') return ext.category.includes('Languages');
			return true;
		});

		if (!searchQuery.trim() || activeTab === 'installed') {
			return localMatches;
		}

		// Deduplicate local matches and online marketplace results
		const combined = [...localMatches];
		for (const online of onlineSearchResults) {
			if (!combined.some(c => c.id === online.id)) {
				combined.push(online);
			}
		}
		return combined;
	});

	async function handleThemeApply(extName: string) {
		await saveSettings({ ...$settings, theme: extName });
		applyTheme(extName);
	}

	function toggleGearMenu(id: string, e: MouseEvent) {
		e.stopPropagation();
		activeGearMenuId = activeGearMenuId === id ? null : id;
	}
</script>

<div class="extensions-panel">
	<div class="panel-header">
		<div class="header-top">
			<span class="header-title">EXTENSIONS</span>
			<button class="vsix-btn" onclick={installVsixFile} title="Install extension from VSIX package">
				<PackagePlus size={13} /> Install from VSIX...
			</button>
		</div>

		<div class="search-box">
			<Search size={14} class="search-icon" />
			<input 
				type="text" 
				placeholder="Search Extensions in Marketplace..." 
				value={searchQuery}
				oninput={(e) => handleSearchInput(e.currentTarget.value)}
				class="search-input"
			/>
		</div>

		<div class="category-tabs">
			<button class:active={activeTab === 'all'} onclick={() => activeTab = 'all'}>All</button>
			<button class:active={activeTab === 'installed'} onclick={() => activeTab = 'installed'}>Installed</button>
			<button class:active={activeTab === 'themes'} onclick={() => activeTab = 'themes'}>Themes</button>
			<button class:active={activeTab === 'languages'} onclick={() => activeTab = 'languages'}>Languages</button>
		</div>
	</div>

	<div class="extensions-list">
		{#each filteredExtensions() as ext}
			<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
			<div class="ext-card" class:installed={ext.is_installed} onclick={() => openExtensionDetailTab(ext)}>
				<div class="ext-icon">{ext.icon}</div>
				
				<div class="ext-details">
					<div class="ext-header-line">
						<span class="ext-name" title={ext.name}>{ext.name}</span>
						<span class="ext-version">v{ext.version}</span>
					</div>

					<p class="ext-desc">{ext.description}</p>

					<div class="ext-footer-line">
						<span class="ext-publisher">@{ext.publisher}</span>
						<div class="ext-actions" onclick={(e) => e.stopPropagation()}>
							{#if ext.is_installed}
								<div class="gear-menu-container">
									<button class="gear-btn" title="Manage Extension" onclick={(e) => toggleGearMenu(ext.id, e)}>
										<SettingsIcon size={14} />
									</button>
									{#if activeGearMenuId === ext.id}
										<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
										<div class="gear-dropdown" onclick={(e) => e.stopPropagation()}>
											<button class="menu-item" onclick={() => { toggleExtension(ext.id, !ext.is_enabled); activeGearMenuId = null; }}>
												{ext.is_enabled ? 'Disable' : 'Enable'}
											</button>
											{#if ext.category.includes('Theme')}
												<button class="menu-item" onclick={() => { handleThemeApply(ext.name); activeGearMenuId = null; }}>
													Set Color Theme
												</button>
											{/if}
											<button class="menu-item danger" onclick={() => { uninstallExtension(ext.id); activeGearMenuId = null; }}>
												Uninstall
											</button>
										</div>
									{/if}
								</div>
							{:else}
								<button class="action-btn primary" onclick={() => installExtension(ext.id)}>
									Install
								</button>
							{/if}
						</div>
					</div>
				</div>
			</div>
		{/each}

		{#if filteredExtensions().length === 0}
			<div class="empty-state">
				<p>No extensions found for "{searchQuery}"</p>
			</div>
		{/if}
	</div>
</div>

<style>
	.extensions-panel {
		display: flex;
		flex-direction: column;
		height: 100%;
		background-color: var(--bg-panel);
		color: var(--fg-base);
		font-family: var(--font-sans);
		overflow: hidden;
	}

	.panel-header {
		padding: 10px;
		border-bottom: 1px solid var(--border-color);
		display: flex;
		flex-direction: column;
		gap: 8px;
		background-color: var(--bg-base);
	}
	.header-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}
	.header-title {
		font-size: 11px;
		font-weight: 700;
		letter-spacing: 0.5px;
		color: var(--fg-muted);
	}
	.vsix-btn {
		background: none;
		border: none;
		color: var(--fg-accent);
		font-size: 11px;
		cursor: pointer;
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 2px 6px;
		border-radius: 4px;
	}
	.vsix-btn:hover {
		background-color: var(--bg-hover);
	}

	.search-box {
		position: relative;
		display: flex;
		align-items: center;
	}
	:global(.search-icon) {
		position: absolute;
		left: 8px;
		color: var(--fg-muted);
	}
	.search-box input {
		width: 100%;
		background-color: var(--bg-panel);
		border: 1px solid var(--border-color);
		color: var(--fg-base);
		padding: 5px 8px 5px 28px;
		border-radius: 4px;
		font-size: 12px;
		outline: none;
		box-sizing: border-box;
	}
	.search-box input:focus {
		border-color: var(--accent);
	}

	.category-tabs {
		display: flex;
		gap: 4px;
	}
	.filter-tab {
		background: none;
		border: none;
		color: var(--fg-muted);
		font-size: 11px;
		padding: 3px 8px;
		border-radius: 3px;
		cursor: pointer;
	}
	.filter-tab.active {
		background-color: var(--bg-hover);
		color: var(--fg-base);
		font-weight: 600;
	}

	.extensions-list {
		flex: 1;
		overflow-y: auto;
		padding: 6px;
		display: flex;
		flex-direction: column;
		gap: 6px;
	}
	.ext-card {
		display: flex;
		gap: 8px;
		padding: 8px;
		background-color: var(--bg-base);
		border: 1px solid var(--border-color);
		border-radius: 4px;
		cursor: pointer;
		overflow: hidden;
		min-width: 0;
		transition: border-color var(--transition-fast);
	}
	.ext-card:hover {
		border-color: var(--accent);
	}
	.ext-icon {
		font-size: 20px;
		display: flex;
		align-items: flex-start;
		justify-content: center;
		padding-top: 1px;
		flex-shrink: 0;
		width: 24px;
	}
	.ext-details {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
		overflow: hidden;
	}
	.ext-header-line {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
		min-width: 0;
	}
	.ext-name {
		font-weight: 600;
		font-size: 12px;
		color: var(--fg-base);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		flex: 1;
		min-width: 0;
	}
	.ext-version {
		font-size: 9px;
		color: var(--fg-muted);
		background-color: var(--bg-panel);
		padding: 1px 4px;
		border-radius: 3px;
		flex-shrink: 0;
	}
	.ext-publisher {
		font-size: 10px;
		color: var(--fg-muted);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.ext-desc {
		font-size: 11px;
		color: var(--fg-muted);
		margin: 2px 0 4px 0;
		line-height: 1.25;
		display: -webkit-box;
		-webkit-line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.ext-footer-line {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
		margin-top: 2px;
		min-width: 0;
	}
	.ext-category {
		font-size: 10px;
		color: var(--accent);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		flex: 1;
		min-width: 0;
	}
	.ext-actions {
		display: flex;
		align-items: center;
		gap: 4px;
		flex-shrink: 0;
	}
	.action-btn {
		display: inline-flex;
		align-items: center;
		gap: 3px;
		padding: 2px 7px;
		font-size: 10px;
		border-radius: 3px;
		border: none;
		cursor: pointer;
		font-weight: 600;
		white-space: nowrap;
		height: 20px;
	}
	.action-btn.primary {
		background-color: #2563eb;
		color: #ffffff;
	}
	.gear-menu-container {
		position: relative;
		display: inline-block;
	}
	.gear-btn {
		background: none;
		border: none;
		color: var(--fg-muted);
		padding: 3px;
		border-radius: 4px;
		cursor: pointer;
		display: flex;
		align-items: center;
		justify-content: center;
		transition: all var(--transition-fast);
	}
	.gear-btn:hover {
		background-color: var(--bg-hover);
		color: var(--fg-base);
	}

	.gear-dropdown {
		position: absolute;
		bottom: 24px;
		right: 0;
		background-color: var(--bg-panel);
		border: 1px solid var(--border-color);
		border-radius: 6px;
		box-shadow: 0 4px 16px rgba(0, 0, 0, 0.4);
		padding: 4px;
		z-index: 1000;
		display: flex;
		flex-direction: column;
		min-width: 130px;
	}
	.menu-item {
		background: none;
		border: none;
		color: var(--fg-base);
		font-size: 11px;
		padding: 6px 10px;
		text-align: left;
		cursor: pointer;
		border-radius: 4px;
		width: 100%;
	}
	.menu-item:hover {
		background-color: var(--accent);
		color: #ffffff;
	}
	.menu-item.danger:hover {
		background-color: #ef4444;
		color: #ffffff;
	}

	.empty-state {
		padding: 20px;
		text-align: center;
		color: var(--fg-muted);
		font-size: 12px;
	}
</style>
