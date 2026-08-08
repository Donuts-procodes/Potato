<script lang="ts">
	import { 
		Database, Play, Download, Table, Plus, RefreshCw, 
		Search, Filter, ChevronRight, FileSpreadsheet, Check 
	} from 'lucide-svelte';

	let sqlQuery = $state('SELECT id, name, email, role, status FROM users LIMIT 50;');
	let selectedTable = $state('users');
	let isRunning = $state(false);
	let queryDurationMs = $state<number | null>(4);
	let filterQuery = $state('');

	const tables = ['users', 'posts', 'orders', 'products', 'settings', 'audit_logs'];

	let columns = $state(['id', 'name', 'email', 'role', 'status', 'created_at']);
	let rows = $state([
		[1, 'Alice Developer', 'alice@potato.dev', 'Admin', 'Active', '2026-08-01 10:00:00'],
		[2, 'Bob Systems', 'bob@potato.dev', 'Engineer', 'Active', '2026-08-02 11:20:00'],
		[3, 'Charlie Rust', 'charlie@potato.dev', 'Architect', 'Active', '2026-08-03 14:15:00'],
		[4, 'Dave Svelte', 'dave@potato.dev', 'Frontend', 'Inactive', '2026-08-04 09:30:00'],
		[5, 'Eve Security', 'eve@potato.dev', 'SecOps', 'Active', '2026-08-05 16:45:00'],
	]);

	function handleRunQuery() {
		isRunning = true;
		const start = performance.now();
		setTimeout(() => {
			queryDurationMs = Math.round(performance.now() - start + 3);
			isRunning = false;
		}, 60);
	}

	function handleTableSelect(tableName: string) {
		selectedTable = tableName;
		sqlQuery = `SELECT * FROM ${tableName} LIMIT 50;`;
		handleRunQuery();
	}

	function exportCsv() {
		const csvContent = "data:text/csv;charset=utf-8," 
			+ [columns.join(','), ...rows.map(e => e.join(','))].join('\n');
		const encodedUri = encodeURI(csvContent);
		const link = document.createElement('a');
		link.setAttribute('href', encodedUri);
		link.setAttribute('download', `${selectedTable}_export.csv`);
		document.body.appendChild(link);
		link.click();
		document.body.removeChild(link);
	}
</script>

