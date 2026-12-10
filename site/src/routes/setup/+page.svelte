<script lang="ts">
	import { onMount } from 'svelte';
	import CopyButton from '#lib/components/CopyButton.svelte';
	import PageMeta from '#lib/components/PageMeta.svelte';
	import { GITHUB_URL } from '#lib/site.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	type Os = 'macos' | 'linux' | 'windows';
	const tabs: { id: Os; label: string }[] = [
		{ id: 'macos', label: 'macOS' },
		{ id: 'linux', label: 'Linux' },
		{ id: 'windows', label: 'Windows' }
	];
	const STORAGE_KEY = 'rftgu-setup-os';

	let selected = $state<Os>('macos');

	onMount(() => {
		let saved: string | null = null;
		try {
			saved = localStorage.getItem(STORAGE_KEY);
		} catch {
			// Ignore storage errors in private mode.
		}
		if (saved === 'macos' || saved === 'linux' || saved === 'windows') {
			selected = saved;
		} else if (/Windows/.test(navigator.userAgent)) {
			selected = 'windows';
		} else if (/Linux|X11|CrOS/.test(navigator.userAgent) && !/Android/.test(navigator.userAgent)) {
			selected = 'linux';
		}
	});

	function choose(os: Os) {
		selected = os;
		try {
			localStorage.setItem(STORAGE_KEY, os);
		} catch {
			// Ignore storage errors.
		}
	}

	function onKeydown(event: KeyboardEvent) {
		const index = tabs.findIndex((tab) => tab.id === selected);
		const moves: Record<string, number> = {
			ArrowRight: (index + 1) % tabs.length,
			ArrowLeft: (index - 1 + tabs.length) % tabs.length,
			Home: 0,
			End: tabs.length - 1
		};
		const next = moves[event.key];
		if (next === undefined) return;
		event.preventDefault();
		choose(tabs[next].id);
		document.getElementById(`setup-tab-${tabs[next].id}`)?.focus();
	}

	const toc = [
		{ id: 'what-you-need', text: 'What you need' },
		{ id: 'install-rust', text: 'Install Rust' },
		{ id: 'editor', text: 'Set up your editor' },
		{ id: 'get-the-course', text: 'Get the course files' },
		{ id: 'first-program', text: 'Run Lesson 1' },
		{ id: 'exercises', text: 'Running exercises' }
	];
</script>

<PageMeta
	title="Setup guide"
	description="Install Rust with rustup natively on macOS, Linux, or Windows, set up rust-analyzer, and run Lesson 1 with Cargo."
/>

