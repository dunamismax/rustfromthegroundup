import type { Handle } from '@sveltejs/kit/hooks';

// Prerendered pages never reach this hook in production (adapter-node serves
// them as static files). Dynamic routes (such as /healthz) pass through here.
export const handle: Handle = ({ event, resolve }) => resolve(event);
