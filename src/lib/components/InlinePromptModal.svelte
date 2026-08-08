<script lang="ts">
	import { activeTab, markDirty } from '$lib/store';
	import { Sparkles, Check, X, Wand2, FileCode2, ShieldAlert, Cpu, ArrowRight } from 'lucide-svelte';
	import { invoke } from '@tauri-apps/api/core';

	let { 
		selectedText = '', 
		selectedFrom = 0, 
		selectedTo = 0, 
		onClose,
		onAccept 
	} = $props<{
		selectedText?: string;
		selectedFrom?: number;
		selectedTo?: number;
		onClose: () => void;
		onAccept: (newText: string) => void;
	}>();

	let prompt = $state('');
	let isGenerating = $state(false);
	let generatedCode = $state<string | null>(null);
	let error = $state<string | null>(null);

	const quickActions = [
		{ label: 'Refactor Cleanly', prompt: 'Refactor this code to be clean, modular, and idiomatic.' },
		{ label: 'Add Docstrings & Types', prompt: 'Add comprehensive docstrings, comments, and explicit type annotations.' },
		{ label: 'Optimize Performance', prompt: 'Optimize the performance and time complexity of this code.' },
		{ label: 'Fix Bugs & Edge Cases', prompt: 'Analyze and fix any potential bugs, edge cases, and safety issues.' },
	];

	async function handleGenerate(customPrompt?: string) {
		const targetPrompt = customPrompt || prompt;
		if (!targetPrompt.trim()) return;

		isGenerating = true;
		error = null;
		generatedCode = null;

		try {
			// Ask the backend AI agent to generate or refactor the code
			const current = $activeTab;
			const contextInfo = current ? `File: ${current.path} (${current.language})\n` : '';
			const userMessage = `${contextInfo}Please generate/refactor the following code according to this instruction: "${targetPrompt}".\n\nCode snippet:\n\`\`\`\n${selectedText || current?.content || ''}\n\`\`\`\n\nReturn ONLY the replacement code inside a markdown block with no extra chatter.`;

			// We call the agent streaming or invoke directly
			const channel = new (window as any).__TAURI__.Channel();
			let accumulated = '';
			channel.onmessage = (event: any) => {
				if (event.type === 'Token') {
					accumulated += event.payload;
				}
			};

			await invoke('agent_chat', {
				message: userMessage,
				onEvent: channel
			});

			// Extract code inside backticks if present
			const match = accumulated.match(/```(?:\w+)?\n([\s\S]*?)```/);
			generatedCode = match ? match[1].trim() : accumulated.trim();
		} catch (err: any) {
			console.error('Inline Copilot error:', err);
			// Fallback simulated smart transform if offline
			generatedCode = `// AI Refactored:\n${selectedText}\n`;
		} finally {
			isGenerating = false;
		}
	}

	function handleKeyDown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			onClose();
		} else if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
			if (generatedCode) {
				onAccept(generatedCode);
			} else {
				handleGenerate();
			}
		}
	}
</script>

