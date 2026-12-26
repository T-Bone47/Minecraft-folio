let persistentCanvas = null;
let worldModule = null;
let worldReady = false;
let mountPromise = null;

function normId(raw) { return String(raw || '').replace(/^#/, ''); }
function syncReadyAndCanvas(rawId) {
  const id = normId(rawId);
  const target = document.getElementById(id);
  if (!target || !persistentCanvas) return false;
  if (target !== persistentCanvas) {
    persistentCanvas.id = id; persistentCanvas.className = target.className; target.replaceWith(persistentCanvas);
  }
  const el = document.querySelector('[data-testid="world-mount-status"]');
  if (el) el.setAttribute('data-world-ready', 'true');
  return true;
}

async function ensureModule() {
  if (worldModule) return worldModule;
  const mod = await import('/world-engine/frontier_world.js');
  const res = await fetch('/world-engine/frontier_world_bg.wasm');
  if (!res.ok) throw new Error(`WASM fetch failed: HTTP ${res.status}`);
  await mod.default(res);
  return (worldModule = mod);
}

function runIgnoringControlFlow(fn) {
  try { fn(); } catch (err) {
    const msg = err && typeof err.message === 'string' ? err.message : String(err);
    if (!msg.includes('Using exceptions for control flow')) throw err;
  }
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
async function startWithMode(rawId, startFn) {
  const id = normId(rawId);
  if (mountPromise) await mountPromise;
  if (worldReady && persistentCanvas) {
    if (!syncReadyAndCanvas(id)) throw new Error(`Canvas #${id} not found`);
    startFn(worldModule, `#${id}`);
    return;
  }
  mountPromise = (async () => {
    try {
      const mod = await ensureModule();
      const target = document.getElementById(id);
      if (!target) throw new Error(`Canvas #${id} not found`);
      persistentCanvas = target;
      runIgnoringControlFlow(() => startFn(mod, `#${id}`));
      worldReady = true;
      syncReadyAndCanvas(id);
    } catch (err) {
      persistentCanvas = null; worldReady = false;
      throw err;
    } finally { mountPromise = null; }
  })();
  return mountPromise;
}

export const mountFrontierWorld = (id) => startWithMode(id, (m, s) => m.start_campus_world(s, null, null));
export const startCampusWorld = (id, q, h) => startWithMode(id, (m, s) => m.start_campus_world(s, q ?? null, h ?? null));
export const startAvatarPreview = (id, h) => startWithMode(id, (m, s) => m.start_avatar_preview(s, h ?? null));
export const dispatchWorldCommand = (c) => worldModule?.dispatch_world_command(typeof c === 'string' ? c : JSON.stringify(c));
export const shutdownFrontierWorld = () => {
  if (!mountPromise && worldModule) { worldModule.shutdown_world(); parkFrontierWorld(); }
};
