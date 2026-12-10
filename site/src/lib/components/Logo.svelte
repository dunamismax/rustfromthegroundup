<script lang="ts">
	// Original geometric mark: an R standing on two layers of ground (sibling
	// of C From The Ground Up's mark; never uses the Rust logo).
	let { class: className = 'size-8' }: { class?: string } = $props();
</script>

<svg class={className} viewBox="0 0 32 32" aria-hidden="true" focusable="false">
	<rect width="32" height="32" rx="7" class="fill-accent" />
	<path
		d="M11 20.5V7.5h6.2a4 4 0 0 1 0 8H11m5.2 0 4.8 5"
		fill="none"
		class="stroke-on-accent"
		stroke-width="3.2"
		stroke-linecap="round"
		stroke-linejoin="round"
	/>
	<rect x="7" y="24" width="18" height="2.25" rx="1.1" class="fill-on-accent" />
	<rect x="10" y="27.5" width="12" height="1.75" rx="0.9" class="fill-ember" />
</svg>