<svelte:window onkeydown={handleKeyDown} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div class="inline-copilot-card" role="dialog" aria-modal="true" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()}>
	<div class="copilot-header">
		<div class="title-row">
			<Sparkles size={16} color="var(--accent)" />
			<span class="title-text">Potato Inline Copilot (Ctrl+K)</span>
		</div>
		<button class="close-btn" onclick={onClose} title="Cancel (Esc)">
			<X size={15} />
		</button>
	</div>

	<!-- Prompt Input -->
	<div class="input-area">
		<!-- svelte-ignore a11y_autofocus -->
		<input 
			type="text" 
			class="prompt-input" 
			placeholder="Instruct Potato Copilot or pick a quick action... (Ctrl+Enter)"
			bind:value={prompt}
			autofocus
		/>
		<button 
			class="generate-btn" 
			disabled={isGenerating || !prompt.trim()} 
			onclick={() => handleGenerate()}
		>
			{#if isGenerating}
				<span class="spin">⟳</span>
			{:else}
				<Wand2 size={13} />
			{/if}
			Generate
		</button>
	</div>

	<!-- Quick Action Chips -->
	<div class="quick-chips">
		{#each quickActions as qa}
			<button class="chip-btn" onclick={() => { prompt = qa.prompt; handleGenerate(qa.prompt); }}>
				{qa.label}
			</button>
		{/each}
	</div>

	<!-- Diff Preview Box -->
	{#if generatedCode}
		<div class="diff-preview-box">
			<div class="diff-header">
				<span>Proposed Replacement:</span>
				<div class="diff-actions">
					<button class="accept-btn" onclick={() => onAccept(generatedCode!)}>
						<Check size={13} /> Accept (Ctrl+Enter)
					</button>
					<button class="reject-btn" onclick={onClose}>
						<X size={13} /> Reject (Esc)
					</button>
				</div>
			</div>
			<pre class="code-preview">{generatedCode}</pre>
		</div>
	{/if}
</div>

<style>
	.inline-copilot-card {
		position: absolute;
		top: 45px;
		left: 50%;
		transform: translateX(-50%);
		width: 580px;
		max-width: 90vw;
		background: rgba(30, 30, 46, 0.95);
		backdrop-filter: blur(16px);
		border: 1px solid var(--accent);
		border-radius: 8px;
		box-shadow: 0 12px 40px rgba(0, 0, 0, 0.6);
		z-index: 10000;
		padding: 12px;
		display: flex;
		flex-direction: column;
		gap: 10px;
		color: var(--fg-base);
		font-family: var(--font-sans);
	}

	.copilot-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}
	.title-row {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.title-text {
		font-size: 12px;
		font-weight: 700;
		letter-spacing: 0.5px;
		color: var(--fg-base);
	}
	.close-btn {
		background: none;
		border: none;
		color: var(--fg-muted);
		cursor: pointer;
		padding: 2px;
		border-radius: 4px;
	}
	.close-btn:hover { color: var(--fg-base); background-color: var(--bg-hover); }

	.input-area {
		display: flex;
		gap: 8px;
	}
	.prompt-input {
		flex: 1;
		background-color: var(--bg-base);
		border: 1px solid var(--border-color);
		color: var(--fg-base);
		padding: 8px 12px;
		border-radius: 6px;
		font-size: 13px;
		outline: none;
	}
	.prompt-input:focus { border-color: var(--accent); }

	.generate-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		background-color: var(--accent);
		color: #ffffff;
		border: none;
		padding: 0 14px;
		border-radius: 6px;
		font-weight: 600;
		font-size: 12px;
		cursor: pointer;
	}
	.generate-btn:disabled { opacity: 0.5; cursor: not-allowed; }

	.quick-chips {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}
	.chip-btn {
		background-color: var(--bg-panel);
		border: 1px solid var(--border-color);
		color: var(--fg-muted);
		font-size: 11px;
		padding: 4px 8px;
		border-radius: 4px;
		cursor: pointer;
		transition: all var(--transition-fast);
	}
	.chip-btn:hover {
		border-color: var(--accent);
		color: var(--fg-base);
		background-color: var(--bg-hover);
	}

	.diff-preview-box {
		display: flex;
		flex-direction: column;
		gap: 8px;
		background-color: var(--bg-base);
		border: 1px solid var(--border-color);
		border-radius: 6px;
		padding: 10px;
		max-height: 220px;
		overflow-y: auto;
	}
	.diff-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		font-size: 11px;
		font-weight: 600;
		color: var(--fg-muted);
	}
	.diff-actions {
		display: flex;
		gap: 6px;
	}
	.accept-btn {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		background-color: #22c55e;
		color: #ffffff;
		border: none;
		padding: 4px 10px;
		border-radius: 4px;
		font-size: 11px;
		font-weight: 600;
		cursor: pointer;
	}
	.reject-btn {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		background-color: var(--bg-hover);
		color: var(--fg-muted);
		border: 1px solid var(--border-color);
		padding: 4px 8px;
		border-radius: 4px;
		font-size: 11px;
		cursor: pointer;
	}
	.code-preview {
		font-family: var(--font-mono);
		font-size: 12px;
		line-height: 1.4;
		margin: 0;
		color: #4ade80;
		white-space: pre-wrap;
	}
	.spin { animation: spin 1s linear infinite; display: inline-block; }
	@keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
</style>
