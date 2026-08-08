<script lang="ts">
	import { activeTab, workspace, jumpToProblem, activeCursorPosition } from '$lib/store';
	import { ChevronRight, Code, Box, Layers, ListFilter } from 'lucide-svelte';
	import FileIcon from './FileIcon.svelte';

	function getFileIcon(filename: string): string {
		const ext = filename.split('.').pop()?.toLowerCase() || '';
		switch (ext) {
			case 'rs': return '🦀';
			case 'ts': case 'tsx': return '🔷';
			case 'js': case 'jsx': return '🟨';
			case 'svelte': return '🟧';
			case 'py': return '🐍';
			case 'json': return '📋';
			case 'toml': return '⚙️';
			case 'html': return '🌐';
			case 'css': case 'scss': return '🎨';
			case 'md': return '📝';
			default: return '📄';
		}
	}

	let relativePath = $derived(() => {
		if (!$activeTab || !$workspace) return '';
		let p = $activeTab.path;
		if (p.startsWith($workspace)) {
			p = p.slice($workspace.length);
		}
		return p.replace(/^[\\/]/, '');
	});

	let pathSegments = $derived(() => {
		const rel = relativePath();
		if (!rel) return [];
		return rel.split(/[\\/]/);
	});

	// Extract top-level symbols (structs, functions, classes, interfaces)
	interface ExtractedSymbol {
		name: string;
		line: number;
		kind: 'struct' | 'class' | 'fn' | 'interface' | 'type' | 'enum';
	}

	let symbols = $derived(() => {
		if (!$activeTab?.content) return [];
		const lines = $activeTab.content.split('\n');
		const result: ExtractedSymbol[] = [];

		lines.forEach((lineText, idx) => {
			const trim = lineText.trim();
			// Rust symbols
			const structMatch = trim.match(/^(?:pub\s+)?struct\s+([A-Za-z0-9_]+)/);
			const enumMatch = trim.match(/^(?:pub\s+)?enum\s+([A-Za-z0-9_]+)/);
			const fnMatch = trim.match(/^(?:pub\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)/);
			
			// JS/TS symbols
			const classMatch = trim.match(/^(?:export\s+)?class\s+([A-Za-z0-9_]+)/);
			const interfaceMatch = trim.match(/^(?:export\s+)?interface\s+([A-Za-z0-9_]+)/);
			const tsFnMatch = trim.match(/^(?:export\s+)?(?:async\s+)?function\s+([A-Za-z0-9_]+)/);
			const typeMatch = trim.match(/^(?:export\s+)?type\s+([A-Za-z0-9_]+)/);

			if (structMatch) result.push({ name: structMatch[1], line: idx + 1, kind: 'struct' });
			else if (enumMatch) result.push({ name: enumMatch[1], line: idx + 1, kind: 'enum' });
			else if (fnMatch) result.push({ name: fnMatch[1], line: idx + 1, kind: 'fn' });
			else if (classMatch) result.push({ name: classMatch[1], line: idx + 1, kind: 'class' });
			else if (interfaceMatch) result.push({ name: interfaceMatch[1], line: idx + 1, kind: 'interface' });
			else if (tsFnMatch) result.push({ name: tsFnMatch[1], line: idx + 1, kind: 'fn' });
			else if (typeMatch) result.push({ name: typeMatch[1], line: idx + 1, kind: 'type' });
		});

		return result;
	});

	// Dynamically compute active symbol based on current cursor line
	let activeSymbol = $derived(() => {
		const allSyms = symbols();
		if (allSyms.length === 0) return null;

		const cursorLine = ($activeCursorPosition.path === $activeTab?.path) ? $activeCursorPosition.line : 1;
		let match = allSyms[0];

		for (const sym of allSyms) {
			if (sym.line <= cursorLine) {
				match = sym;
			} else {
				break;
			}
		}
		return match;
	});

	let showSymbolDropdown = $state(false);

	function jumpToSymbol(line: number) {
		if ($activeTab) {
			jumpToProblem($activeTab.path, line);
			showSymbolDropdown = false;
		}
	}
</script>

