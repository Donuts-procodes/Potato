<script lang="ts">
	import { 
		Play, Send, Plus, Trash2, Copy, Check, Clock, 
		FileJson, Shield, ListFilter, RotateCw, Globe 
	} from 'lucide-svelte';

	let method = $state<'GET' | 'POST' | 'PUT' | 'DELETE' | 'PATCH'>('GET');
	let url = $state('https://jsonplaceholder.typicode.com/todos/1');
	let activeTab = $state<'body' | 'headers' | 'params'>('body');
	let jsonBody = $state('{\n  "title": "Build Potato IDE Extension",\n  "completed": true\n}');
	
	let headers = $state<{ key: string; value: string; enabled: boolean }[]>([
		{ key: 'Content-Type', value: 'application/json', enabled: true },
		{ key: 'Accept', value: 'application/json', enabled: true },
	]);

	let params = $state<{ key: string; value: string; enabled: boolean }[]>([
		{ key: 'limit', value: '10', enabled: false },
	]);

	let isLoading = $state(false);
	let responseStatus = $state<number | null>(null);
	let responseStatusText = $state<string | null>(null);
	let responseTimeMs = $state<number | null>(null);
	let responseSize = $state<string | null>(null);
	let responseBody = $state<string | null>(null);
	let copied = $state(false);

	async function handleSendRequest() {
		if (!url.trim()) return;
		isLoading = true;
		responseStatus = null;
		responseBody = null;
		const startTime = performance.now();

		try {
			const reqHeaders: Record<string, string> = {};
			for (const h of headers) {
				if (h.enabled && h.key) reqHeaders[h.key] = h.value;
			}

			const options: RequestInit = {
				method,
				headers: reqHeaders,
			};

			if (method !== 'GET' && jsonBody.trim()) {
				options.body = jsonBody;
			}

			const res = await fetch(url, options);
			const duration = Math.round(performance.now() - startTime);
			responseTimeMs = duration;
			responseStatus = res.status;
			responseStatusText = res.statusText || (res.ok ? 'OK' : 'Error');

			const text = await res.text();
			responseSize = `${(text.length / 1024).toFixed(2)} KB`;

			try {
				const parsed = JSON.parse(text);
				responseBody = JSON.stringify(parsed, null, 2);
			} catch {
				responseBody = text;
			}
		} catch (err: any) {
			responseStatus = 500;
			responseStatusText = 'Network Error';
			responseBody = `Error connecting to ${url}:\n${err.message || err}`;
			responseTimeMs = Math.round(performance.now() - startTime);
			responseSize = '0 KB';
		} finally {
			isLoading = false;
		}
	}

	function copyResponse() {
		if (!responseBody) return;
		navigator.clipboard.writeText(responseBody);
		copied = true;
		setTimeout(() => copied = false, 2000);
	}
</script>

