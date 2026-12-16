import { __worker_init_state, fetch as workerFetch } from './cf_worker.js';

// Initialize the worker state on module load
__worker_init_state();

// Re-export fetch for Cloudflare Pages Functions
export { workerFetch as fetch };
