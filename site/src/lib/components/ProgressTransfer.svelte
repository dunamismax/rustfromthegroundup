<script lang="ts">
	import { progress } from '#lib/progress/progress.svelte.js';

	// Browser-only progress transfer (Q-5): export a compact code to move
	// progress to another device without creating an account, or paste a code
	// from another device to merge it here.
	let copied = $state(false);
	let importText = $state('');
	let status = $state<{ tone: 'ok' | 'error'; message: string } | null>(null);

	const exportCode = $derived(progress.ready ? progress.exportCode() : '');

	async function copyCode() {
		if (!exportCode) return;
		try {
			await navigator.clipboard.writeText(exportCode);
			copied = true;
			setTimeout(() => (copied = false), 2000);
		} catch {
			copied = false;
		}
	}

	function handleImport(event: SubmitEvent) {
		event.preventDefault();
		const result = progress.importCode(importText);
		if (result === null) {
			status = {
				tone: 'error',
				message:
					'That does not look like a valid RFTGU1 progress code. Check that you copied all of it.'
			};
			return;
		}
		importText = '';
		status = {
			tone: 'ok',
			message: `Progress merged — you now have ${result} completed ${result === 1 ? 'lesson' : 'lessons'} saved in this browser.`
		};
	}
</script>

{#if progress.ready}
	<details class="mt-6 rounded-xl border border-line bg-raised p-4">
		<summary class="cursor-pointer text-sm font-medium text-ink">
			Move progress between devices (export / import code)
		</summary>
		<div class="mt-4 space-y-5 text-sm">
			<p class="text-muted">
				No account needed: copy your code below and paste it on another browser or device. Importing
				merges your completed lessons without erasing what is already checked off here.
			</p>

			<div>
				<label for="progress-export-code" class="block text-xs font-semibold text-ink">
					Your export code
				</label>
				<div class="mt-1.5 flex gap-2">
					<input
						id="progress-export-code"
						type="text"
						readonly
						value={exportCode}
						class="min-w-0 flex-1 rounded-lg border border-line bg-sunken px-3 py-1.5 font-mono text-xs text-ink"
					/>
					<button
						type="button"
						class="shrink-0 rounded-lg border border-line-strong bg-canvas px-3 py-1.5 text-xs font-semibold text-ink hover:border-accent hover:text-accent"
						onclick={copyCode}
					>
						{copied ? 'Copied' : 'Copy code'}
					</button>
				</div>
			</div>

			<form onsubmit={handleImport} class="space-y-2">
				<label for="progress-import-code" class="block text-xs font-semibold text-ink">
					Import a code from another device
				</label>
				<div class="flex flex-wrap gap-2">
					<input
						id="progress-import-code"
						type="text"
						bind:value={importText}
						placeholder="Paste RFTGU1:... code"
						class="min-w-0 flex-1 rounded-lg border border-line bg-canvas px-3 py-1.5 font-mono text-xs text-ink placeholder:text-muted"
					/>
					<button
						type="submit"
						class="shrink-0 rounded-lg bg-accent px-3.5 py-1.5 text-xs font-semibold text-on-accent hover:bg-accent-hover"
					>
						Import progress
					</button>
				</div>
				{#if status}
					<p
						class="text-xs font-medium {status.tone === 'ok' ? 'text-success' : 'text-danger'}"
						aria-live="polite"
					>
						{status.message}
					</p>
				{/if}
			</form>
		</div>
	</details>
{/if}
