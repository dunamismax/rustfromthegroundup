// The reactive progress store the UI uses. It starts empty (the server and
// prerendered pages know nothing about the learner) and connects to
// localStorage in the browser, from the root layout.

import {
	continueSlug,
	decodeProgressCode,
	EMPTY_PROGRESS,
	encodeProgressCode,
	markComplete,
	markIncomplete,
	mergeProgress,
	progressFor,
	recordView,
	type ProgressBackend,
	type ProgressSnapshot
} from './progress.js';

class ProgressStore {
	#snapshot = $state<ProgressSnapshot>(EMPTY_PROGRESS);
	#backend: ProgressBackend | null = null;
	#unsubscribe: (() => void) | undefined;
	/** False until the browser's stored progress has been read. */
	ready = $state(false);

	connect(backend: ProgressBackend): () => void {
		this.#unsubscribe?.();
		this.#backend?.close?.();
		this.#backend = backend;
		this.#snapshot = backend.read();
		this.#unsubscribe = backend.subscribe?.((snapshot) => (this.#snapshot = snapshot));
		this.ready = true;
		return () => this.#unsubscribe?.();
	}

	#save(next: ProgressSnapshot) {
		if (next === this.#snapshot) return;
		this.#snapshot = next;
		this.#backend?.write(next);
	}

	isComplete(slug: string): boolean {
		return Boolean(this.#snapshot.completed[slug]);
	}

	setComplete(slug: string, complete: boolean) {
		this.#save(
			complete
				? markComplete(this.#snapshot, slug, new Date())
				: markIncomplete(this.#snapshot, slug)
		);
	}

	view(slug: string) {
		this.#save(recordView(this.#snapshot, slug, new Date()));
	}

	exportCode(): string {
		return encodeProgressCode(this.#snapshot);
	}

	/** Merge progress from a transfer code; returns the number of completed lessons after merge, or null if invalid. */
	importCode(code: string): number | null {
		const decoded = decodeProgressCode(code);
		if (!decoded) return null;
		const merged = mergeProgress(this.#snapshot, decoded);
		this.#save(merged);
		return Object.keys(merged.completed).length;
	}

	progressFor(slugs: string[]) {
		return progressFor(this.#snapshot, slugs);
	}

	continueSlug(order: string[]) {
		return continueSlug(this.#snapshot, order);
	}

	get lastViewed() {
		return this.#snapshot.lastViewed;
	}
}

export const progress = new ProgressStore();
