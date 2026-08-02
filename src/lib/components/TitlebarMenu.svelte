<script lang="ts" module>
	export type MenuItemType = {
		label?: string;
		shortcut?: string;
		action?: () => void;
		separator?: boolean;
		disabled?: boolean;
		submenu?: MenuItemType[];
	};
</script>

<script lang="ts">
	import { ChevronRight } from 'lucide-svelte';
	import TitlebarMenu from './TitlebarMenu.svelte';

	let { 
		items,
		onClose,
		x = undefined,
		y = undefined,
		isSubmenu = false
	} = $props<{
		items: MenuItemType[];
		onClose: () => void;
		x?: number;
		y?: number;
		isSubmenu?: boolean;
	}>();

	let activeSubmenuIndex = $state<number | null>(null);

	function handleClick(item: MenuItemType, e: MouseEvent) {
		if (item.disabled || item.separator) {
			e.stopPropagation();
			return;
		}
		if (item.submenu) {
			e.stopPropagation();
			return;
		}
		if (item.action) item.action();
		onClose();
	}

	function onWindowClick(e: MouseEvent) {
		if (!isSubmenu) {
			onClose();
		}
	}
</script>

<svelte:window onclick={onWindowClick} />

<div 
	class="menu-dropdown {isSubmenu ? 'is-submenu' : ''}" 
	style={x !== undefined && y !== undefined ? `left: ${x}px; top: ${y}px;` : ''}
	onclick={(e) => e.stopPropagation()}
	role="presentation"
>
	<div class="menu-items">
		{#each items as item, i}
			{#if item.separator}
				<div class="menu-separator"></div>
			{:else}
				<button 
					class="menu-item-row" 
					class:disabled={item.disabled}
					onmouseenter={() => activeSubmenuIndex = i}
					onclick={(e) => handleClick(item, e)}
				>
					<span class="label">{item.label}</span>
					{#if item.shortcut}
						<span class="shortcut">{item.shortcut}</span>
					{/if}
					{#if item.submenu}
						<span class="submenu-icon"><ChevronRight size={14} /></span>
						
						{#if activeSubmenuIndex === i}
							<!-- Recursive submenu rendered relatively to the row -->
							<div class="submenu-anchor">
								<TitlebarMenu 
									items={item.submenu} 
									onClose={onClose} 
									isSubmenu={true} 
								/>
							</div>
						{/if}
					{/if}
				</button>
			{/if}
		{/each}
	</div>
</div>

<style>
	.menu-dropdown {
		position: absolute;
		background-color: var(--bg-panel, #252526);
		border: 1px solid var(--border-color, #454545);
		box-shadow: 0 4px 6px rgba(0, 0, 0, 0.4);
		border-radius: 5px;
		min-width: 250px;
		z-index: 9999;
		padding: 4px 0;
		color: #cccccc;
		font-family: var(--font-sans);
	}
	.menu-dropdown.is-submenu {
		position: absolute;
		left: 100%;
		top: -4px; /* Align visually */
	}
	
	.menu-items {
		display: flex;
		flex-direction: column;
	}

	.menu-separator {
		height: 1px;
		background-color: var(--border-color, #454545);
		margin: 4px 10px;
	}

	.menu-item-row {
		background: none;
		border: none;
		display: flex;
		align-items: center;
		padding: 6px 20px 6px 30px; /* space for checkmarks on left in VSCode */
		cursor: default;
		color: #cccccc;
		font-size: 13px;
		text-align: left;
		position: relative;
	}
	
	.menu-item-row:hover {
		background-color: #04395e;
		color: #ffffff;
	}
	
	.menu-item-row.disabled {
		color: #555555;
	}
	.menu-item-row.disabled:hover {
		background-color: transparent;
	}

	.label {
		flex: 1;
		white-space: nowrap;
	}
	
	.shortcut {
		margin-left: 30px;
		opacity: 0.6;
		font-size: 12px;
	}

	.submenu-icon {
		margin-left: 10px;
		display: flex;
		align-items: center;
		opacity: 0.8;
	}

	.submenu-anchor {
		position: absolute;
		top: 0;
		right: 0;
		width: 0;
		height: 0;
	}
</style>
