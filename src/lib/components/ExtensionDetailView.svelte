<script lang="ts">
	import { 
		type Extension, 
		installExtension, 
		uninstallExtension, 
		toggleExtension, 
		applyTheme 
	} from '$lib/store';
	import { 
		Blocks, Download, Trash2, CheckCircle2, ShieldAlert, ExternalLink, 
		Star, BookOpen, Layers, History, Sparkles, RefreshCw 
	} from 'lucide-svelte';
	import { onMount } from 'svelte';

	let { extension } = $props<{ extension: Extension }>();

	let activeTab = $state<'details' | 'contributions' | 'changelog'>('details');
	let readmeContent = $state<string>('');
	let loadingReadme = $state<boolean>(false);

	async function fetchMarketplaceReadme() {
		loadingReadme = true;
		try {
			// Query Open VSX / Marketplace API for live README markdown
			const [pub, name] = extension.id.split('.');
			if (pub && name) {
				const res = await fetch(`https://open-vsx.org/api/${pub}/${name}`);
				if (res.ok) {
					const data = await res.json();
					if (data.readme) {
						readmeContent = data.readme;
						loadingReadme = false;
						return;
					}
				}
			}
		} catch (e) {
			console.log('Marketplace live README fallback:', e);
		}
		
		// Rich fallback description if offline or custom VSIX
		readmeContent = `# ${extension.name}\n\n**Publisher:** @${extension.publisher}  \n**Version:** v${extension.version}  \n**Category:** ${extension.category}\n\n---\n\n### Description\n${extension.description}\n\n### Overview & Features\n- Fully compatible with Potato IDE & VS Code Extension API\n- Real-time syntax coloring, theme palette, and language grammar support\n- Custom keybindings & command contributions\n\n### Extension ID\n\`${extension.id}\`\n`;
		loadingReadme = false;
	}

	onMount(() => {
		fetchMarketplaceReadme();
	});
</script>

