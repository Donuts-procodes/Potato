<script lang="ts">
	import { 
		ArrowLeft, ArrowRight, RotateCw, Globe, Smartphone, 
		Tablet, Monitor, ExternalLink, ShieldCheck, Terminal 
	} from 'lucide-svelte';

	let { url = 'http://localhost:5173' } = $props<{ url?: string }>();

	let currentUrl = $state('http://localhost:5173');
	let inputUrl = $state('http://localhost:5173');
	let viewMode = $state<'desktop' | 'tablet' | 'mobile'>('desktop');
	let iframeKey = $state(0);
	let showConsole = $state(false);
	let consoleLogs = $state<string[]>([
		'[DevServer] Connected to live web preview',
		'[HMR] Hot module replacement enabled.'
	]);

	$effect(() => {
		if (url) {
			currentUrl = url;
			inputUrl = url;
		}
	});

	function handleNavigate() {
		let target = inputUrl.trim();
		if (!target.startsWith('http://') && !target.startsWith('https://')) {
			target = 'http://' + target;
		}
		currentUrl = target;
		iframeKey++;
		consoleLogs = [...consoleLogs, `[Browser] Navigated to ${target}`];
	}

	function handleRefresh() {
		iframeKey++;
		consoleLogs = [...consoleLogs, `[Browser] Reloaded ${currentUrl}`];
	}
</script>

