<script lang="ts">
	import { ChevronDown, Send, Trash2, Bot, Loader, Cpu } from 'lucide-svelte';
	import { chatHistory, isAgentThinking, sendMessage, clearChat, resolveDiff, settings, saveSettings } from '$lib/store';
	import DiffViewer from './DiffViewer.svelte';

	let input = $state('');

	async function submit(e: Event) {
		e.preventDefault();
		if (!input.trim() || $isAgentThinking) return;
		const msg = input.trim();
		input = '';
		await sendMessage(msg);
	}

	function onKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter' && !e.shiftKey) {
			e.preventDefault();
			submit(e);
		}
	}

	// Auto-scroll to bottom
	let chatContainer: HTMLElement;
	$effect(() => {
		if ($chatHistory && chatContainer) {
			setTimeout(() => chatContainer.scrollTop = chatContainer.scrollHeight, 50);
		}
	});
</script>

<div class="agent-panel">
	<div class="panel-header">
		<div class="header-title">
			<Bot size={14} />
			<span>AGENT</span>
		</div>

		<select 
			class="model-select-compact" 
			value={$settings.ai_model || 'gpt-4o'} 
			onchange={async (e) => {
				const val = (e.target as HTMLSelectElement).value;
				const provider = val.startsWith('gemini') ? 'gemini' : (val.startsWith('claude') ? 'anthropic' : (val.includes('deepseek') || val.includes('llama') ? 'ollama' : 'openai'));
				await saveSettings({ ...$settings, ai_model: val, ai_provider: provider });
			}}
		>
			<optgroup label="OpenAI">
				<option value="gpt-4o">gpt-4o</option>
				<option value="gpt-4o-mini">gpt-4o-mini</option>
				<option value="o1">o1</option>
				<option value="o3-mini">o3-mini</option>
			</optgroup>
			<optgroup label="Google Gemini">
				<option value="gemini-2.5-flash">gemini-2.5-flash</option>
				<option value="gemini-2.5-pro">gemini-2.5-pro</option>
				<option value="gemini-2.0-flash">gemini-2.0-flash</option>
				<option value="gemini-1.5-pro">gemini-1.5-pro</option>
			</optgroup>
			<optgroup label="Anthropic">
				<option value="claude-3-7-sonnet">claude-3-7-sonnet</option>
				<option value="claude-3-5-sonnet">claude-3-5-sonnet</option>
				<option value="claude-3-5-haiku">claude-3-5-haiku</option>
			</optgroup>
			<optgroup label="Ollama">
				<option value="deepseek-r1">deepseek-r1</option>
				<option value="llama3.3">llama3.3</option>
			</optgroup>
		</select>

		<button class="clear-btn" onclick={clearChat} title="Clear chat">
			<Trash2 size={13} />
		</button>
	</div>

	<div class="chat-history" bind:this={chatContainer}>
		{#each $chatHistory as msg}
			<div class="message {msg.role}">
				{#if msg.role === 'user'}
					<div class="msg-label">YOU</div>
				{:else if msg.role === 'tool'}
					<div class="msg-label" style="color: var(--fg-muted);">[TOOL EXECUTION]</div>
				{:else if msg.role === 'diff'}
					<div class="msg-label" style="color: var(--fg-accent);">[PROPOSED EDIT]</div>
				{:else}
					<div class="msg-label">AGENT</div>
				{/if}
				<div class="msg-content">
					{#if msg.role === 'diff' && msg.diffData}
						<div class="diff-wrapper">
							<div class="diff-container">
								<DiffViewer path={msg.diffData.path} currentContent={msg.diffData.new} originalContent={msg.diffData.original} />
							</div>
							{#if !msg.diffData.resolved}
								<div class="diff-actions">
									<button class="diff-btn accept" onclick={() => { msg.diffData!.resolved = true; resolveDiff(true); }}>Accept Edit</button>
									<button class="diff-btn reject" onclick={() => { msg.diffData!.resolved = true; resolveDiff(false); }}>Reject</button>
								</div>
							{:else}
								<div class="diff-resolved">Edit Resolved</div>
							{/if}
						</div>
					{:else}
						{msg.content}
					{/if}
				</div>
			</div>
		{/each}
		{#if $isAgentThinking}
			<div class="message thinking">
				<div class="msg-label">AGENT</div>
				<div class="thinking-indicator">
					<Loader size={14} class="spin" />
					<span>Thinking...</span>
				</div>
			</div>
		{/if}
	</div>

	<form class="input-form" onsubmit={submit}>
		<textarea
			class="chat-input"
			bind:value={input}
			onkeydown={onKeydown}
			placeholder="Ask anything about your code... (Enter to send)"
			rows={3}
			disabled={$isAgentThinking}
		></textarea>
		<button class="send-btn" type="submit" disabled={$isAgentThinking || !input.trim()}>
			<Send size={14} />
		</button>
	</form>
</div>

<style>
	.agent-panel {
		display: flex;
		flex-direction: column;
		height: 100%;
		background-color: var(--bg-panel);
	}
	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 8px 12px;
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 1px;
		color: var(--fg-muted);
		border-bottom: 1px solid var(--border-color);
	}
	.header-title {
		display: flex;
		align-items: center;
		gap: 6px;
	}
	.model-select-compact {
		background-color: var(--bg-base, #181825);
		border: 1px solid var(--border-color, #313244);
		color: var(--accent, #89b4fa);
		font-size: 11px;
		font-family: inherit;
		padding: 2px 6px;
		border-radius: 4px;
		outline: none;
		cursor: pointer;
		max-width: 140px;
	}
	.clear-btn {
		margin-left: auto;
		background: none;
		border: none;
		color: var(--fg-muted);
		cursor: pointer;
		padding: 2px;
		display: flex;
	}
	.clear-btn:hover { color: var(--fg-error); }

	.chat-history {
		flex: 1;
		overflow-y: auto;
		padding: 12px;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}
	.message {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}
	.msg-label {
		font-size: 10px;
		font-weight: 700;
		letter-spacing: 1px;
		color: var(--fg-muted);
	}
	.message.user .msg-label { color: var(--fg-accent); }
	.msg-content {
		font-size: 13px;
		line-height: 1.6;
		white-space: pre-wrap;
		word-break: break-word;
	}
	.thinking-indicator {
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--fg-muted);
		font-size: 13px;
	}
	:global(.spin) {
		animation: spin 1s linear infinite;
	}
	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}
	.input-form {
		display: flex;
		gap: 8px;
		padding: 10px 12px;
		border-top: 1px solid var(--border-color);
		align-items: flex-end;
	}
	.chat-input {
		flex: 1;
		background-color: var(--bg-base);
		border: 1px solid var(--border-color);
		color: var(--fg-base);
		padding: 8px 10px;
		border-radius: 4px;
		font-family: var(--font-sans);
		font-size: 13px;
		resize: none;
		outline: none;
		line-height: 1.5;
	}
	.chat-input:focus { border-color: var(--fg-accent); }
	.chat-input:disabled { opacity: 0.5; }
	.send-btn {
		background-color: var(--fg-accent);
		border: none;
		color: white;
		padding: 8px 10px;
		border-radius: 4px;
		cursor: pointer;
		display: flex;
		align-items: center;
	}
	.send-btn:disabled { opacity: 0.4; cursor: not-allowed; }
	.send-btn:hover:not(:disabled) { filter: brightness(1.2); }

	.diff-wrapper {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin-top: 4px;
	}
	.diff-container {
		height: 250px;
		border: 1px solid var(--border-color);
		border-radius: 4px;
		overflow: hidden;
		background: var(--bg-base);
	}
	.diff-actions {
		display: flex;
		gap: 8px;
	}
	.diff-btn {
		padding: 6px 12px;
		border: none;
		border-radius: 4px;
		font-size: 12px;
		font-weight: 600;
		cursor: pointer;
		flex: 1;
	}
	.diff-btn.accept {
		background-color: var(--fg-accent);
		color: white;
	}
	.diff-btn.accept:hover { filter: brightness(1.1); }
	.diff-btn.reject {
		background-color: var(--bg-surface);
		color: var(--fg-error);
		border: 1px solid var(--border-color);
	}
	.diff-btn.reject:hover { background-color: var(--bg-base); }
	.diff-resolved {
		font-size: 11px;
		color: var(--fg-muted);
		text-align: center;
		padding: 4px;
		font-style: italic;
	}
</style>
