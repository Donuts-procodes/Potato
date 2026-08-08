<script lang="ts">
	import { listen } from '@tauri-apps/api/event';
	import { CheckCircle2, AlertTriangle, Info, X, Sparkles, Loader2 } from 'lucide-svelte';
	import { onMount } from 'svelte';

	interface ToastItem {
		id: string;
		title: string;
		message: string;
		type: 'info' | 'success' | 'error' | 'warning';
	}

	let toasts = $state<ToastItem[]>([]);

	export function addToast(toast: Omit<ToastItem, 'id'>) {
		const id = Date.now().toString();
		const newItem: ToastItem = { ...toast, id };
		toasts = [...toasts, newItem];
		setTimeout(() => {
			toasts = toasts.filter(t => t.id !== id);
		}, 4500);
	}

	export function removeToast(id: string) {
		toasts = toasts.filter(t => t.id !== id);
	}

	onMount(async () => {
		try {
			await listen<{ task_id: string; name: string; status: string; message: string }>('task-status', (event) => {
				const payload = event.payload;
				if (payload.status === 'success') {
					addToast({ title: payload.name, message: payload.message, type: 'success' });
				} else if (payload.status === 'failed') {
					addToast({ title: payload.name, message: payload.message, type: 'error' });
				} else {
					addToast({ title: payload.name, message: payload.message, type: 'info' });
				}
			});

			await listen<number>('rag-index-status', (event) => {
				addToast({
					title: 'RAG Semantic Index',
					message: `Successfully indexed ${event.payload} codebase chunks into local RAG memory.`,
					type: 'info'
				});
			});
		} catch (e) {
			console.error('Failed to register toast event listeners:', e);
		}
	});
</script>

<div class="toast-container">
	{#each toasts as t (t.id)}
		<div class="toast-card {t.type}">
			<div class="toast-icon">
				{#if t.type === 'success'}
					<CheckCircle2 size={16} color="#4ade80" />
				{:else if t.type === 'error'}
					<AlertTriangle size={16} color="#f87171" />
				{:else if t.type === 'warning'}
					<AlertTriangle size={16} color="#fbbf24" />
				{:else}
					<Sparkles size={16} color="#60a5fa" />
				{/if}
			</div>

			<div class="toast-content">
				<div class="toast-title">{t.title}</div>
				<div class="toast-msg">{t.message}</div>
			</div>

			<button class="toast-close" onclick={() => removeToast(t.id)}>
				<X size={13} />
			</button>
		</div>
	{/each}
</div>

<style>
	.toast-container {
		position: fixed;
		bottom: 24px;
		right: 24px;
		display: flex;
		flex-direction: column;
		gap: 10px;
		z-index: 99999;
		pointer-events: none;
		max-width: 360px;
	}
	.toast-card {
		pointer-events: auto;
		display: flex;
		align-items: flex-start;
		gap: 10px;
		padding: 12px 14px;
		background-color: var(--bg-panel, #1e1e2e);
		border: 1px solid var(--border-color, #313244);
		border-radius: 8px;
		box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);
		color: var(--fg-base, #cdd6f4);
		font-family: var(--font-sans);
		backdrop-filter: blur(12px);
		transition: all 0.2s cubic-bezier(0.16, 1, 0.3, 1);
		animation: toastIn 0.25s cubic-bezier(0.16, 1, 0.3, 1);
	}
	@keyframes toastIn {
		from { opacity: 0; transform: translateY(12px) scale(0.95); }
		to { opacity: 1; transform: translateY(0) scale(1); }
	}

	.toast-card.success { border-left: 4px solid #4ade80; }
	.toast-card.error { border-left: 4px solid #f87171; }
	.toast-card.warning { border-left: 4px solid #fbbf24; }
	.toast-card.info { border-left: 4px solid #60a5fa; }

	.toast-icon {
		display: flex;
		align-items: center;
		padding-top: 1px;
	}
	.toast-content {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.toast-title {
		font-weight: 600;
		font-size: 12px;
		color: var(--fg-base);
	}
	.toast-msg {
		font-size: 11px;
		color: var(--fg-muted);
		line-height: 1.35;
	}
	.toast-close {
		background: none;
		border: none;
		color: var(--fg-muted);
		cursor: pointer;
		padding: 2px;
		display: flex;
		border-radius: 4px;
	}
	.toast-close:hover {
		color: var(--fg-base);
		background-color: var(--bg-hover);
	}
</style>
