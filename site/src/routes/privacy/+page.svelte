<script lang="ts">
	import PageMeta from '#lib/components/PageMeta.svelte';
	import { GITHUB_URL } from '#lib/site.js';
</script>

<PageMeta
	title="Privacy"
	description="What Rust From The Ground Up stores about you: browser-only progress, no accounts, no ads, and no third-party trackers."
/>

<div class="mx-auto max-w-prose px-4 py-12 sm:px-6">
	<h1 class="text-title font-bold">Privacy</h1>
	<div class="prose mt-8">
		<p>
			Rust From The Ground Up has no accounts, no ads, no analytics, and no trackers, and it never
			sells or shares your data.
		</p>

		<h2 id="in-your-browser">Stored in your browser only</h2>
		<p>
			Nothing about your learning progress is stored on our server. Your browser keeps, on this
			device only (in <code>localStorage</code>):
		</p>
		<ul>
			<li>Your chosen light or dark theme (<code>theme</code>).</li>
			<li>Your preferred operating system tab in the setup guide (<code>rftgu-setup-os</code>).</li>
			<li>
				Which lessons you have marked complete and which lesson you viewed last (<code>
					rftgu-progress
				</code>).
			</li>
		</ul>
		<p>
			Clearing this site's data in your browser removes all of it immediately. If you want to move
			your progress to another browser or device, use the export/import code on the
			<a href="/lessons">lessons page</a> — the code is generated and decoded entirely inside your browser.
		</p>

		<h2 id="rust-playground">Rust Playground</h2>
		<p>
			Clicking <strong>Run in the Playground</strong> on a standard-library lesson sends that
			lesson's public source code from your browser to the official
			<a href="https://play.rust-lang.org">Rust Playground</a> (<code>play.rust-lang.org</code>) to
			open it in a new tab. Nothing is sent unless you click that button.
		</p>

		<h2 id="server-logs">Server logs</h2>
		<p>
			Our web server keeps standard access logs (IP address, requested URL, and timestamp) briefly
			to keep the site running and diagnose errors.
		</p>

		<h2 id="contact">Questions</h2>
		<p>
			Open an issue in the <a href="{GITHUB_URL}/issues">GitHub repository</a>. This policy changes
			only with the site's source code, so its history is public there too.
		</p>
	</div>
</div>
