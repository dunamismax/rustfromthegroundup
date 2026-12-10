import { defineConfig } from '@playwright/test';

const E2E_PORT = 4174;
const E2E_ORIGIN = `http://127.0.0.1:${E2E_PORT}`;

// End-to-end tests run against the real production server (adapter-node's
// `node build`), not the Vite dev server.
export default defineConfig({
	testMatch: '**/*.e2e.{ts,js}',
	use: { baseURL: E2E_ORIGIN },
	webServer: {
		command: 'pnpm run build && node build',
		url: `${E2E_ORIGIN}/healthz`,
		env: {
			HOST: '127.0.0.1',
			PORT: String(E2E_PORT),
			ORIGIN: E2E_ORIGIN
		},
		reuseExistingServer: !process.env.CI
	}
});