<div class="browser-preview-container">
	<!-- Top Browser Navigation Bar -->
	<header class="browser-nav-bar">
		<div class="nav-controls">
			<button class="nav-btn" title="Back" onclick={() => handleRefresh()}>
				<ArrowLeft size={14} />
			</button>
			<button class="nav-btn" title="Forward" onclick={() => handleRefresh()}>
				<ArrowRight size={14} />
			</button>
			<button class="nav-btn" title="Reload (Ctrl+R)" onclick={handleRefresh}>
				<RotateCw size={14} />
			</button>
		</div>

		<!-- Address Bar Input -->
		<div class="address-bar-box">
			<Globe size={14} class="globe-icon" />
			<input 
				type="text" 
				class="address-input" 
				bind:value={inputUrl} 
				onkeydown={(e) => e.key === 'Enter' && handleNavigate()} 
			/>
			<span class="secure-badge"><ShieldCheck size={13} color="#22c55e" /> Local</span>
		</div>

		<!-- Viewport & External Controls -->
		<div class="viewport-controls">
			<button class="view-btn" class:active={viewMode === 'desktop'} onclick={() => viewMode = 'desktop'} title="Desktop (100%)">
				<Monitor size={14} />
			</button>
			<button class="view-btn" class:active={viewMode === 'tablet'} onclick={() => viewMode = 'tablet'} title="Tablet (768px)">
				<Tablet size={14} />
			</button>
			<button class="view-btn" class:active={viewMode === 'mobile'} onclick={() => viewMode = 'mobile'} title="Mobile (375px)">
				<Smartphone size={14} />
			</button>

			<div class="nav-divider"></div>

			<button class="view-btn" class:active={showConsole} onclick={() => showConsole = !showConsole} title="Toggle Browser Console">
				<Terminal size={14} />
			</button>

			<a href={currentUrl} target="_blank" rel="noreferrer" class="view-btn" title="Open in External Browser">
				<ExternalLink size={14} />
			</a>
		</div>
	</header>

	<!-- Main Browser Viewport Area -->
	<main class="browser-viewport-area">
		<div class="viewport-frame" class:tablet={viewMode === 'tablet'} class:mobile={viewMode === 'mobile'}>
			{#key iframeKey}
				<iframe 
					src={currentUrl} 
					title="Live Web Preview" 
					class="preview-iframe"
					sandbox="allow-scripts allow-same-origin allow-forms allow-popups allow-modals"
				></iframe>
			{/key}
		</div>

		<!-- Collapsible DevTools Console Drawer -->
		{#if showConsole}
			<div class="console-drawer">
				<div class="console-header">
					<span>Live DevTools Console</span>
					<button class="clear-btn" onclick={() => consoleLogs = []}>Clear</button>
				</div>
				<div class="console-body">
					{#each consoleLogs as log}
						<div class="log-entry">{log}</div>
					{/each}
				</div>
			</div>
		{/if}
	</main>
</div>

<style>
	.browser-preview-container {
		display: flex;
		flex-direction: column;
		width: 100%;
		height: 100%;
		background-color: var(--bg-panel);
		color: var(--fg-base);
		font-family: var(--font-sans);
		overflow: hidden;
	}

	.browser-nav-bar {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 6px 12px;
		background-color: var(--bg-base);
		border-bottom: 1px solid var(--border-color);
	}

	.nav-controls, .viewport-controls {
		display: flex;
		align-items: center;
		gap: 4px;
	}

	.nav-btn, .view-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		background: none;
		border: none;
		color: var(--fg-muted);
		padding: 5px 6px;
		border-radius: 4px;
		cursor: pointer;
		text-decoration: none;
		transition: all var(--transition-fast);
	}
	.nav-btn:hover, .view-btn:hover { background-color: var(--bg-hover); color: var(--fg-base); }
	.view-btn.active { background-color: var(--bg-active); color: var(--accent); }

	.nav-divider {
		width: 1px;
		height: 14px;
		background-color: var(--border-color);
		margin: 0 4px;
	}

	.address-bar-box {
		flex: 1;
		display: flex;
		align-items: center;
		position: relative;
	}
	:global(.globe-icon) {
		position: absolute;
		left: 10px;
		color: var(--fg-muted);
	}
	.address-input {
		width: 100%;
		background-color: var(--bg-panel);
		border: 1px solid var(--border-color);
		color: var(--fg-base);
		padding: 5px 65px 5px 30px;
		border-radius: 6px;
		font-size: 12px;
		font-family: var(--font-mono);
		outline: none;
	}
	.address-input:focus { border-color: var(--accent); }

	.secure-badge {
		position: absolute;
		right: 8px;
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-size: 10px;
		color: var(--fg-muted);
		background-color: var(--bg-base);
		padding: 1px 6px;
		border-radius: 4px;
	}

	.browser-viewport-area {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		background-color: #0f0f17;
		overflow: hidden;
		position: relative;
	}

	.viewport-frame {
		width: 100%;
		height: 100%;
		transition: width 0.25s cubic-bezier(0.4, 0, 0.2, 1);
		display: flex;
	}
	.viewport-frame.tablet {
		width: 768px;
		border-left: 1px solid var(--border-color);
		border-right: 1px solid var(--border-color);
		box-shadow: 0 0 30px rgba(0, 0, 0, 0.5);
	}
	.viewport-frame.mobile {
		width: 375px;
		border-left: 1px solid var(--border-color);
		border-right: 1px solid var(--border-color);
		box-shadow: 0 0 30px rgba(0, 0, 0, 0.5);
	}

	.preview-iframe {
		width: 100%;
		height: 100%;
		border: none;
		background-color: #ffffff;
	}

	.console-drawer {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 160px;
		background-color: var(--bg-base);
		border-top: 1px solid var(--border-color);
		display: flex;
		flex-direction: column;
		z-index: 100;
	}
	.console-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 6px 12px;
		background-color: var(--bg-panel);
		font-size: 11px;
		font-weight: 600;
		border-bottom: 1px solid var(--border-color);
	}
	.clear-btn {
		background: none;
		border: none;
		color: var(--fg-muted);
		font-size: 11px;
		cursor: pointer;
	}
	.clear-btn:hover { color: var(--fg-base); }
	.console-body {
		flex: 1;
		overflow-y: auto;
		padding: 8px 12px;
		font-family: var(--font-mono);
		font-size: 11px;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}
	.log-entry { color: #4ade80; }
</style>
