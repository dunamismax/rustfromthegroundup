# rustfromthegroundup.com

The SvelteKit website for **Rust From The Ground Up**, adapted from the sister
course [C From The Ground Up](https://cfromthegroundup.com).

All course content stays in the repository root (`src/SUMMARY.md`,
`src/chapters/*.md`, `lessons/`, `exercises/`, `solutions/`, `quizzes/`,
`src/glossary.md`). This app reads it directly at build time and prerenders all
64 lesson pages, Open Graph PNGs, search index, and downloadable `.zip`
archives.

## Commands

Run from `site/` (requires Node `26.13.1` and pnpm `12.18.0`):

```sh
pnpm install --frozen-lockfile
pnpm run dev          # local dev server (reloads chapter/lesson edits on refresh)
pnpm run check        # svelte-kit sync + svelte-check
pnpm run lint         # prettier --check + eslint
pnpm test             # Vitest unit + content pipeline tests
pnpm run build        # production adapter-node build (prerenders all 64 lessons)
pnpm run test:e2e     # Playwright E2E + axe-core WCAG 2.2 AA + CSP tests against `node build`
```

From the repository root, `cargo xtask site-verify` runs `install`, `check`,
`lint`, `test`, and `build` in order, and `cargo xtask verify` runs it as step
10 of the full course verification gate.
