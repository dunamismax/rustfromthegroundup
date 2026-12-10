<script lang="ts">
	import {
		BOOK_URL,
		C_COURSE_URL,
		GITHUB_URL,
		LICENSE_URL,
		SITE_NAME,
		TRADEMARK_NOTICE
	} from '#lib/site.js';
</script>

<footer class="mt-24 border-t border-line bg-sunken/50">
	<div class="mx-auto max-w-7xl px-4 py-10 text-sm text-muted sm:px-6">
		<div class="flex flex-col gap-6 sm:flex-row sm:items-start sm:justify-between">
			<div class="max-w-sm">
				<p class="font-semibold text-ink">{SITE_NAME}</p>
				<p class="mt-1">
					A free, progressive Rust course. Every lesson is a small, runnable program, and the
					comments are the lesson.
				</p>
			</div>
			<nav aria-label="Footer" class="grid grid-cols-2 gap-x-10 gap-y-2">
				<a class="hover:text-ink" href="/lessons">All lessons</a>
				<a class="hover:text-ink" href={GITHUB_URL}>Source on GitHub</a>
				<a class="hover:text-ink" href="/setup">Setup guide</a>
				<a class="hover:text-ink" href={BOOK_URL}>Read as a book</a>
				<a class="hover:text-ink" href="/glossary">Glossary</a>
				<a class="hover:text-ink" href={C_COURSE_URL}>Sister C course</a>
				<a class="hover:text-ink" href="/about">About</a>
				<a class="hover:text-ink" href="/downloads/rust-from-the-ground-up.zip">Download (.zip)</a>
				<a class="hover:text-ink" href="/privacy">Privacy</a>
				<a class="hover:text-ink" href={LICENSE_URL}>MIT License</a>
			</nav>
		</div>
		<p class="mt-8 border-t border-line pt-6 text-xs text-muted">{TRADEMARK_NOTICE}</p>
	</div>
</footer>
