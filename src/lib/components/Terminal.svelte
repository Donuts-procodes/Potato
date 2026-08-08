<script lang="ts">
	import { onMount } from 'svelte';
	import { 
		Plus, ChevronDown, Trash2, X, MoreHorizontal, Maximize2, SplitSquareHorizontal, 
		AlertCircle, AlertTriangle, Info, Sparkles, RefreshCw, Play, ExternalLink, 
		GitCommit, GitBranch, Search, Copy, Check, Terminal as TerminalIcon, Folder 
	} from 'lucide-svelte';
	import XTermInstance from './XTermInstance.svelte';
	import { 
		diagnosticsStore, jumpToProblem, askAiToFixProblem, checkProjectWorkspace,
		outputLogsStore, clearOutput, debugLogsStore, evalDebugCommand, clearDebugConsole,
		portsStore, loadActivePorts, killPortProcess, gitCommitsStore, gitStashesStore,
		loadGitHistory, loadGitStashes, gitStatus, openFile, type DiagnosticError 
	} from '$lib/store';

	let { onClose, onMaximize } = $props<{ onClose?: () => void, onMaximize?: () => void }>();
	
	let activePanelTab = $state('Terminal');
	const panelTabs = ['Problems', 'Output', 'Debug Console', 'Terminal', 'Ports', 'GitLens'];

	// Output Tab state
	let selectedOutputChannel = $state('LSP Server');
	const outputChannels = ['LSP Server', 'Tasks', 'Git', 'AI Agent', 'System'];

	// Debug Console state
	let debugInput = $state('');

	// Problems Filter state
	let problemFilter = $state('');

	// Auto-refresh when tabs become active
	$effect(() => {
		if (activePanelTab === 'Ports') {
			loadActivePorts();
		} else if (activePanelTab === 'GitLens') {
			loadGitHistory();
			loadGitStashes();
		}
	});

	function handleDebugKeyDown(e: KeyboardEvent) {
		if (e.key === 'Enter' && debugInput.trim()) {
			evalDebugCommand(debugInput);
			debugInput = '';
		}
	}

	let copiedOutput = $state(false);
	function copyOutputLogs() {
		const text = $outputLogsStore
			.filter(l => l.channel === selectedOutputChannel)
			.map(l => `[${l.timestamp}] ${l.text}`)
			.join('\n');
		navigator.clipboard.writeText(text);
		copiedOutput = true;
		setTimeout(() => copiedOutput = false, 2000);
	}

	// Terminal Multiplexing State
	let terminalIdCounter = 1;
	type TerminalGroup = { id: number; instances: { id: number, shell: string, ref?: any }[] };
	
	let terminalGroups = $state<TerminalGroup[]>([
		{ id: terminalIdCounter++, instances: [{ id: terminalIdCounter++, shell: 'powershell' }] }
	]);
	
	let activeGroupId = $state(terminalGroups[0].id);
	let activeInstanceId = $state(terminalGroups[0].instances[0].id);

	let selectedShellForNew = $state('powershell');

	function addTerminalGroup() {
		const newGroupId = terminalIdCounter++;
		const newInstId = terminalIdCounter++;
		terminalGroups.push({
			id: newGroupId,
			instances: [{ id: newInstId, shell: selectedShellForNew }]
		});
		activeGroupId = newGroupId;
		activeInstanceId = newInstId;
	}

	function splitActiveTerminal() {
		const group = terminalGroups.find(g => g.id === activeGroupId);
		if (group) {
			const newInstId = terminalIdCounter++;
			group.instances.push({ id: newInstId, shell: selectedShellForNew });
			activeInstanceId = newInstId;
		}
	}

	function closeTerminalGroup(groupId: number) {
		const idx = terminalGroups.findIndex(g => g.id === groupId);
		if (idx > -1) {
			terminalGroups.splice(idx, 1);
			if (terminalGroups.length > 0) {
				const nextIdx = Math.max(0, idx - 1);
				activeGroupId = terminalGroups[nextIdx].id;
				activeInstanceId = terminalGroups[nextIdx].instances[0].id;
			} else {
				addTerminalGroup(); // Always keep at least one
			}
		}
	}

	function clearActiveTerminal() {
		const group = terminalGroups.find(g => g.id === activeGroupId);
		if (group) {
			group.instances.forEach(inst => {
				if (inst.ref) inst.ref.clearTerminal();
			});
		}
	}
	
	function switchActiveShell() {
		const group = terminalGroups.find(g => g.id === activeGroupId);
		if (group) {
			const activeInst = group.instances.find(i => i.id === activeInstanceId);
			if (activeInst) {
				activeInst.shell = selectedShellForNew;
				if (activeInst.ref) activeInst.ref.switchShell(selectedShellForNew);
			} else {
				group.instances[0].shell = selectedShellForNew;
				if (group.instances[0].ref) group.instances[0].ref.switchShell(selectedShellForNew);
			}
		}
	}

	let showMoreMenu = $state(false);

	function toggleMoreMenu(e: Event) {
		e.stopPropagation();
		showMoreMenu = !showMoreMenu;
	}

	function handleOutsideClick() {
		if (showMoreMenu) {
			showMoreMenu = false;
		}
	}
	
	onMount(() => {
		document.addEventListener('click', handleOutsideClick);
		return () => {
			document.removeEventListener('click', handleOutsideClick);
		};
	});

	// Update the dropdown value when the user clicks/focuses on a different split
	$effect(() => {
		const group = terminalGroups.find(g => g.id === activeGroupId);
		if (group) {
			const activeInst = group.instances.find(i => i.id === activeInstanceId);
			if (activeInst) {
				selectedShellForNew = activeInst.shell;
			}
		}
	});