{#if $activeTab && pathSegments().length > 0}
	<div class="breadcrumbs-container">
		{#each pathSegments() as seg, idx}
			{@const isLast = idx === pathSegments().length - 1}
			<div class="breadcrumb-item" class:is-file={isLast}>
				<FileIcon filename={seg} isDir={!isLast} expanded={true} size={13} />
				<span class="segment-name" class:file-title={isLast}>{seg}</span>
			</div>

			<ChevronRight size={13} class="separator" />
		{/each}

		<!-- Dynamic Symbol Breadcrumb tracking cursor position -->
		{#if activeSymbol()}
			<div class="symbol-breadcrumb-container">
				<button class="symbol-btn" onclick={() => showSymbolDropdown = !showSymbolDropdown}>
					<Box size={13} class="symbol-icon" />
					<span class="symbol-name">{activeSymbol()?.name}</span>
					<ListFilter size={11} class="dropdown-arrow" />
				</button>

				{#if showSymbolDropdown}
					<div class="symbol-dropdown-menu" role="menu" tabindex="-1">
						{#each symbols() as sym}
							<button class="symbol-option" class:active-sym={sym.name === activeSymbol()?.name} onclick={() => jumpToSymbol(sym.line)}>
								<span class="sym-kind">{sym.kind}</span>
								<span class="sym-title">{sym.name}</span>
								<span class="sym-line">L{sym.line}</span>
							</button>
						{/each}
					</div>
				{/if}
			</div>
		{/if}
	</div>
{/if}

<style>
	.breadcrumbs-container {
		display: flex;
		align-items: center;
		padding: 4px 16px;
		background-color: var(--bg-panel, #181825);
		border-bottom: 1px solid var(--border-color, #313244);
		font-size: 12px;
		font-family: 'JetBrains Mono', monospace, var(--font-sans);
		color: var(--fg-muted, #9399b2);
		overflow-x: auto;
		white-space: nowrap;
		height: 28px;
	}

	.breadcrumb-item {
		display: flex;
		align-items: center;
		gap: 6px;
		cursor: pointer;
		padding: 2px 4px;
		border-radius: 4px;
		transition: background-color 0.15s, color 0.15s;
	}

	.breadcrumb-item:hover {
		background-color: var(--bg-hover, rgba(255, 255, 255, 0.08));
		color: var(--fg-base, #cdd6f4);
	}

	.file-icon {
		font-size: 12px;
	}

	.file-title {
		color: var(--fg-base, #cdd6f4);
		font-weight: 500;
	}

	.separator {
		color: var(--fg-muted, #6c7086);
		margin: 0 2px;
		opacity: 0.7;
	}

	.symbol-breadcrumb-container {
		position: relative;
		display: flex;
		align-items: center;
	}

	.symbol-btn {
		display: flex;
		align-items: center;
		gap: 6px;
		background: none;
		border: none;
		color: var(--accent, #89b4fa);
		font-family: inherit;
		font-size: 12px;
		padding: 2px 6px;
		border-radius: 4px;
		cursor: pointer;
		transition: background-color 0.15s;
	}

	.symbol-btn:hover {
		background-color: var(--bg-hover, rgba(137, 180, 250, 0.15));
	}

	.symbol-dropdown-menu {
		position: absolute;
		top: 100%;
		left: 0;
		background-color: var(--bg-panel, #1e1e2e);
		border: 1px solid var(--border-color, #313244);
		border-radius: 6px;
		box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);
		padding: 4px 0;
		min-width: 220px;
		z-index: 1000;
		display: flex;
		flex-direction: column;
		max-height: 240px;
		overflow-y: auto;
	}

	.symbol-option {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 6px 12px;
		background: none;
		border: none;
		color: var(--fg-base, #cdd6f4);
		font-size: 12px;
		cursor: pointer;
		font-family: inherit;
		text-align: left;
		width: 100%;
	}

	.symbol-option:hover {
		background-color: var(--bg-hover, #313244);
		color: #ffffff;
	}

	.sym-kind {
		font-size: 10px;
		text-transform: uppercase;
		color: var(--accent, #89b4fa);
		background: rgba(137, 180, 250, 0.1);
		padding: 1px 4px;
		border-radius: 3px;
		margin-right: 6px;
	}

	.sym-title {
		flex: 1;
	}

	.sym-line {
		color: var(--fg-muted, #6c7086);
		font-size: 10px;
	}
</style>
