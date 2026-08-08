<script lang="ts">
	import { 
		Play, Pause, StepForward, ArrowDownToLine, ArrowUpFromLine, 
		RotateCcw, Square, GripVertical, Bug 
	} from 'lucide-svelte';

	let { 
		isPaused = true,
		currentFrame = 'main() line 42',
		onContinue,
		onStepOver,
		onStepInto,
		onStepOut,
		onRestart,
		onStop
	} = $props<{
		isPaused?: boolean;
		currentFrame?: string;
		onContinue: () => void;
		onStepOver: () => void;
		onStepInto: () => void;
		onStepOut: () => void;
		onRestart: () => void;
		onStop: () => void;
	}>();
</script>

<div class="debug-control-bar" role="toolbar" aria-label="Debug Controls">
	<div class="drag-handle" title="Drag Debugger Bar">
		<GripVertical size={14} />
		<Bug size={14} color="#f59e0b" />
	</div>

	<div class="control-actions">
		<button class="dbg-btn continue" title="Continue (F5)" onclick={onContinue}>
			{#if isPaused}
				<Play size={13} fill="currentColor" />
			{:else}
				<Pause size={13} fill="currentColor" />
			{/if}
		</button>

		<button class="dbg-btn" title="Step Over (F10)" onclick={onStepOver}>
			<StepForward size={13} />
		</button>

		<button class="dbg-btn" title="Step Into (F11)" onclick={onStepInto}>
			<ArrowDownToLine size={13} />
		</button>

		<button class="dbg-btn" title="Step Out (Shift+F11)" onclick={onStepOut}>
			<ArrowUpFromLine size={13} />
		</button>

		<div class="dbg-divider"></div>

		<button class="dbg-btn restart" title="Restart Debugging (Ctrl+Shift+F5)" onclick={onRestart}>
			<RotateCcw size={13} />
		</button>

		<button class="dbg-btn stop" title="Stop Debugging (Shift+F5)" onclick={onStop}>
			<Square size={12} fill="currentColor" />
		</button>
	</div>

	<div class="debug-frame-info">
		<span class="status-dot"></span>
		<span class="frame-text">{currentFrame}</span>
	</div>
</div>

<style>
	.debug-control-bar {
		position: absolute;
		top: 10px;
		left: 50%;
		transform: translateX(-50%);
		background: rgba(24, 24, 37, 0.95);
		backdrop-filter: blur(12px);
		border: 1px solid var(--border-color);
		border-radius: 6px;
		box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
		display: flex;
		align-items: center;
		padding: 4px 8px;
		gap: 8px;
		z-index: 9999;
		color: var(--fg-base);
		font-family: var(--font-sans);
		user-select: none;
	}

	.drag-handle {
		display: flex;
		align-items: center;
		gap: 4px;
		color: var(--fg-muted);
		cursor: grab;
	}

	.control-actions {
		display: flex;
		align-items: center;
		gap: 4px;
	}

	.dbg-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		background: none;
		border: none;
		color: var(--fg-base);
		padding: 5px;
		border-radius: 4px;
		cursor: pointer;
		transition: all var(--transition-fast);
	}
	.dbg-btn:hover { background-color: var(--bg-hover); }

	.dbg-btn.continue { color: #22c55e; }
	.dbg-btn.continue:hover { background-color: rgba(34, 197, 94, 0.15); }

	.dbg-btn.restart { color: #3b82f6; }
	.dbg-btn.stop { color: #ef4444; }
	.dbg-btn.stop:hover { background-color: rgba(239, 68, 68, 0.15); }

	.dbg-divider {
		width: 1px;
		height: 14px;
		background-color: var(--border-color);
		margin: 0 2px;
	}

	.debug-frame-info {
		display: flex;
		align-items: center;
		gap: 6px;
		font-size: 11px;
		color: var(--fg-muted);
		padding-left: 6px;
		border-left: 1px solid var(--border-color);
	}
	.status-dot {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background-color: #f59e0b;
	}
	.frame-text {
		font-family: var(--font-mono);
		white-space: nowrap;
	}
</style>
