<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { openFile, workspace } from '$lib/store';

	let { isOpen = $bindable(false) }: { isOpen: boolean } = $props();

	let query = $state('');
	let results = $state<string[]>([]);
	let selected = $state(0);
	let inputEl = $state<HTMLInputElement>();
	let ws = '';

	workspace.subscribe(v => ws = v);

	$effect(() => {
		if (isOpen) {
			tick().then(() => inputEl?.focus());
			fetchResults('');
		} else {
			query = '';
			results = [];
			selected = 0;
		}
	});

	async function fetchResults(q: string) {
		results = await invoke<string[]>('fuzzy_files', { query: q });
		selected = 0;
	}

	let debounce: ReturnType<typeof setTimeout>;
	function onInput() {
		clearTimeout(debounce);
		debounce = setTimeout(() => fetchResults(query), 80);
	}

	function onKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') { isOpen = false; return; }
		if (e.key === 'ArrowDown') { selected = Math.min(selected + 1, results.length - 1); e.preventDefault(); }
		if (e.key === 'ArrowUp') { selected = Math.max(selected - 1, 0); e.preventDefault(); }
		if (e.key === 'Enter' && results[selected]) {
			openFile(`${ws}/${results[selected]}`);
			isOpen = false;
		}
	}

	function pick(path: string) {
		openFile(`${ws}/${path}`);
		isOpen = false;
	}
</script>

{#if isOpen}
	<!-- svelte-ignore a11y_click_events_have_key_events -->
	<div class="overlay" onclick={() => isOpen = false} role="button" tabindex="-1">
		<div class="palette" onclick={(e) => e.stopPropagation()} role="dialog" aria-label="Command palette" tabindex="-1">
			<input
				class="palette-input"
				bind:this={inputEl}
				bind:value={query}
				oninput={onInput}
				onkeydown={onKeydown}
				placeholder="Go to file..."
				aria-autocomplete="list"
				autocomplete="off"
				spellcheck="false"
			/>
			<ul class="palette-list" role="listbox">
				{#each results as r, i}
					<li
						class="palette-item"
						class:active={i === selected}
						role="option"
						aria-selected={i === selected}
						onclick={() => pick(r)}
					>
						<span class="item-dir">{r.includes('/') ? r.slice(0, r.lastIndexOf('/') + 1) : ''}</span>
						<span class="item-name">{r.split('/').pop()}</span>
					</li>
				{/each}
			</ul>
			{#if results.length === 0 && query}
				<div class="palette-empty">No files found</div>
			{/if}
		</div>
	</div>
{/if}

<style>
	.overlay {
		position: fixed;
		inset: 0;
		z-index: 1000;
		background: rgba(0, 0, 0, 0.55);
		display: flex;
		align-items: flex-start;
		justify-content: center;
		padding-top: 15vh;
	}
	.palette {
		width: 540px;
		max-width: 90vw;
		background: var(--bg-panel);
		border: 1px solid var(--border-color);
		border-radius: 6px;
		box-shadow: 0 16px 48px rgba(0,0,0,0.5);
		overflow: hidden;
	}
	.palette-input {
		width: 100%;
		padding: 12px 16px;
		background: var(--bg-base);
		border: none;
		border-bottom: 1px solid var(--border-color);
		color: var(--fg-base);
		font-size: 14px;
		font-family: var(--font-sans);
		outline: none;
	}
	.palette-list {
		list-style: none;
		max-height: 360px;
		overflow-y: auto;
		margin: 0;
		padding: 4px 0;
	}
	.palette-item {
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 7px 16px;
		font-size: 13px;
		cursor: pointer;
		border-radius: 3px;
		font-family: var(--font-mono);
	}
	.palette-item:hover, .palette-item.active {
		background: var(--bg-active);
	}
	.item-dir { color: var(--fg-muted); }
	.item-name { color: var(--fg-base); }
	.palette-empty {
		padding: 16px;
		font-size: 12px;
		color: var(--fg-muted);
		text-align: center;
	}
</style>
