// Initialize the wasm module on load, then expose the fetch handler
// for Cloudflare Pages to route HTTP requests to.
import init, { fetch as workerFetch } from './cf_worker.js';

// Start wasm initialization immediately when the module loads
void init().catch(() => {});

export { workerFetch as fetch };
