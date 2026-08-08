<script lang="ts">
	import { onMount } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { workspace } from '$lib/store';

	import { MergeView } from '@codemirror/merge';
	import { EditorState } from '@codemirror/state';
	import { basicSetup } from 'codemirror';
	import { oneDark } from '@codemirror/theme-one-dark';
	import { EditorView } from '@codemirror/view';

	let { path, currentContent, originalContent = undefined }: { path: string; currentContent: string; originalContent?: string } = $props();

	let container: HTMLElement;
	let ws = '';
	workspace.subscribe(v => ws = v);

	let mergeView: MergeView;

	onMount(() => {
		let unmounted = false;
		(async () => {
			let aDoc = originalContent;
			
			if (aDoc === undefined) {
				const relPath = path.replace(ws.replace(/\\/g, '/') + '/', '').replace(/\\/g, '/');
				try {
					aDoc = await invoke<string>('git_diff', { path: relPath });
				} catch {
					aDoc = ''; // untracked
				}
			}

			if (unmounted) return;

			const baseTheme = EditorView.theme({
				"&": { height: "100%", fontSize: "13px", fontFamily: "'JetBrains Mono', monospace" },
				".cm-scroller": { overflow: "auto" },
			});

			mergeView = new MergeView({
				a: EditorState.create({
					doc: originalContent,
					extensions: [basicSetup, oneDark, baseTheme, EditorView.editable.of(false)]
				}),
				b: EditorState.create({
					doc: currentContent,
					extensions: [basicSetup, oneDark, baseTheme, EditorView.editable.of(false)]
				}),
				parent: container
			});
		})();

		return () => {
			unmounted = true;
			mergeView?.destroy();
		};
	});
</script>

<div class="diff-wrap" bind:this={container}></div>

<style>
	.diff-wrap {
		width: 100%;
		height: 100%;
	}
	/* CodeMirror merge viewer spans 100% height automatically if setup right */
	:global(.cm-mergeView) {
		height: 100%;
	}
	:global(.cm-mergeViewEditors) {
		height: 100%;
	}
</style>
