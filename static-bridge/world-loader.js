let mounted = false;

export async function mountFrontierWorld(canvasId) {
  if (mounted) {
    return;
  }
  mounted = true;

  const worldModule = await import('/world-engine/frontier_world.js');
  await worldModule.default('/world-engine/frontier_world_bg.wasm');

  try {
    worldModule.mount_world(canvasId);
  } catch (err) {
    const message = err && typeof err.message === 'string' ? err.message : String(err);
    // winit on wasm32 throws a sentinel control-flow exception when starting its event loop
    if (!message.includes('Using exceptions for control flow')) {
      mounted = false;
      throw err;
    }
  }
}