<div class="rest-client-container">
	<!-- Top Request Bar -->
	<div class="request-bar">
		<select class="method-select" bind:value={method} class:get={method==='GET'} class:post={method==='POST'} class:put={method==='PUT'} class:delete={method==='DELETE'}>
			<option value="GET">GET</option>
			<option value="POST">POST</option>
			<option value="PUT">PUT</option>
			<option value="DELETE">DELETE</option>
			<option value="PATCH">PATCH</option>
		</select>

		<div class="url-input-wrap">
			<Globe size={14} class="url-icon" />
			<input 
				type="text" 
				class="url-input" 
				placeholder="Enter request URL (e.g. https://api.github.com/users)" 
				bind:value={url} 
				onkeydown={(e) => e.key === 'Enter' && handleSendRequest()}
			/>
		</div>

		<button class="send-btn" disabled={isLoading} onclick={handleSendRequest}>
			{#if isLoading}
				<span class="spin">⟳</span> Sending...
			{:else}
				<Send size={13} /> Send
			{/if}
		</button>
	</div>

	<!-- Split Request & Response Pane -->
	<div class="client-body-split">
		<!-- Request Config Pane -->
		<div class="request-pane">
			<div class="pane-tabs">
				<button class="tab-btn" class:active={activeTab === 'body'} onclick={() => activeTab = 'body'}>
					<FileJson size={13} /> JSON Body
				</button>
				<button class="tab-btn" class:active={activeTab === 'headers'} onclick={() => activeTab = 'headers'}>
					<Shield size={13} /> Headers ({headers.filter(h => h.enabled).length})
				</button>
				<button class="tab-btn" class:active={activeTab === 'params'} onclick={() => activeTab = 'params'}>
					<ListFilter size={13} /> Query Params
				</button>
			</div>

			<div class="tab-content">
				{#if activeTab === 'body'}
					<textarea 
						class="json-editor" 
						bind:value={jsonBody} 
						placeholder="JSON payload..."
						spellcheck="false"
					></textarea>
				{:else if activeTab === 'headers'}
					<div class="kv-table">
						<div class="kv-header">
							<span>Key</span>
							<span>Value</span>
							<span></span>
						</div>
						{#each headers as h, idx}
							<div class="kv-row">
								<input type="checkbox" bind:checked={h.enabled} />
								<input type="text" class="kv-input" placeholder="Header name" bind:value={h.key} />
								<input type="text" class="kv-input" placeholder="Value" bind:value={h.value} />
								<button class="del-btn" onclick={() => headers = headers.filter((_, i) => i !== idx)}>
									<Trash2 size={13} />
								</button>
							</div>
						{/each}
						<button class="add-row-btn" onclick={() => headers = [...headers, { key: '', value: '', enabled: true }]}>
							<Plus size={13} /> Add Header
						</button>
					</div>
				{:else if activeTab === 'params'}
					<div class="kv-table">
						{#each params as p, idx}
							<div class="kv-row">
								<input type="checkbox" bind:checked={p.enabled} />
								<input type="text" class="kv-input" placeholder="Parameter" bind:value={p.key} />
								<input type="text" class="kv-input" placeholder="Value" bind:value={p.value} />
								<button class="del-btn" onclick={() => params = params.filter((_, i) => i !== idx)}>
									<Trash2 size={13} />
								</button>
							</div>
						{/each}
						<button class="add-row-btn" onclick={() => params = [...params, { key: '', value: '', enabled: true }]}>
							<Plus size={13} /> Add Query Parameter
						</button>
					</div>
				{/if}
			</div>
		</div>

		<!-- Response Pane -->
		<div class="response-pane">
			<div class="response-meta-bar">
				<div class="status-group">
					{#if responseStatus !== null}
						<span class="status-badge" class:success={responseStatus < 400} class:error={responseStatus >= 400}>
							{responseStatus} {responseStatusText}
						</span>
						<span class="meta-pill"><Clock size={12} /> {responseTimeMs} ms</span>
						<span class="meta-pill">{responseSize}</span>
					{:else}
						<span class="meta-idle">No response yet. Hit Send to test this endpoint.</span>
					{/if}
				</div>

				{#if responseBody}
					<button class="copy-resp-btn" onclick={copyResponse} title="Copy JSON">
						{#if copied}
							<Check size={13} color="#22c55e" /> Copied!
						{:else}
							<Copy size={13} /> Copy JSON
						{/if}
					</button>
				{/if}
			</div>

			<div class="response-body-wrap">
				{#if responseBody}
					<pre class="response-json">{responseBody}</pre>
				{:else if isLoading}
					<div class="response-loading">
						<span class="spin">⟳</span>
						<span>Waiting for response from server...</span>
					</div>
				{:else}
					<div class="response-empty">
						<FileJson size={32} />
						<p>Ready to execute HTTP request</p>
					</div>
				{/if}
			</div>
		</div>
	</div>
</div>

<style>
	.rest-client-container {
		display: flex;
		flex-direction: column;
		width: 100%;
		height: 100%;
		background-color: var(--bg-base);
		color: var(--fg-base);
		font-family: var(--font-sans);
		overflow: hidden;
	}

	.request-bar {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 14px;
		background-color: var(--bg-panel);
		border-bottom: 1px solid var(--border-color);
	}

	.method-select {
		background-color: var(--bg-base);
		border: 1px solid var(--border-color);
		color: #22c55e;
		font-weight: 700;
		font-size: 12px;
		padding: 6px 10px;
		border-radius: 6px;
		outline: none;
		cursor: pointer;
	}
	.method-select.post { color: #f59e0b; }
	.method-select.put { color: #3b82f6; }
	.method-select.delete { color: #ef4444; }

	.url-input-wrap {
		flex: 1;
		display: flex;
		align-items: center;
		position: relative;
	}
	:global(.url-icon) {
		position: absolute;
		left: 10px;
		color: var(--fg-muted);
	}
	.url-input {
		width: 100%;
		background-color: var(--bg-base);
		border: 1px solid var(--border-color);
		color: var(--fg-base);
		font-size: 13px;
		font-family: var(--font-mono);
		padding: 6px 12px 6px 30px;
		border-radius: 6px;
		outline: none;
	}
	.url-input:focus { border-color: var(--accent); }

	.send-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		background-color: var(--accent);
		color: #ffffff;
		border: none;
		padding: 6px 16px;
		border-radius: 6px;
		font-weight: 600;
		font-size: 13px;
		cursor: pointer;
		transition: opacity var(--transition-fast);
	}
	.send-btn:disabled { opacity: 0.5; cursor: not-allowed; }

	.client-body-split {
		flex: 1;
		display: grid;
		grid-template-columns: 1fr 1fr;
		overflow: hidden;
	}

	.request-pane {
		border-right: 1px solid var(--border-color);
		display: flex;
		flex-direction: column;
		overflow: hidden;
	}

	.pane-tabs {
		display: flex;
		gap: 4px;
		padding: 6px 12px;
		background-color: var(--bg-panel);
		border-bottom: 1px solid var(--border-color);
	}
	.tab-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		background: none;
		border: none;
		color: var(--fg-muted);
		font-size: 12px;
		padding: 4px 8px;
		border-radius: 4px;
		cursor: pointer;
	}
	.tab-btn:hover { color: var(--fg-base); }
	.tab-btn.active { background-color: var(--bg-hover); color: var(--accent); font-weight: 600; }

	.tab-content {
		flex: 1;
		padding: 10px;
		overflow-y: auto;
		display: flex;
		flex-direction: column;
	}

	.json-editor {
		flex: 1;
		width: 100%;
		background-color: var(--bg-base);
		border: 1px solid var(--border-color);
		color: var(--fg-base);
		font-family: var(--font-mono);
		font-size: 12px;
		padding: 10px;
		border-radius: 6px;
		resize: none;
		outline: none;
		line-height: 1.4;
	}
	.json-editor:focus { border-color: var(--accent); }

	.kv-table {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}
	.kv-header {
		display: grid;
		grid-template-columns: 1fr 1fr 30px;
		font-size: 11px;
		font-weight: 600;
		color: var(--fg-muted);
		padding: 0 4px;
	}
	.kv-row {
		display: flex;
		align-items: center;
		gap: 6px;
	}
	.kv-input {
		flex: 1;
		background-color: var(--bg-panel);
		border: 1px solid var(--border-color);
		color: var(--fg-base);
		font-size: 12px;
		font-family: var(--font-mono);
		padding: 4px 8px;
		border-radius: 4px;
		outline: none;
	}
	.del-btn {
		background: none;
		border: none;
		color: var(--fg-muted);
		cursor: pointer;
		padding: 4px;
	}
	.del-btn:hover { color: var(--fg-error); }
	.add-row-btn {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		background: none;
		border: 1px dashed var(--border-color);
		color: var(--fg-muted);
		padding: 6px;
		border-radius: 4px;
		font-size: 11px;
		cursor: pointer;
		margin-top: 6px;
	}
	.add-row-btn:hover { border-color: var(--accent); color: var(--fg-base); }

	.response-pane {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		background-color: #12121c;
	}

	.response-meta-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 8px 12px;
		background-color: var(--bg-panel);
		border-bottom: 1px solid var(--border-color);
	}
	.status-group {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.status-badge {
		font-size: 11px;
		font-weight: 700;
		padding: 2px 8px;
		border-radius: 4px;
	}
	.status-badge.success { background-color: rgba(34, 197, 94, 0.15); color: #22c55e; }
	.status-badge.error { background-color: rgba(239, 68, 68, 0.15); color: #ef4444; }
	.meta-pill {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-size: 11px;
		color: var(--fg-muted);
	}
	.meta-idle { font-size: 11px; color: var(--fg-muted); }

	.copy-resp-btn {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		background: none;
		border: 1px solid var(--border-color);
		color: var(--fg-muted);
		padding: 3px 8px;
		border-radius: 4px;
		font-size: 11px;
		cursor: pointer;
	}
	.copy-resp-btn:hover { color: var(--fg-base); background-color: var(--bg-hover); }

	.response-body-wrap {
		flex: 1;
		overflow-y: auto;
		padding: 12px;
	}
	.response-json {
		margin: 0;
		font-family: var(--font-mono);
		font-size: 12px;
		line-height: 1.45;
		color: #e2e8f0;
		white-space: pre-wrap;
	}
	.response-loading, .response-empty {
		height: 100%;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 10px;
		color: var(--fg-muted);
		font-size: 12px;
	}
	.spin { animation: spin 1s linear infinite; display: inline-block; }
	@keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
</style>
