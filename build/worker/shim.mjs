// Lazy-initialize the wasm worker module on first request.
// This avoids Cloudflare's bundler invoking exports before wasm is ready.
let workerModule = null;
let initPromise = null;

async function getWorker() {
    if (!workerModule) {
        if (!initPromise) {
            initPromise = (async () => {
                workerModule = await import('./cf_worker.js');
                await workerModule.default?.();
            })();
        }
        await initPromise;
    }
    return workerModule;
}

export async function fetch(req, env, ctx) {
    const mod = await getWorker();
    return mod.fetch(req, env, ctx);
}
