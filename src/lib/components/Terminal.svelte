<script lang="ts">
	import { onMount } from 'svelte';
	import { Plus, ChevronDown, Trash2, X, MoreHorizontal, Maximize2, SplitSquareHorizontal } from 'lucide-svelte';
	import XTermInstance from './XTermInstance.svelte';

	let { onClose, onMaximize } = $props<{ onClose?: () => void, onMaximize?: () => void }>();
	
	let activePanelTab = $state('Terminal');
	const tabs = ['Problems', 'Output', 'Debug Console', 'Terminal', 'Ports', 'GitLens'];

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
			{#each tabs as tab}
				<button class="tab {activePanelTab === tab ? 'active' : ''}" onclick={() => activePanelTab = tab}>
					{tab}
				</button>
			{/each}
		</div>
		<div class="terminal-actions">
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
			<button class="action-btn" title="More Actions..."><MoreHorizontal size={14} /></button>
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
							<XTermInstance selectedShell={inst.shell} isActive={activeInstanceId === inst.id} bind:this={inst.ref} onFocus={() => activeInstanceId = inst.id} />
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
		flex: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		background-color: var(--bg-editor);
	}
	.placeholder-message {
		color: var(--fg-muted);
		font-size: 14px;
	}
</style>
