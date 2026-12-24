let persistentCanvas = null;
let worldReady = false;
let mountPromise = null;

function markStatusReady() {
  const statusEl = document.querySelector('[data-testid="world-mount-status"]');
  if (statusEl) {
    statusEl.setAttribute('data-world-ready', 'true');
  }
}

function getOrCreateParkingHost() {
  let host = document.getElementById('frontier-world-park');
  if (!host) {
    host = document.createElement('div');
    host.id = 'frontier-world-park';
    host.setAttribute('aria-hidden', 'true');
    host.style.cssText =
      'position:fixed;left:-99999px;top:0;width:960px;height:540px;visibility:hidden;pointer-events:none;overflow:hidden;';
    document.body.appendChild(host);
  }
  return host;
}

export function parkFrontierWorld() {
  if (!persistentCanvas) {
    return;
  }
  const host = getOrCreateParkingHost();
  if (persistentCanvas.parentElement !== host) {
    host.appendChild(persistentCanvas);
  }
}

window.__frontierParkWorldCanvas = parkFrontierWorld;

function attachPersistentCanvas(canvasId) {
  const targetCanvas = document.getElementById(canvasId);
  if (!targetCanvas || !persistentCanvas) {
    return false;
  }
  if (targetCanvas !== persistentCanvas) {
    persistentCanvas.id = canvasId;
    persistentCanvas.className = targetCanvas.className;
    targetCanvas.replaceWith(persistentCanvas);
  }
  return true;
}

export async function mountFrontierWorld(canvasId) {
  if (worldReady && persistentCanvas) {
    if (!attachPersistentCanvas(canvasId)) {
      throw new Error(`Canvas #${canvasId} not found for world re-attachment`);
    }
    markStatusReady();
    return;
  }

  if (mountPromise) {
    await mountPromise;
    if (worldReady && persistentCanvas) {
      attachPersistentCanvas(canvasId);
      markStatusReady();
    }
    return;
  }

  mountPromise = (async () => {
    try {
      const worldModule = await import('/world-engine/frontier_world.js');
      const wasmResponse = await fetch('/world-engine/frontier_world_bg.wasm');
      if (!wasmResponse.ok) {
        throw new Error(
          `Failed to fetch frontier_world_bg.wasm: HTTP ${wasmResponse.status}`
        );
      }
      await worldModule.default(wasmResponse);

      const targetCanvas = document.getElementById(canvasId);
      if (!targetCanvas) {
        throw new Error(`Canvas #${canvasId} not found after WASM initialization`);
      }
      persistentCanvas = targetCanvas;

      try {
        worldModule.mount_world(canvasId);
      } catch (err) {
        const message = err && typeof err.message === 'string' ? err.message : String(err);
        // winit on wasm32 throws a sentinel control-flow exception when starting its event loop
        if (!message.includes('Using exceptions for control flow')) {
          throw err;
        }
      }

      worldReady = true;
      markStatusReady();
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
