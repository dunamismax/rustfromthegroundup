import { defineEnvVars } from '@sveltejs/kit/env';

// No server-side secrets or database are required at 1.0 (Q-5: browser-only
// progress with export/import codes). Keep defineEnvVars here so future
// server configuration follows SvelteKit 3's validated env contract.
export const variables = defineEnvVars({});
