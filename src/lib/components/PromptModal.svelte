<script lang="ts">
	import { promptState } from '$lib/store';

	let inputEl = $state<HTMLInputElement>();

	function close(val: string | null) {
		$promptState.resolve(val);
		$promptState.isOpen = false;
	}

	function onKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter') {
			close($promptState.value);
			e.preventDefault();
		} else if (e.key === 'Escape') {
			close(null);
			e.preventDefault();
		}
	}

	$effect(() => {
		if ($promptState.isOpen && inputEl) {
			inputEl.focus();
		}
	});
</script>

{#if $promptState.isOpen}
	<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
	<div class="prompt-overlay" onclick={() => close(null)} role="button" tabindex="0">
		<div class="prompt-modal" onclick={(e) => e.stopPropagation()} role="dialog" tabindex="-1">
			<div class="prompt-header">{$promptState.message}</div>
			<input 
				bind:this={inputEl}
				class="prompt-input"
				type="text"
				bind:value={$promptState.value}
				onkeydown={onKeydown}
			/>
			<div class="prompt-actions">
				<button class="btn-cancel" onclick={() => close(null)}>Cancel</button>
				<button class="btn-primary" onclick={() => close($promptState.value)}>OK</button>
			</div>
		</div>
	</div>
{/if}

<style>
	.prompt-overlay {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.5);
		z-index: 10000;
		display: flex;
		align-items: center;
		justify-content: center;
	}
	.prompt-modal {
		background: var(--bg-panel);
		border: 1px solid var(--border-color);
		border-radius: 8px;
		width: 400px;
		padding: 20px;
		box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5);
		display: flex;
		flex-direction: column;
		gap: 16px;
	}
	.prompt-header {
		font-size: 14px;
		font-weight: 500;
		color: var(--fg-base);
	}
	.prompt-input {
		width: 100%;
		background: var(--bg-input);
		border: 1px solid var(--border-color);
		color: var(--fg-base);
		padding: 8px 12px;
		border-radius: 4px;
		outline: none;
		font-family: inherit;
		font-size: 13px;
	}
	.prompt-input:focus {
		border-color: var(--fg-accent);
	}
	.prompt-actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
	}
	button {
		padding: 6px 16px;
		border-radius: 4px;
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
		border: none;
		transition: all 0.2s;
	}
	.btn-cancel {
		background: transparent;
		color: var(--fg-muted);
	}
	.btn-cancel:hover {
		background: var(--bg-hover);
		color: var(--fg-base);
	}
	.btn-primary {
		background: var(--fg-accent);
		color: white;
	}
	.btn-primary:hover {
		opacity: 0.9;
	}
</style>