<div class="ext-detail-container">
	<!-- Top Extension Header Banner -->
	<header class="ext-header">
		<div class="ext-icon-box">
			{#if extension.icon && extension.icon.startsWith('http')}
				<img src={extension.icon} alt={extension.name} class="ext-icon-img" />
			{:else}
				<div class="ext-icon-placeholder">
					<Blocks size={36} color="var(--fg-accent)" />
				</div>
			{/if}
		</div>

		<div class="ext-header-info">
			<div class="ext-title-row">
				<h1 class="ext-name">{extension.name}</h1>
				<span class="version-badge">v{extension.version}</span>
			</div>
			<div class="ext-meta-row">
				<span class="publisher">@{extension.publisher}</span>
				<span class="dot">•</span>
				<span class="category">{extension.category}</span>
				<span class="dot">•</span>
				<a 
					href="https://marketplace.visualstudio.com/items?itemName={extension.id}" 
					target="_blank" 
					rel="noreferrer" 
					class="marketplace-link"
				>
					<ExternalLink size={12} /> VS Code Marketplace
				</a>
			</div>
			<p class="ext-short-desc">{extension.description}</p>

			<!-- Action Buttons -->
			<div class="ext-action-bar">
				{#if extension.is_installed}
					<button 
						class="btn-status installed" 
						onclick={() => toggleExtension(extension.id, !extension.is_enabled)}
					>
						{#if extension.is_enabled}
							<CheckCircle2 size={15} /> Enabled
						{:else}
							<ShieldAlert size={15} /> Disabled
						{/if}
					</button>

					<button 
						class="btn-danger" 
						onclick={() => uninstallExtension(extension.id)}
					>
						<Trash2 size={14} /> Uninstall
					</button>

					{#if extension.category === 'Themes' || extension.theme_colors}
						<button 
							class="btn-accent" 
							onclick={() => applyTheme(extension.name)}
						>
							<Sparkles size={14} /> Apply Theme
						</button>
					{/if}
				{:else}
					<button 
						class="btn-primary" 
						onclick={() => installExtension(extension.id)}
					>
						<Download size={15} /> Install Extension
					</button>
				{/if}
			</div>
		</div>
	</header>

	<!-- Tab Navigation Header -->
	<nav class="ext-tab-nav">
		<button 
			class="tab-btn" 
			class:active={activeTab === 'details'} 
			onclick={() => activeTab = 'details'}
		>
			<BookOpen size={14} /> Details
		</button>
		<button 
			class="tab-btn" 
			class:active={activeTab === 'contributions'} 
			onclick={() => activeTab = 'contributions'}
		>
			<Layers size={14} /> Feature Contributions
		</button>
		<button 
			class="tab-btn" 
			class:active={activeTab === 'changelog'} 
			onclick={() => activeTab = 'changelog'}
		>
			<History size={14} /> Changelog
		</button>
	</nav>

	<!-- Extension Tab Body -->
	<main class="ext-tab-body">
		{#if activeTab === 'details'}
			{#if loadingReadme}
				<div class="loading-state">
					<RefreshCw size={18} class="spin" /> Fetching VS Code Marketplace details...
				</div>
			{:else}
				<article class="markdown-preview">
					<pre class="readme-text">{readmeContent}</pre>
				</article>
			{/if}
		{:else if activeTab === 'contributions'}
			<div class="contributions-panel">
				<h3>Contributed Features & Capabilities</h3>
				<ul class="contrib-list">
					<li><strong>Color Themes:</strong> Custom editor syntax palettes & workbench themes</li>
					<li><strong>File Icons:</strong> Dynamic file & directory tree icon associations</li>
					<li><strong>Language Server Protocol (LSP):</strong> Code completion, diagnostics, and hover documentation</li>
					<li><strong>Commands:</strong> Custom Command Palette action triggers</li>
				</ul>
			</div>
		{:else}
			<div class="changelog-panel">
				<h3>Version History & Changelog</h3>
				<div class="changelog-entry">
					<div class="ver">v{extension.version}</div>
					<div class="notes">Production release imported for Potato IDE & VS Code Marketplace.</div>
				</div>
			</div>
		{/if}
	</main>
</div>

<style>
	.ext-detail-container {
		display: flex;
		flex-direction: column;
		height: 100%;
		width: 100%;
		background-color: var(--bg-panel, #181825);
		color: var(--fg-base, #cdd6f4);
		font-family: var(--font-sans);
		overflow: hidden;
	}

	.ext-header {
		display: flex;
		gap: 20px;
		padding: 24px;
		background-color: var(--bg-base, #1e1e2e);
		border-bottom: 1px solid var(--border-color, #313244);
	}

	.ext-icon-box {
		width: 96px;
		height: 96px;
		flex-shrink: 0;
	}
	.ext-icon-img {
		width: 96px;
		height: 96px;
		border-radius: 12px;
		object-fit: cover;
		border: 1px solid var(--border-color);
	}
	.ext-icon-placeholder {
		width: 96px;
		height: 96px;
		border-radius: 12px;
		background-color: var(--bg-active);
		display: flex;
		align-items: center;
		justify-content: center;
		border: 1px solid var(--border-color);
	}

	.ext-header-info {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.ext-title-row {
		display: flex;
		align-items: center;
		gap: 12px;
	}
	.ext-name {
		margin: 0;
		font-size: 22px;
		font-weight: 700;
		color: var(--fg-base);
	}
	.version-badge {
		background-color: var(--bg-hover);
		color: var(--fg-muted);
		padding: 2px 8px;
		border-radius: 12px;
		font-size: 11px;
		font-family: var(--font-mono);
	}

	.ext-meta-row {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 12px;
		color: var(--fg-muted);
	}
	.publisher { color: var(--fg-accent); font-weight: 600; }
	.dot { opacity: 0.5; }
	.marketplace-link {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		color: var(--fg-accent);
		text-decoration: none;
	}
	.marketplace-link:hover { text-decoration: underline; }

	.ext-short-desc {
		margin: 4px 0 12px 0;
		font-size: 13px;
		color: var(--fg-base);
		opacity: 0.9;
		line-height: 1.4;
	}

	.ext-action-bar {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.btn-primary {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		background-color: #3b82f6;
		color: #ffffff;
		border: none;
		padding: 8px 16px;
		border-radius: 6px;
		font-weight: 600;
		font-size: 12px;
		cursor: pointer;
	}
	.btn-primary:hover { background-color: #2563eb; }

	.btn-status.installed {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		background-color: rgba(74, 222, 128, 0.15);
		color: #4ade80;
		border: 1px solid rgba(74, 222, 128, 0.3);
		padding: 8px 14px;
		border-radius: 6px;
		font-weight: 600;
		font-size: 12px;
		cursor: pointer;
	}

	.btn-danger {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		background-color: rgba(248, 113, 113, 0.15);
		color: #f87171;
		border: 1px solid rgba(248, 113, 113, 0.3);
		padding: 8px 14px;
		border-radius: 6px;
		font-weight: 600;
		font-size: 12px;
		cursor: pointer;
	}
	.btn-danger:hover { background-color: rgba(248, 113, 113, 0.25); }

	.btn-accent {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		background-color: var(--bg-hover);
		color: var(--fg-accent);
		border: 1px solid var(--border-color);
		padding: 8px 14px;
		border-radius: 6px;
		font-weight: 600;
		font-size: 12px;
		cursor: pointer;
	}
	.btn-accent:hover { background-color: var(--bg-active); }

	.ext-tab-nav {
		display: flex;
		gap: 16px;
		padding: 0 24px;
		background-color: var(--bg-base);
		border-bottom: 1px solid var(--border-color);
	}
	.tab-btn {
		background: none;
		border: none;
		color: var(--fg-muted);
		padding: 12px 0;
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
		display: flex;
		align-items: center;
		gap: 6px;
		border-bottom: 2px solid transparent;
	}
	.tab-btn:hover { color: var(--fg-base); }
	.tab-btn.active {
		color: var(--fg-base);
		border-bottom-color: var(--fg-accent);
	}

	.ext-tab-body {
		flex: 1;
		padding: 24px;
		overflow-y: auto;
	}

	.loading-state {
		display: flex;
		align-items: center;
		gap: 10px;
		color: var(--fg-muted);
		font-size: 13px;
	}
	.spin { animation: spin 1s linear infinite; }
	@keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }

	.readme-text {
		font-family: var(--font-sans);
		white-space: pre-wrap;
		line-height: 1.6;
		color: var(--fg-base);
		font-size: 13px;
	}

	.contributions-panel, .changelog-panel {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	.contrib-list {
		padding-left: 20px;
		line-height: 1.8;
		font-size: 13px;
	}
</style>
