// Initialize the wasm module before exposing the fetch handler.
// Cloudflare Pages routes HTTP requests to this fetch export.
import init, { fetch as workerFetch } from './cf_worker.js';

await init();

export { workerFetch as fetch };
