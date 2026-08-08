<script lang="ts">
	import { settings } from '$lib/store';
	import { 
		Folder, FolderOpen, FileCode, FileText, FileJson, 
		FileSpreadsheet, FileBox, FileCog, FileCode2, File 
	} from 'lucide-svelte';

	let { filename = '', isDir = false, expanded = false, size = 14 }: {
		filename?: string;
		isDir?: boolean;
		expanded?: boolean;
		size?: number;
	} = $props();

	let currentTheme = $derived($settings.file_icon_theme || 'Material Icon Theme');
	let ext = $derived(filename.split('.').pop()?.toLowerCase() || '');

	// Material Icon Theme (Rich colorful extension icons)
	function getMaterialIcon(): { icon: string; color?: string } {
		if (isDir) return { icon: expanded ? '📂' : '📁' };
		
		switch (ext) {
			case 'rs': return { icon: '🦀', color: '#dea584' };
			case 'ts': case 'tsx': return { icon: '🔷', color: '#3178c6' };
			case 'js': case 'jsx': return { icon: '🟨', color: '#f7df1e' };
			case 'svelte': return { icon: '🟧', color: '#ff3e00' };
			case 'py': return { icon: '🐍', color: '#3776ab' };
			case 'json': return { icon: '📋', color: '#cbcb41' };
			case 'toml': case 'yaml': case 'yml': return { icon: '⚙️', color: '#e5c07b' };
			case 'css': case 'scss': return { icon: '🎨', color: '#1572b6' };
			case 'html': return { icon: '🌐', color: '#e34f26' };
			case 'md': return { icon: '📝', color: '#42a5f5' };
			case 'lock': return { icon: '🔒', color: '#e06c75' };
			case 'png': case 'jpg': case 'jpeg': case 'svg': case 'ico': return { icon: '🖼️', color: '#98c379' };
			default: return { icon: '📄', color: '#abb2bf' };
		}
	}

	// Seti Monokai Theme (Dark tech icons with Seti color scheme)
	function getSetiColor(): string {
		switch (ext) {
			case 'rs': return '#e5c07b';
			case 'ts': case 'tsx': return '#519aba';
			case 'js': case 'jsx': return '#e5c07b';
			case 'svelte': return '#e06c75';
			case 'py': return '#61afef';
			case 'json': return '#98c379';
			case 'html': return '#e06c75';
			case 'css': return '#56b6c2';
			default: return '#abb2bf';
		}
	}

	// Fluent Icons Theme (Fluent UI badges)
	function getFluentIcon(): string {
		if (isDir) return expanded ? '📂' : '📁';
		switch (ext) {
			case 'rs': return '⚡';
			case 'ts': case 'tsx': return '💠';
			case 'js': case 'jsx': return '🟡';
			case 'svelte': return '🔥';
			case 'py': return '🐍';
			case 'json': return '📊';
			case 'toml': case 'yaml': return '🛠️';
			case 'md': return '📘';
			default: return '📄';
		}
	}
</script>

{#if currentTheme === 'VS Code (Minimal)'}
	{#if isDir}
		{#if expanded}
			<FolderOpen {size} class="icon folder-icon" />
		{:else}
			<Folder {size} class="icon folder-icon" />
		{/if}
	{:else if ['rs', 'ts', 'js', 'svelte', 'py', 'html'].includes(ext)}
		<FileCode {size} class="icon file-icon" />
	{:else if ['json', 'toml', 'yaml', 'yml'].includes(ext)}
		<FileJson {size} class="icon file-icon" />
	{:else}
		<File {size} class="icon file-icon" />
	{/if}

{:else if currentTheme === 'Seti (Monokai)'}
	{#if isDir}
		{#if expanded}
			<FolderOpen {size} style="color: #61afef" class="icon" />
		{:else}
			<Folder {size} style="color: #61afef" class="icon" />
		{/if}
	{:else}
		<FileCode2 {size} style="color: {getSetiColor()}" class="icon" />
	{/if}

{:else if currentTheme === 'Fluent Icons'}
	<span class="emoji-icon" style="font-size: {size}px">{getFluentIcon()}</span>

{:else}
	<!-- Default: Material Icon Theme (Colorful Emojis & Badges) -->
	{@const mat = getMaterialIcon()}
	<span class="emoji-icon" style="font-size: {size}px">{mat.icon}</span>
{/if}

<style>
	.emoji-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		line-height: 1;
		flex-shrink: 0;
	}
	:global(.folder-icon) { color: var(--fg-accent, #89b4fa); }
	:global(.file-icon) { color: var(--fg-muted, #9399b2); }
</style>
