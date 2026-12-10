<script lang="ts">
	import PageMeta from '#lib/components/PageMeta.svelte';
	import { UMAMI_WEBSITE_ID } from '#lib/analytics.js';
	import { BOOK_URL, C_COURSE_URL, GITHUB_URL, LICENSE_URL, TRADEMARK_NOTICE } from '#lib/site.js';

	const analytics = UMAMI_WEBSITE_ID !== '';
</script>

<PageMeta
	title="About"
	description="Why Rust From The Ground Up exists, how every lesson, quiz, exercise, and compiler error is checked in CI, and how to contribute. MIT License."
/>

<div class="mx-auto max-w-prose px-4 py-12 sm:px-6">
	<h1 class="text-title font-bold">About the course</h1>
	<div class="prose mt-8">
		<p>
			Rust From The Ground Up is a free, progressive course in the Rust programming language and the
			sister project to <a href={C_COURSE_URL}>C From The Ground Up</a>. It starts with your first
			<code>println!</code>, gives ownership a full nine-lesson part, moves through traits,
			iterators, concurrency, async networking, and <code>unsafe</code> Rust, and closes with a persistent
			key-value store capstone.
		</p>

		<h2 id="how-it-is-made">How it is made</h2>
		<p>
			Every lesson is a small, readable, runnable Rust program, and its comments are the lesson. The
			source files under <code>lessons/</code> are the single source of truth: this website and the
			<a href={BOOK_URL}>mdBook edition</a> both embed them directly at build time, so what you read is
			always what compiles.
		</p>
		<p>
			Nothing is claimed that is not checked. Every commit runs <code>cargo xtask verify</code>
			natively on Linux, macOS, and Windows: rustfmt, Clippy with warnings denied, all lesson unit and
			integration tests, 30 deliberate compiler-error examples checked for their exact error codes, 192
			self-checking exercises verified both failing (starter) and passing (solution), 256 compiler-verified
			quiz questions, binary run cases (good input, garbage, and EOF), Miri on every lesson that teaches
			<code>unsafe</code>, and fuzzing targets for the parsers.
		</p>

		<h2 id="who-it-is-for">Who it is for</h2>
		<p>
			Complete beginners, programmers coming from Python, JavaScript, Go, or C, and learners who
			want a clear mental model of ownership and the borrow checker. No C experience is required —
			bridge links to the sister C course are optional side notes.
		</p>

		<h2 id="privacy">Privacy</h2>
		<p>
			{#if analytics}
				There are no ads and no third-party trackers. The site counts page views with its own copy
				of Umami, which sets no cookies and stores no IP addresses.
			{:else}
				There are no ads, no analytics, and no trackers.
			{/if}
			There are no accounts: your progress, theme, and OS tab live in this browser only, and you can copy
			a transfer code to move progress to another device. Read the
			<a href="/privacy">privacy policy</a> for full details.
		</p>

		<h2 id="help">Help and contributing</h2>
		<p>
			Found a mistake, or a comment that confused you? A wrong comment is a bug: please
			<a href="{GITHUB_URL}/issues">open an issue on GitHub</a>. The lessons, exercises, quizzes,
			book, and website all live in <a href={GITHUB_URL}>one repository</a>.
		</p>

		<h2 id="license">License and independence</h2>
		<p>
			Written by <a href="https://github.com/dunamismax">dunamismax</a> and released under the
			<a href={LICENSE_URL}>MIT License</a>. You may use, copy, and adapt it, including for
			teaching.
		</p>
		<p>{TRADEMARK_NOTICE}</p>
	</div>
</div>
