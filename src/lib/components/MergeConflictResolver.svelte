<script lang="ts">
	import { activeTab, saveActiveTab, loadGitStatus } from '$lib/store';
	import { GitMerge, Check, Layers, Split, Sparkles } from 'lucide-svelte';

	let { content = '', onResolved } = $props<{
		content?: string;
		onResolved?: (newContent: string) => void;
	}>();

	interface ConflictBlock {
		id: number;
		current: string;
		incoming: string;
		raw: string;
	}

	let conflicts = $derived(() => {
		const regex = /<<<<<<< HEAD\r?\n([\s\S]*?)=======\r?\n([\s\S]*?)>>>>>>> [^\r\n]*/g;
		const matches: ConflictBlock[] = [];
		let match: RegExpExecArray | null;
		let id = 0;

		while ((match = regex.exec(content)) !== null) {
			matches.push({
				id: id++,
				raw: match[0],
				current: match[1],
				incoming: match[2]
			});
		}
		return matches;
	});

	function resolveConflict(block: ConflictBlock, choice: 'current' | 'incoming' | 'both') {
		let replacement = '';
		if (choice === 'current') replacement = block.current;
		else if (choice === 'incoming') replacement = block.incoming;
		else if (choice === 'both') replacement = `${block.current}${block.incoming}`;

		const resolvedDoc = content.replace(block.raw, replacement);
		if (onResolved) {
			onResolved(resolvedDoc);
		} else {
			saveActiveTab(resolvedDoc);
			loadGitStatus();
		}
	}
</script>

{#if conflicts().length > 0}
	<div class="conflict-resolver-banner">
		<div class="banner-header">
			<GitMerge size={15} color="#f59e0b" />
			<span class="banner-title">{conflicts().length} Merge Conflict(s) Detected in this file</span>
		</div>

		<div class="conflict-list">
			{#each conflicts() as conflict, idx}
				<div class="conflict-card">
					<div class="card-header">
						<span>Conflict #{idx + 1}</span>
						<div class="btn-row">
							<button class="res-btn current" onclick={() => resolveConflict(conflict, 'current')}>
								Accept Current Change
							</button>
							<button class="res-btn incoming" onclick={() => resolveConflict(conflict, 'incoming')}>
								Accept Incoming Change
							</button>
							<button class="res-btn both" onclick={() => resolveConflict(conflict, 'both')}>
								Accept Both Changes
							</button>
						</div>
					</div>

					<div class="comparison-grid">
						<div class="diff-side current-side">
							<div class="side-label">Current Change (HEAD)</div>
							<pre class="side-code">{conflict.current}</pre>
						</div>
						<div class="diff-side incoming-side">
							<div class="side-label">Incoming Change</div>
							<pre class="side-code">{conflict.incoming}</pre>
						</div>
					</div>
				</div>
			{/each}
		</div>
	</div>
{/if}

<style>
	.conflict-resolver-banner {
		background-color: rgba(245, 158, 11, 0.08);
		border-bottom: 1px solid rgba(245, 158, 11, 0.3);
		padding: 10px 16px;
		display: flex;
		flex-direction: column;
		gap: 8px;
		color: var(--fg-base);
		font-family: var(--font-sans);
	}

	.banner-header {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.banner-title {
		font-size: 12px;
		font-weight: 700;
		color: #f59e0b;
	}

	.conflict-list {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.conflict-card {
		background-color: var(--bg-panel);
		border: 1px solid var(--border-color);
		border-radius: 6px;
		padding: 8px 12px;
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.card-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		font-size: 11px;
		font-weight: 600;
		color: var(--fg-muted);
	}

	.btn-row {
		display: flex;
		gap: 6px;
	}

	.res-btn {
		background: none;
		border: 1px solid var(--border-color);
		color: var(--fg-base);
		font-size: 11px;
		padding: 3px 8px;
		border-radius: 4px;
		cursor: pointer;
		font-weight: 500;
		transition: all var(--transition-fast);
	}
	.res-btn.current {
		border-color: rgba(59, 130, 246, 0.4);
		color: #60a5fa;
	}
	.res-btn.current:hover { background-color: rgba(59, 130, 246, 0.15); }

	.res-btn.incoming {
		border-color: rgba(34, 197, 94, 0.4);
		color: #4ade80;
	}
	.res-btn.incoming:hover { background-color: rgba(34, 197, 94, 0.15); }

	.res-btn.both:hover { background-color: var(--bg-hover); }

	.comparison-grid {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 8px;
	}

	.diff-side {
		padding: 6px;
		border-radius: 4px;
		font-family: var(--font-mono);
		font-size: 11px;
	}
	.current-side {
		background-color: rgba(59, 130, 246, 0.08);
		border-left: 2px solid #3b82f6;
	}
	.incoming-side {
		background-color: rgba(34, 197, 94, 0.08);
		border-left: 2px solid #22c55e;
	}

	.side-label {
		font-size: 10px;
		font-weight: 700;
		margin-bottom: 4px;
		color: var(--fg-muted);
	}
	.side-code {
		margin: 0;
		white-space: pre-wrap;
		line-height: 1.35;
	}
</style>