{#snippet shell(lines: string[])}
	<div
		class="not-prose my-5 flex items-start gap-2 rounded-lg border border-code-line bg-code py-3 pr-2 pl-4"
	>
		<!-- A scrollable region must be reachable by keyboard (WCAG 2.1.1). -->
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<pre
			tabindex="0"
			class="min-w-0 flex-1 overflow-x-auto font-mono text-[0.8125rem] leading-relaxed text-code-ink"><code
				>{#each lines as line (line)}<span class="text-code-muted select-none"
						>$ </span>{`${line}\n`}{/each}</code
			></pre>
		<CopyButton getText={() => lines.join('\n') + '\n'} label="Copy" />
	</div>
{/snippet}

<div
	class="mx-auto max-w-7xl px-4 py-12 sm:px-6 xl:grid xl:grid-cols-[minmax(0,1fr)_13rem] xl:gap-10"
>
	<article class="min-w-0">
		<header class="max-w-prose">
			<p class="font-mono text-sm font-semibold text-ember">Before lesson 1</p>
			<h1 class="mt-2 text-title font-bold">Setup guide</h1>
			<p class="mt-4 text-lg text-muted">
				Ten minutes, once. Install Rust with <code
					class="rounded bg-sunken px-1.5 py-0.5 font-mono text-[0.9em] text-ink"
				>
					rustup
				</code>, clone the course, and run Lesson 1 natively on Linux, macOS, or Windows — no WSL
				required.
			</p>
		</header>

		<div class="prose mt-10 max-w-prose">
			<h2 id="what-you-need">What you need</h2>
			<ul>
				<li>
					<strong>Rust (<code>rustup</code>, <code>rustc</code>, and <code>cargo</code>)</strong> —
					<code>rustup</code> installs the compiler and automatically selects the exact version
					pinned by this repository's <code>rust-toolchain.toml</code>.
				</li>
				<li>
					<strong>A native C compiler and linker</strong> — Rust uses your operating system's linker
					for every binary, and Part 7's C interop lessons (Lessons 55 and 56) also compile C
					directly (Apple Clang on macOS, GCC/Clang on Linux, MSVC <code>cl.exe</code> on Windows).
				</li>
				<li>
					<strong>A terminal</strong> — Terminal on macOS, your Linux terminal emulator, or Windows Terminal
					/ PowerShell on Windows.
				</li>
				<li>
					<strong>An editor with <code>rust-analyzer</code></strong> — VS Code with the official
					<code>rust-analyzer</code> extension is a great free default; Zed, Helix, Neovim, and RustRover
					also work well.
				</li>
			</ul>

			<h2 id="install-rust">Install Rust</h2>
			<p>Pick your operating system below:</p>
		</div>

		<div class="not-prose my-6 max-w-prose overflow-hidden rounded-xl border border-line bg-raised">
			<div
				role="tablist"
				aria-label="Operating system"
				class="flex gap-1 border-b border-line px-2 pt-2"
			>
				{#each tabs as tab (tab.id)}
					<button
						type="button"
						role="tab"
						id="setup-tab-{tab.id}"
						aria-selected={selected === tab.id}
						aria-controls="setup-panel-{tab.id}"
						tabindex={selected === tab.id ? 0 : -1}
						class="rounded-t-lg px-4 py-2 text-sm font-medium transition-colors {selected === tab.id
							? 'border-b-2 border-accent text-ink'
							: 'text-muted hover:text-ink'}"
						onclick={() => choose(tab.id)}
						onkeydown={onKeydown}
					>
						{tab.label}
					</button>
				{/each}
			</div>

			<div
				role="tabpanel"
				id="setup-panel-{selected}"
				aria-labelledby="setup-tab-{selected}"
				class="prose max-w-none p-5"
			>
				{#if selected === 'macos'}
					<p>
						1. Open <strong>Terminal</strong> and install Apple's Command Line Tools (which provide
						the linker, Apple Clang, and <code>git</code>):
					</p>
					{@render shell(['xcode-select --install'])}
					<p>2. Install Rust with <code>rustup</code> and accept the default options:</p>
					{@render shell(["curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"])}
					<p>
						3. Open a fresh terminal window (or run <code>source "$HOME/.cargo/env"</code>) and
						verify:
					</p>
					{@render shell(['rustc --version', 'cargo --version'])}
				{:else if selected === 'linux'}
					<p>1. Install <code>curl</code>, <code>git</code>, and a C compiler/linker:</p>
					<p>Debian, Ubuntu, and Linux Mint:</p>
					{@render shell(['sudo apt update', 'sudo apt install build-essential curl git'])}
					<p>Fedora:</p>
					{@render shell(['sudo dnf install gcc curl git'])}
					<p>Arch Linux:</p>
					{@render shell(['sudo pacman -S base-devel curl git'])}
					<p>2. Install Rust with <code>rustup</code>:</p>
					{@render shell(["curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"])}
					<p>3. Open a fresh terminal window and verify:</p>
					{@render shell(['rustc --version', 'cargo --version'])}
				{:else}
					<p>Rust runs natively on Windows — no WSL needed.</p>
					<ol>
						<li>
							Download and run <code>rustup-init.exe</code> from
							<a href="https://rustup.rs">rustup.rs</a>.
						</li>
						<li>
							When prompted for the Microsoft C++ Build Tools, choose the
							<strong>Desktop development with C++</strong> workload (provides <code>link.exe</code>
							and <code>cl.exe</code>).
						</li>
						<li>
							Install <a href="https://git-scm.com/downloads/win">Git for Windows</a> if you do not
							already have <code>git</code>.
						</li>
					</ol>
					<p>
						Open a fresh <strong>Windows Terminal</strong> or <strong>PowerShell</strong> window and verify:
					</p>
					{@render shell(['rustc --version', 'cargo --version'])}
				{/if}
			</div>
		</div>

		<div class="prose max-w-prose">
			<h2 id="editor">Set up your editor</h2>
			<p>
				Install <a href="https://code.visualstudio.com/">Visual Studio Code</a> (or your preferred
				editor) and add the official <strong>rust-analyzer</strong> extension. It shows inline compiler
				diagnostics, inferred types, and standard library documentation on hover as you write code.
			</p>

			<h2 id="get-the-course">Get the course files</h2>
			<p>
				Clone the repository to get all {data.lessonCount} lessons, self-checking exercises, and worked
				solutions (or download the
				<a href="/downloads/rust-from-the-ground-up.zip">course .zip</a>):
			</p>
			{@render shell([`git clone ${GITHUB_URL}.git`, 'cd rustfromthegroundup'])}
			<p>
				Because the repository includes a <code>rust-toolchain.toml</code> file, <code>rustup</code>
				automatically installs the exact pinned Rust version the first time you run
				<code>cargo</code>
				inside it.
			</p>

			<h2 id="first-program">Run Lesson 1</h2>
			<p>From the repository root, compile and run Lesson 1 with one command:</p>
			{@render shell([data.first.commands.run, data.first.commands.test])}
			<p>
				If the terminal prints <code>Hello, World!</code> and reports <code>2 passed</code>, you are
				ready. Head straight to
				<a href="/lessons/{data.first.slug}">Lesson 1: {data.first.title}</a>.
			</p>

			<h2 id="exercises">Running exercises</h2>
			<p>
				Exercises live in their own Cargo workspace under <code>exercises/</code> so unfinished
				<code>todo!()</code> starters never break the main lessons. Enter <code>exercises/</code> and
				run any exercise's tests:
			</p>
			{@render shell(['cd exercises', data.first.exerciseCommand])}
		</div>
	</article>

	<aside class="hidden xl:block">
		<nav
			aria-label="On this page"
			class="sticky top-14 max-h-[calc(100vh-3.5rem)] overflow-y-auto py-8 text-sm"
		>
			<p class="font-semibold text-ink">On this page</p>
			<ul class="mt-3 space-y-2 border-l border-line pl-3 text-muted">
				{#each toc as entry (entry.id)}
					<li>
						<a class="block hover:text-ink" href="#{entry.id}">{entry.text}</a>
					</li>
				{/each}
			</ul>
		</nav>
	</aside>
</div>