</script>

<div class="terminal-container">
	<div class="terminal-header">
		<div class="terminal-tabs">
			{#each panelTabs as tab}
				<button class="tab {activePanelTab === tab ? 'active' : ''}" onclick={() => activePanelTab = tab}>
					{tab}
				</button>
			{/each}
		</div>
		<div class="terminal-actions">
			{#if activePanelTab === 'Output'}
				<select bind:value={selectedOutputChannel} class="shell-select" title="Output Channel">
					{#each outputChannels as ch}
						<option value={ch}>{ch}</option>
					{/each}
				</select>
				<button class="action-btn" title="Copy Log Output" onclick={copyOutputLogs}>
					{#if copiedOutput}
						<Check size={14} color="#4ade80" />
					{:else}
						<Copy size={14} />
					{/if}
				</button>
				<button class="action-btn" title="Clear Output" onclick={() => clearOutput(selectedOutputChannel)}><Trash2 size={14} /></button>
			{:else if activePanelTab === 'Debug Console'}
				<button class="action-btn" title="Clear Console" onclick={clearDebugConsole}><Trash2 size={14} /></button>
			{:else if activePanelTab === 'Ports'}
				<button class="action-btn" title="Refresh Active Ports" onclick={loadActivePorts}><RefreshCw size={14} /></button>
			{:else if activePanelTab === 'GitLens'}
				<button class="action-btn" title="Refresh Git History" onclick={() => { loadGitHistory(); loadGitStashes(); }}><RefreshCw size={14} /></button>
			{:else if activePanelTab === 'Problems'}
				<button class="action-btn" title="Run Workspace Compiler Check" onclick={checkProjectWorkspace}><RefreshCw size={14} /></button>
			{:else}
				<div class="action-group">
					<button class="action-btn" title="New Terminal" onclick={addTerminalGroup}><Plus size={14} /></button>
					<button class="action-btn chevron"><ChevronDown size={14} /></button>
				</div>
				<select bind:value={selectedShellForNew} class="shell-select" title="Select Default Profile" onchange={switchActiveShell}>
					<option value="powershell">pwsh</option>
					<option value="cmd">cmd</option>
					<option value="bash">bash</option>
				</select>
				
				<button class="action-btn" title="Split Terminal" onclick={splitActiveTerminal}><SplitSquareHorizontal size={14} /></button>
				<button class="action-btn" title="Clear Terminal" onclick={clearActiveTerminal}><Trash2 size={14} /></button>
			{/if}
			
			<div class="more-actions-container">
				<button class="action-btn" title="More Actions..." onclick={toggleMoreMenu}>
					<MoreHorizontal size={14} />
				</button>
				{#if showMoreMenu}
					<div class="more-actions-menu" role="menu" tabindex="-1" onclick={(e) => e.stopPropagation()}>
						<button class="menu-item" onclick={() => { checkProjectWorkspace(); showMoreMenu = false; }}>
							<span>Check Workspace Compiler Problems</span>
						</button>
						<button class="menu-item" onclick={() => { loadActivePorts(); showMoreMenu = false; }}>
							<span>Refresh Active Network Ports</span>
						</button>
						<button class="menu-item" onclick={() => { loadGitHistory(); showMoreMenu = false; }}>
							<span>Refresh Git Timeline</span>
						</button>
					</div>
				{/if}
			</div>

			<button class="action-btn" title="Maximize Panel Size" onclick={() => onMaximize && onMaximize()}><Maximize2 size={14} /></button>
			<button class="action-btn" title="Close Panel" onclick={() => onClose && onClose()}><X size={14} /></button>
		</div>
	</div>
	
	<div class="terminal-body">
		{#if activePanelTab === 'Terminal'}
			<!-- The main split flex view -->
			<div class="terminal-flex-area">
				{#each terminalGroups as group (group.id)}
					<div class="terminal-group-view" style="display: {activeGroupId === group.id ? 'flex' : 'none'}">
						{#each group.instances as inst (inst.id)}
							<XTermInstance id={inst.id} selectedShell={inst.shell} isActive={activeInstanceId === inst.id} bind:this={inst.ref} onFocus={() => activeInstanceId = inst.id} />
						{/each}
					</div>
				{/each}
			</div>

			<div class="terminal-sidebar">
				{#each terminalGroups as group, i (group.id)}
					<div class="sidebar-item {activeGroupId === group.id ? 'active' : ''}">
						<button class="sidebar-item-btn" onclick={() => activeGroupId = group.id}>
							<span class="icon">>_</span> {group.instances[0].shell === 'powershell' ? 'pwsh' : group.instances[0].shell}
						</button>
						<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
						<div class="sidebar-close" title="Close Terminal" onclick={() => closeTerminalGroup(group.id)} role="button" tabindex="0">
							<Trash2 size={12} />
						</div>
					</div>
				{/each}
			</div>
		{:else if activePanelTab === 'Problems'}
			<div class="problems-view">
				<div class="problems-toolbar">
					<div class="search-box">
						<Search size={14} color="var(--fg-muted)" />
						<input type="text" placeholder="Filter problems by message or file..." bind:value={problemFilter} />
					</div>
					<div class="summary-badge">
						<span class="error-badge"><AlertCircle size={13} /> {$diagnosticsStore.filter(d => d.severity === 'error').length} Errors</span>
						<span class="warning-badge"><AlertTriangle size={13} /> {$diagnosticsStore.filter(d => d.severity === 'warning').length} Warnings</span>
					</div>
				</div>

				{#if $diagnosticsStore.length === 0}
					<div class="placeholder-message">
						No problems have been detected in the workspace.
					</div>
				{:else}
					<div class="problems-list">
						{#each $diagnosticsStore.filter(p => p.message.toLowerCase().includes(problemFilter.toLowerCase()) || p.path.toLowerCase().includes(problemFilter.toLowerCase())) as problem}
							<div class="problem-item" role="button" tabindex="0" onclick={() => jumpToProblem(problem.path, problem.startLine)}>
								<div class="problem-icon">
									{#if problem.severity === 'error'}
										<AlertCircle size={14} color="#f87171" />
									{:else if problem.severity === 'warning'}
										<AlertTriangle size={14} color="#fbbf24" />
									{:else}
										<Info size={14} color="#60a5fa" />
									{/if}
								</div>
								<div class="problem-details">
									<div class="problem-message">{problem.message}</div>
									<div class="problem-location">{problem.path} [{problem.startLine}:{problem.endLine}] • {problem.source || 'LSP'}</div>
								</div>
								<button class="ai-fix-btn" title="Ask Agent to Fix" onclick={(e) => { e.stopPropagation(); askAiToFixProblem(problem); }}>
									<Sparkles size={13} /> Ask AI
								</button>
							</div>
						{/each}
					</div>
				{/if}
			</div>
		{:else if activePanelTab === 'Output'}
			<div class="output-view">
				<div class="output-log-area">
					{#each $outputLogsStore.filter(l => l.channel === selectedOutputChannel) as log}
						<div class="log-line">
							<span class="log-time">[{log.timestamp}]</span>
							<span class="log-text">{log.text}</span>
						</div>
					{/each}
					{#if $outputLogsStore.filter(l => l.channel === selectedOutputChannel).length === 0}
						<div class="placeholder-message">No output logs recorded for channel '{selectedOutputChannel}'.</div>
					{/if}
				</div>
			</div>
		{:else if activePanelTab === 'Debug Console'}
			<div class="debug-console-view">
				<div class="debug-log-list">
					{#each $debugLogsStore as entry}
						<div class="debug-item {entry.type}">
							<span class="debug-time">[{entry.timestamp}]</span>
							<span class="debug-content">{entry.text}</span>
						</div>
					{/each}
				</div>
				<div class="debug-input-bar">
					<span class="debug-prompt">></span>
					<input type="text" placeholder="Type JS/Python command or expression..." bind:value={debugInput} onkeydown={handleDebugKeyDown} />
				</div>
			</div>
		{:else if activePanelTab === 'Ports'}
			<div class="ports-view">
				<div class="ports-header-row">
					<span class="col-port">PORT</span>
					<span class="col-proc">PROCESS NAME</span>
					<span class="col-pid">PID</span>
					<span class="col-addr">ADDRESS</span>
					<span class="col-act">ACTIONS</span>
				</div>
				<div class="ports-list">
					{#each $portsStore as portItem}
						<div class="port-row">
							<span class="col-port port-num">:{portItem.port}</span>
							<span class="col-proc">{portItem.process_name}</span>
							<span class="col-pid">{portItem.pid}</span>
							<span class="col-addr">{portItem.address}</span>
							<span class="col-act flex-actions">
								<a class="port-action-btn" href="http://localhost:{portItem.port}" target="_blank" title="Open in Browser">
									<ExternalLink size={12} /> Open
								</a>
								<button class="port-action-btn danger" title="Kill Process" onclick={() => killPortProcess(portItem.pid)}>
									<Trash2 size={12} /> Kill
								</button>
							</span>
						</div>
					{/each}
					{#if $portsStore.length === 0}
						<div class="placeholder-message">No active listening ports detected. Click refresh icon to scan.</div>
					{/if}
				</div>
			</div>
		{:else if activePanelTab === 'GitLens'}
			<div class="gitlens-view">
				<div class="gitlens-header">
					<span class="git-branch-badge"><GitBranch size={13} /> {$gitStatus.branch || 'main'}</span>
					<span class="git-stash-badge">Stashes: {$gitStashesStore.length}</span>
				</div>
				<div class="git-commits-timeline">
					{#each $gitCommitsStore as commit}
						<div class="commit-item">
							<div class="commit-icon"><GitCommit size={14} color="var(--accent)" /></div>
							<div class="commit-body">
								<div class="commit-msg">{commit.message}</div>
								<div class="commit-meta">{commit.author} • {commit.date} • <span class="commit-hash">{commit.hash}</span></div>
							</div>
						</div>
					{/each}
					{#if $gitCommitsStore.length === 0}
						<div class="placeholder-message">No commit history found or not a git repository.</div>
					{/if}
				</div>
			</div>
		{:else}
			<div class="placeholder-view">
				<div class="placeholder-message">
					No information available for {activePanelTab}.
				</div>
			</div>
		{/if}
	</div>
</div>

<style>
	.terminal-container {
		display: flex;
		flex-direction: column;
		height: 100%;
		width: 100%;
		background-color: var(--bg-panel);
	}
	.terminal-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0 12px;
		background-color: var(--bg-panel);
		/* Match VS code exact styling */
	}
	.terminal-tabs {
		display: flex;
		gap: 16px;
	}
	.tab {
		background: none;
		border: none;
		color: var(--fg-muted);
		padding: 8px 12px;
		font-size: 11px;
		cursor: pointer;
		position: relative;
		text-transform: uppercase;
		letter-spacing: 0.5px;
		transition: color var(--transition-fast);
	}
	.tab:hover {
		color: var(--fg-base);
	}
	.tab.active {
		color: var(--fg-base);
	}
	.tab.active::after {
		content: '';
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 1px;
		background-color: var(--accent);
	}
	.terminal-actions {
		display: flex;
		align-items: center;
		gap: 4px;
	}
	.action-group {
		display: flex;
		align-items: center;
	}
	.action-btn {
		background: none;
		border: none;
		color: var(--fg-muted);
		padding: 6px;
		border-radius: 6px;
		cursor: pointer;
		display: flex;
		align-items: center;
		justify-content: center;
		transition: all var(--transition-fast);
	}
	.action-btn:hover {
		background-color: var(--bg-hover);
		color: var(--fg-base);
		transform: translateY(-1px);
	}
	.action-btn.chevron {
		padding: 4px 0;
	}
	.shell-select {
		background: transparent;
		color: var(--fg-muted);
		border: 1px solid transparent;
		border-radius: 4px;
		padding: 2px 4px;
		font-size: 12px;
		outline: none;
		cursor: pointer;
		margin-right: 8px;
		transition: all var(--transition-fast);
	}
	.shell-select:hover {
		color: var(--fg-base);
		background-color: var(--bg-hover);
	}
	.shell-select option {
		background-color: var(--bg-panel);
		color: var(--fg-base);
	}
	
	.terminal-body {
		display: flex;
		flex: 1;
		overflow: hidden;
	}
	.terminal-flex-area {
		flex: 1;
		display: flex;
		overflow: hidden;
	}
	.terminal-group-view {
		flex: 1;
		/* display toggled inline */
		overflow: hidden;
	}
	
	.terminal-sidebar {
		width: 160px;
		border-left: 1px solid var(--border-color);
		padding: 8px 0;
		background-color: var(--bg-panel);
		overflow-y: auto;
	}
	.sidebar-item {
		width: 100%;
		border: none;
		background: none;
		display: flex;
		align-items: center;
		justify-content: space-between;
		color: var(--fg-muted);
	}
	.sidebar-item.active {
		background-color: var(--bg-hover);
		color: var(--fg-base);
		border-left: 2px solid var(--accent);
	}
	.sidebar-item-btn {
		background: none;
		border: none;
		color: inherit;
		flex: 1;
		text-align: left;
		padding: 4px 8px 4px 22px; /* adjust for border */
		font-size: 12px;
		cursor: pointer;
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.sidebar-close {
		padding: 4px;
		margin-right: 8px;
		border-radius: 4px;
		cursor: pointer;
		color: var(--fg-muted);
		display: flex;
		align-items: center;
		justify-content: center;
		opacity: 0;
		transition: opacity var(--transition-fast), background-color var(--transition-fast);
	}
	.sidebar-item:hover .sidebar-close {
		opacity: 1;
	}
	.sidebar-close:hover {
		background-color: rgba(255, 255, 255, 0.1);
		color: var(--fg-base);
	}
	.sidebar-item:hover:not(.active) {
		background-color: var(--bg-hover);
	}
	
	.placeholder-view {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 100%;
		color: var(--fg-muted);
		font-size: 13px;
	}
	
	/* Problems Tab Styles */
	.problems-view {
		flex: 1;
		overflow-y: auto;
		background: var(--bg-primary);
	}
	
	.problems-list {
		display: flex;
		flex-direction: column;
	}
	
	.problem-item {
		display: flex;
		align-items: flex-start;
		padding: 6px 12px;
		cursor: pointer;
		border-bottom: 1px solid var(--border-color);
	}
	
	.problem-item:hover {
		background: var(--bg-hover);
	}
	
	.problem-icon {
		margin-right: 8px;
		margin-top: 2px;
	}
	
	.problem-details {
		display: flex;
		flex-direction: column;
	}
	
	.problem-message {
		font-size: 13px;
		color: var(--fg-primary);
		line-height: 1.4;
	}
	
	.problem-location {
		font-size: 11px;
		color: var(--fg-muted);
		margin-top: 2px;
		font-family: monospace;
	}

	.more-actions-container {
		position: relative;
		display: flex;
		align-items: center;
	}
	
	.more-actions-menu {
		position: absolute;
		top: 100%;
		right: 0;
		background-color: var(--bg-panel, #252526);
		border: 1px solid var(--border-color, #454545);
		border-radius: 4px;
		padding: 4px 0;
		min-width: 260px;
		z-index: 1000;
		box-shadow: 0 4px 6px rgba(0, 0, 0, 0.3);
		display: flex;
		flex-direction: column;
	}
	
	.menu-item {
		background: none;
		border: none;
		color: var(--fg-base, #cccccc);
		padding: 6px 24px 6px 12px;
		font-size: 12px;
		text-align: left;
		cursor: pointer;
		display: flex;
		justify-content: space-between;
		align-items: center;
		width: 100%;
		transition: background-color var(--transition-fast), color var(--transition-fast);
	}
	
	.menu-item:hover {
		background-color: var(--bg-hover, #04395e);
		color: var(--fg-base, #ffffff);
	}
	
	.menu-divider {
		height: 1px;
		background-color: var(--border-color, #454545);
		margin: 4px 0;
	}
	
	.shortcut {
		color: var(--fg-muted, #888888);
		font-size: 11px;
	}

	/* Problems View Styling */
	.problems-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 6px 12px;
		background-color: var(--bg-panel);
		border-bottom: 1px solid var(--border-color);
	}
	.search-box {
		display: flex;
		align-items: center;
		gap: 6px;
		background: var(--bg-hover);
		padding: 4px 8px;
		border-radius: 4px;
		width: 280px;
	}
	.search-box input {
		background: transparent;
		border: none;
		outline: none;
		color: var(--fg-base);
		font-size: 12px;
		width: 100%;
	}
	.summary-badge {
		display: flex;
		gap: 12px;
		font-size: 12px;
		font-weight: 500;
	}
	.error-badge { color: #f87171; display: flex; align-items: center; gap: 4px; }
	.warning-badge { color: #fbbf24; display: flex; align-items: center; gap: 4px; }
	.ai-fix-btn {
		display: flex;
		align-items: center;
		gap: 4px;
		background: rgba(99, 102, 241, 0.15);
		color: #818cf8;
		border: 1px solid rgba(99, 102, 241, 0.3);
		padding: 3px 8px;
		border-radius: 4px;
		font-size: 11px;
		cursor: pointer;
		margin-left: auto;
		transition: all var(--transition-fast);
	}
	.ai-fix-btn:hover {
		background: rgba(99, 102, 241, 0.3);
		color: #ffffff;
	}

	/* Output View Styling */
	.output-view {
		flex: 1;
		display: flex;
		flex-direction: column;
		background-color: var(--bg-primary, #1e1e1e);
		padding: 8px 12px;
		overflow-y: auto;
		font-family: 'JetBrains Mono', monospace;
		font-size: 12px;
	}
	.output-log-area {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}
	.log-line {
		display: flex;
		gap: 8px;
		line-height: 1.5;
	}
	.log-time { color: var(--fg-muted); }
	.log-text { color: var(--fg-base); white-space: pre-wrap; word-break: break-word; }

	/* Debug Console Styling */
	.debug-console-view {
		flex: 1;
		display: flex;
		flex-direction: column;
		background-color: var(--bg-primary, #1e1e1e);
	}
	.debug-log-list {
		flex: 1;
		overflow-y: auto;
		padding: 8px 12px;
		display: flex;
		flex-direction: column;
		gap: 4px;
		font-family: 'JetBrains Mono', monospace;
		font-size: 12px;
	}
	.debug-item { display: flex; gap: 8px; line-height: 1.4; }
	.debug-item.input { color: #818cf8; font-weight: bold; }
	.debug-item.error { color: #f87171; }
	.debug-item.info { color: #60a5fa; }
	.debug-time { color: var(--fg-muted); font-size: 11px; }
	.debug-input-bar {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 6px 12px;
		background-color: var(--bg-panel);
		border-top: 1px solid var(--border-color);
	}
	.debug-prompt { color: var(--accent); font-family: monospace; font-weight: bold; }
	.debug-input-bar input {
		flex: 1;
		background: transparent;
		border: none;
		outline: none;
		color: var(--fg-base);
		font-family: 'JetBrains Mono', monospace;
		font-size: 12px;
	}

	/* Ports View Styling */
	.ports-view {
		flex: 1;
		display: flex;
		flex-direction: column;
		background-color: var(--bg-primary);
		overflow-y: auto;
	}
	.ports-header-row {
		display: grid;
		grid-template-columns: 100px 180px 80px 160px 1fr;
		padding: 8px 16px;
		background-color: var(--bg-panel);
		border-bottom: 1px solid var(--border-color);
		font-size: 11px;
		font-weight: bold;
		color: var(--fg-muted);
	}
	.port-row {
		display: grid;
		grid-template-columns: 100px 180px 80px 160px 1fr;
		align-items: center;
		padding: 8px 16px;
		border-bottom: 1px solid var(--border-color);
		font-size: 12px;
		color: var(--fg-base);
	}
	.port-row:hover { background-color: var(--bg-hover); }
	.port-num { color: #4ade80; font-family: monospace; font-weight: bold; }
	.flex-actions { display: flex; gap: 8px; }
	.port-action-btn {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		background: var(--bg-hover);
		color: var(--fg-base);
		padding: 4px 8px;
		border-radius: 4px;
		text-decoration: none;
		font-size: 11px;
		border: none;
		cursor: pointer;
	}
	.port-action-btn:hover { background: var(--accent); color: #fff; }
	.port-action-btn.danger:hover { background: #ef4444; color: #fff; }

	/* GitLens View Styling */
	.gitlens-view {
		flex: 1;
		display: flex;
		flex-direction: column;
		background-color: var(--bg-primary);
		overflow-y: auto;
	}
	.gitlens-header {
		display: flex;
		gap: 16px;
		padding: 8px 16px;
		background-color: var(--bg-panel);
		border-bottom: 1px solid var(--border-color);
		font-size: 12px;
	}
	.git-branch-badge { display: flex; align-items: center; gap: 6px; color: var(--accent); font-weight: bold; }
	.git-stash-badge { color: var(--fg-muted); }
	.git-commits-timeline {
		display: flex;
		flex-direction: column;
		padding: 8px 0;
	}
	.commit-item {
		display: flex;
		align-items: flex-start;
		gap: 12px;
		padding: 8px 16px;
		border-bottom: 1px solid var(--border-color);
	}
	.commit-item:hover { background-color: var(--bg-hover); }
	.commit-msg { font-size: 13px; color: var(--fg-base); font-weight: 500; }
	.commit-meta { font-size: 11px; color: var(--fg-muted); margin-top: 2px; }
	.commit-hash { font-family: monospace; color: var(--accent); }
	.placeholder-message {
		padding: 24px;
		text-align: center;
		color: var(--fg-muted);
		font-size: 13px;
	}
</style>
