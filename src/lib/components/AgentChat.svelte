<script lang="ts">
	import { ChevronDown, Send, Trash2, Bot, Loader } from 'lucide-svelte';
	import { chatHistory, isAgentThinking, sendMessage, clearChat } from '$lib/store';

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
		<Bot size={14} />
		<span>AGENT CHAT</span>
		<button class="clear-btn" onclick={clearChat} title="Clear chat">
			<Trash2 size={13} />
		</button>
	</div>

	<div class="chat-history" bind:this={chatContainer}>
		{#each $chatHistory as msg}
			<div class="message {msg.role}">
				{#if msg.role === 'user'}
					<div class="msg-label">YOU</div>
				{:else}
					<div class="msg-label">AGENT</div>
				{/if}
				<div class="msg-content">{msg.content}</div>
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
		gap: 8px;
		padding: 8px 12px;
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 1px;
		color: var(--fg-muted);
		border-bottom: 1px solid var(--border-color);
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
</style>
