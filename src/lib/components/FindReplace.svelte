<script lang="ts">
	import { invoke } from '@tauri-apps/api/core';
	import { workspace, searchWorkspace, searchResults, openFile, replaceSingleMatch } from '$lib/store';
	import { ChevronRight, ChevronDown, Replace, ReplaceAll } from 'lucide-svelte';

	let ws = '';
	workspace.subscribe(v => ws = v);

	let query = $state('');
	let replaceText = $state('');
	let replacing = $state(false);
	let message = $state('');
	let showReplace = $state(false);

	let debounce: ReturnType<typeof setTimeout>;
	function onQueryInput() {
		clearTimeout(debounce);
		debounce = setTimeout(async () => {
			await searchWorkspace(query);
			message = '';
		}, 300);
	}

	async function doReplaceSingle(i: number, path: string, line: number, oldText: string) {
		if (replacing || !query) return;
		replacing = true;
		message = '';
		try {
			const absPath = `${ws}/${path}`.replace(/\//g, '\\');
			await replaceSingleMatch(absPath, line, query, replaceText);
			// Refresh search instantly
			await searchWorkspace(query);
		} catch (e: any) {
			message = `✗ ${e}`;
		} finally {
			replacing = false;
		}
	}

	async function doReplaceAll() {
		if (!query || $searchResults.length === 0) return;
		replacing = true;
		message = '';
		try {
			const targets = $searchResults.map(r => ({
				path: `${ws}/${r.path}`.replace(/\//g, '\\'),
				old_text: query,
				new_text: replaceText,
			}));

			const count = await invoke<number>('bulk_replace', { targets });
			message = `✓ Replaced in ${count} file(s)`;
			await searchWorkspace(query);
		} catch (e: any) {
			message = `✗ ${e}`;
		} finally {
			replacing = false;
		}
	}

	// Svelte 5 trick to bold matching words in the result text safely
	function highlight(text: string, query: string) {
		if (!query) return text;
		// primitive escape
		const safeQ = query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
		const regex = new RegExp(`(${safeQ})`, 'gi');
		return text.replace(regex, '<mark>$1</mark>');
	}
</script>

<div class="find-replace">
	<div class="sidebar-header">SEARCH & REPLACE</div>
	<div class="body">
		<div class="search-box">
			<button class="toggle-btn" onclick={() => showReplace = !showReplace}>
				{#if showReplace}<ChevronDown size={14}/>{:else}<ChevronRight size={14}/>{/if}
			</button>
			<input
				class="si"
				type="text"
				placeholder="Search"
				bind:value={query}
				oninput={onQueryInput}
			/>
		</div>
		
		{#if showReplace}
			<div class="replace-box">
				<div style="width: 14px; flex-shrink: 0;"></div>
				<input
					class="si replace-input"
					type="text"
					placeholder="Replace"
					bind:value={replaceText}
				/>
				<button class="action-icon" title="Replace All" onclick={doReplaceAll} disabled={!query || $searchResults.length === 0 || replacing}>
					<ReplaceAll size={14} />
				</button>
			</div>
		{/if}

		{#if $searchResults.length > 0}
			<div class="results-meta">
				<span>{$searchResults.length} results</span>
			</div>
			<div class="results">
				{#each $searchResults as r, i}
					<div class="result-row">
						<button class="result-info" onclick={() => openFile(`${ws}/${r.path}`)}>
							<div class="file-line">
								<span class="rf">{r.path}</span>
								<span class="rl">:{r.line}</span>
							</div>
							<div class="rt">
								{@html highlight(r.text.trim(), query)}
							</div>
						</button>
						{#if showReplace}
							<div class="row-actions">
								<button class="action-icon" title="Replace" onclick={() => doReplaceSingle(i, r.path, r.line, r.text)} disabled={replacing}>
									<Replace size={14} />
								</button>
							</div>
						{/if}
					</div>
				{/each}
			</div>
		{:else if query}
			<div class="empty">No results</div>
		{/if}

		{#if message}
			<div class="msg" class:ok={message.startsWith('✓')}>{message}</div>
		{/if}
	</div>
</div>

<style>
	.find-replace { display: flex; flex-direction: column; height: 100%; }
	.sidebar-header {
		padding: 10px 14px;
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 1px;
		color: var(--fg-muted);
	}
	.body {
		flex: 1;
		overflow-y: auto;
		padding: 0 12px;
		display: flex;
		flex-direction: column;
		gap: 6px;
	}
	.search-box, .replace-box {
		display: flex; align-items: center; gap: 4px;
		width: 100%;
	}
	.toggle-btn {
		background: none; border: none; padding: 2px;
		color: var(--fg-muted); cursor: pointer;
		display: flex; align-items: center; justify-content: center;
		border-radius: 4px;
	}
	.toggle-btn:hover { color: var(--fg-base); background: var(--bg-hover); }
	
	.si {
		flex: 1;
		padding: 4px 6px;
		background: var(--bg-input);
		border: 1px solid var(--border-color);
		color: var(--fg-base);
		border-radius: 2px;
		font-family: var(--font-sans);
		font-size: 13px;
		outline: none;
		min-width: 0;
	}
	.si:focus { border-color: var(--fg-accent); }
	
	.action-icon {
		background: none; border: none; padding: 4px;
		color: var(--fg-muted); cursor: pointer;
		border-radius: 4px; display: flex; align-items: center; justify-content: center;
	}
	.action-icon:hover:not(:disabled) { background: rgba(255, 255, 255, 0.1); color: var(--fg-base); }
	.action-icon:disabled { opacity: 0.3; cursor: not-allowed; }

	.results-meta { font-size: 11px; color: var(--fg-muted); padding: 4px 0; }
	.results { display: flex; flex-direction: column; gap: 0px; max-height: calc(100vh - 180px); overflow-y: auto; overflow-x: hidden; }
	.result-row { 
		display: flex; align-items: flex-start;
		position: relative; 
	}
	.result-info {
		flex: 1; display: flex; flex-direction: column; gap: 2px;
		background: none; border: none; cursor: pointer; text-align: left;
		padding: 4px 4px 6px 4px; border-radius: 3px; min-width: 0;
	}
	.result-info:hover { background: var(--bg-hover); }
	.file-line { display: flex; align-items: baseline; gap: 2px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
	.rf { font-size: 12px; color: var(--fg-base); font-family: var(--font-sans); font-weight: 500; }
	.rl { font-size: 11px; color: var(--fg-muted); }
	.rt { font-size: 12px; color: var(--fg-muted); font-family: var(--font-mono); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
	
	:global(.rt mark) { background: rgba(255, 215, 0, 0.3); color: var(--fg-base); border-radius: 2px; padding: 0 1px; }

	.row-actions {
		position: absolute; right: 4px; top: 12px;
		background: var(--bg-panel);
		display: none;
		border-radius: 4px;
		box-shadow: 0 2px 6px rgba(0,0,0,0.4);
		padding: 2px;
	}
	.result-row:hover .row-actions { display: flex; }

	.empty { font-size: 12px; color: var(--fg-muted); padding: 12px 0; }
	.msg { font-size: 12px; padding: 8px; border-radius: 4px; background: var(--bg-active); color: var(--fg-muted); margin-top: 8px;}
	.msg.ok { color: #98c379; }
</style>