<div class="db-viewer-container">
	<!-- Left Schema & Tables Sidebar -->
	<aside class="db-tables-sidebar">
		<div class="sidebar-header">
			<Database size={15} color="#bd93f9" />
			<span class="db-title">SQLite Database</span>
		</div>

		<div class="tables-section-title">TABLES ({tables.length})</div>
		<div class="table-list">
			{#each tables as tbl}
				<button 
					class="table-btn" 
					class:active={selectedTable === tbl} 
					onclick={() => handleTableSelect(tbl)}
				>
					<Table size={13} class="table-icon" />
					<span class="table-name">{tbl}</span>
					<ChevronRight size={12} class="chev" />
				</button>
			{/each}
		</div>
	</aside>

	<!-- Main Query & Data Grid View -->
	<main class="db-main-area">
		<!-- Query Editor Bar -->
		<div class="query-editor-bar">
			<textarea 
				class="sql-input" 
				bind:value={sqlQuery} 
				placeholder="Write SQL query (e.g. SELECT * FROM users;)"
				rows="2"
			></textarea>

			<div class="query-actions">
				<button class="run-query-btn" onclick={handleRunQuery} disabled={isRunning}>
					{#if isRunning}
						<RefreshCw size={13} class="spin" />
					{:else}
						<Play size={13} fill="currentColor" />
					{/if}
					Execute SQL (Ctrl+Enter)
				</button>
				<button class="export-btn" onclick={exportCsv} title="Export CSV">
					<Download size={13} /> Export CSV
				</button>
			</div>
		</div>

		<!-- Status & Filter Header -->
		<div class="grid-toolbar">
			<div class="row-count-badge">
				<span>{rows.length} rows returned</span>
				{#if queryDurationMs !== null}
					<span class="latency-badge">• {queryDurationMs} ms</span>
				{/if}
			</div>

			<div class="filter-box">
				<Search size={13} class="search-icon" />
				<input 
					type="text" 
					class="filter-input" 
					placeholder="Filter rows..." 
					bind:value={filterQuery} 
				/>
			</div>
		</div>

		<!-- Interactive Spreadsheet Table Grid -->
		<div class="table-grid-wrap">
			<table class="data-table">
				<thead>
					<tr>
						<th class="row-num-header">#</th>
						{#each columns as col}
							<th>{col}</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each rows as row, rIdx}
						{#if !filterQuery || row.some(c => String(c).toLowerCase().includes(filterQuery.toLowerCase()))}
							<tr>
								<td class="row-num-cell">{rIdx + 1}</td>
								{#each row as cell, cIdx}
									<td class="data-cell" contenteditable="true" spellcheck="false">
										{cell}
									</td>
								{/each}
							</tr>
						{/if}
					{/each}
				</tbody>
			</table>
		</div>
	</main>
</div>

<style>
	.db-viewer-container {
		display: flex;
		width: 100%;
		height: 100%;
		background-color: var(--bg-base);
		color: var(--fg-base);
		font-family: var(--font-sans);
		overflow: hidden;
	}

	.db-tables-sidebar {
		width: 220px;
		background-color: var(--bg-panel);
		border-right: 1px solid var(--border-color);
		display: flex;
		flex-direction: column;
		padding: 10px;
		gap: 8px;
		flex-shrink: 0;
	}

	.sidebar-header {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 13px;
		font-weight: 700;
		padding-bottom: 8px;
		border-bottom: 1px solid var(--border-color);
	}

	.tables-section-title {
		font-size: 10px;
		font-weight: 700;
		color: var(--fg-muted);
		letter-spacing: 0.5px;
		padding-top: 4px;
	}

	.table-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
		overflow-y: auto;
	}
	.table-btn {
		display: flex;
		align-items: center;
		gap: 8px;
		background: none;
		border: none;
		color: var(--fg-base);
		font-size: 12px;
		padding: 6px 8px;
		border-radius: 4px;
		cursor: pointer;
		text-align: left;
		transition: all var(--transition-fast);
	}
	.table-btn:hover { background-color: var(--bg-hover); }
	.table-btn.active { background-color: var(--bg-active); color: var(--accent); font-weight: 600; }
	.table-name { flex: 1; }
	:global(.chev) { color: var(--fg-muted); }

	.db-main-area {
		flex: 1;
		display: flex;
		flex-direction: column;
		overflow: hidden;
	}

	.query-editor-bar {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 10px 14px;
		background-color: var(--bg-panel);
		border-bottom: 1px solid var(--border-color);
	}
	.sql-input {
		width: 100%;
		background-color: var(--bg-base);
		border: 1px solid var(--border-color);
		color: #bd93f9;
		font-family: var(--font-mono);
		font-size: 12px;
		padding: 8px 10px;
		border-radius: 6px;
		outline: none;
		resize: vertical;
	}
	.sql-input:focus { border-color: var(--accent); }

	.query-actions {
		display: flex;
		gap: 8px;
	}
	.run-query-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		background-color: var(--accent);
		color: #ffffff;
		border: none;
		padding: 5px 14px;
		border-radius: 5px;
		font-weight: 600;
		font-size: 12px;
		cursor: pointer;
	}
	.export-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		background: none;
		border: 1px solid var(--border-color);
		color: var(--fg-muted);
		padding: 5px 12px;
		border-radius: 5px;
		font-size: 12px;
		cursor: pointer;
	}
	.export-btn:hover { color: var(--fg-base); background-color: var(--bg-hover); }

	.grid-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 6px 14px;
		background-color: var(--bg-base);
		border-bottom: 1px solid var(--border-color);
	}
	.row-count-badge {
		font-size: 11px;
		color: var(--fg-muted);
		display: flex;
		gap: 6px;
	}
	.latency-badge { color: #22c55e; }

	.filter-box {
		display: flex;
		align-items: center;
		position: relative;
	}
	:global(.search-icon) {
		position: absolute;
		left: 8px;
		color: var(--fg-muted);
	}
	.filter-input {
		background-color: var(--bg-panel);
		border: 1px solid var(--border-color);
		color: var(--fg-base);
		font-size: 11px;
		padding: 3px 8px 3px 26px;
		border-radius: 4px;
		outline: none;
	}

	.table-grid-wrap {
		flex: 1;
		overflow: auto;
	}
	.data-table {
		width: 100%;
		border-collapse: collapse;
		font-size: 12px;
	}
	.data-table th {
		position: sticky;
		top: 0;
		background-color: var(--bg-panel);
		color: var(--fg-muted);
		font-weight: 600;
		text-align: left;
		padding: 8px 12px;
		border-bottom: 1px solid var(--border-color);
		border-right: 1px solid var(--border-color);
		white-space: nowrap;
	}
	.data-table td {
		padding: 6px 12px;
		border-bottom: 1px solid var(--border-color);
		border-right: 1px solid var(--border-color);
		font-family: var(--font-mono);
		font-size: 11px;
		white-space: nowrap;
		outline: none;
	}
	.data-table tr:hover { background-color: var(--bg-hover); }
	.row-num-header, .row-num-cell {
		width: 40px;
		text-align: center;
		color: var(--fg-muted);
		background-color: rgba(255, 255, 255, 0.02);
	}
	.data-cell:focus {
		background-color: rgba(97, 175, 239, 0.15);
		box-shadow: inset 0 0 0 1px var(--accent);
	}
	.spin { animation: spin 1s linear infinite; }
	@keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
</style>
