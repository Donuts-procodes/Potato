<script lang="ts">
	import '../app.css';
	let { children } = $props();
</script>

<div class="app">
	{@render children()}
</div>

<style>
	.app {
		display: flex;
		height: 100vh;
		width: 100vw;
	}
</style>
