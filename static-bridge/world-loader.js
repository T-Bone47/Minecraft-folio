let persistentCanvas = null;
let worldReady = false;
let mountPromise = null;

function syncReadyAndCanvas(canvasId) {
  const target = document.getElementById(canvasId);
  if (!target || !persistentCanvas) return false;
  if (target !== persistentCanvas) {
    persistentCanvas.id = canvasId;
    persistentCanvas.className = target.className;
    target.replaceWith(persistentCanvas);
  }
  const statusEl = document.querySelector('[data-testid="world-mount-status"]');
  if (statusEl) statusEl.setAttribute('data-world-ready', 'true');
  return true;
}

export function parkFrontierWorld() {
  if (!persistentCanvas) return;
  let host = document.getElementById('frontier-world-park');
  if (!host) {
    host = document.createElement('div');
    host.id = 'frontier-world-park';
    host.setAttribute('aria-hidden', 'true');
    host.style.cssText = 'position:fixed;left:-99999px;top:0;width:960px;height:540px;visibility:hidden;pointer-events:none;overflow:hidden;';
    document.body.appendChild(host);
  }
  if (persistentCanvas.parentElement !== host) host.appendChild(persistentCanvas);
}

window.__frontierParkWorldCanvas = parkFrontierWorld;

export async function mountFrontierWorld(canvasId) {
  if (worldReady && persistentCanvas) {
    if (!syncReadyAndCanvas(canvasId)) throw new Error(`Canvas #${canvasId} not found`);
    return;
  }
  if (mountPromise) {
    await mountPromise;
    if (worldReady) syncReadyAndCanvas(canvasId);
    return;
  }

  mountPromise = (async () => {
    try {
      const worldModule = await import('/world-engine/frontier_world.js');
      const wasmResponse = await fetch('/world-engine/frontier_world_bg.wasm');
      if (!wasmResponse.ok) throw new Error(`WASM fetch failed: HTTP ${wasmResponse.status}`);
      await worldModule.default(wasmResponse);

      const target = document.getElementById(canvasId);
      if (!target) throw new Error(`Canvas #${canvasId} not found`);
      persistentCanvas = target;

      try {
        worldModule.mount_world(canvasId);
      } catch (err) {
        const msg = err && typeof err.message === 'string' ? err.message : String(err);
        if (!msg.includes('Using exceptions for control flow')) throw err;
      }
      worldReady = true;
      syncReadyAndCanvas(canvasId);
    } catch (err) {
      persistentCanvas = null;
      worldReady = false;
      throw err;
    } finally {
      mountPromise = null;
    }
  })();

  return mountPromise;
}
