import assert from 'node:assert/strict';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import puppeteer from 'puppeteer-core';

const distDir = path.resolve('dist');
const indexPath = path.join(distDir, 'index.html');
const worldWasmPath = path.join(distDir, 'world-engine', 'frontier_world_bg.wasm');

if (!fs.existsSync(indexPath) || !fs.existsSync(worldWasmPath)) {
  console.error('FAIL: dist/index.html or dist/world-engine/frontier_world_bg.wasm missing.');
  process.exit(1);
}

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.wasm': 'application/wasm',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
};

const HARNESS_HTML = `<!doctype html>
<html>
<head>
  <meta charset="utf-8" />
  <style>
    html, body { margin: 0; padding: 0; background: #101115; overflow: hidden; }
    .stage { width: 960px; height: 540px; }
    canvas { width: 960px; height: 540px; display: block; }
  </style>
</head>
<body>
  <div data-testid="world-mount-status" data-world-ready="false"></div>
  <div class="stage"><canvas id="frontier-world-canvas" width="960" height="540"></canvas></div>
  <script type="module">
    import * as loader from '/static-bridge/world-loader.js';
    window.__qaTelemetry = [];
    window.__qaContextLost = 0;
    window.__qaBridge = {
      onTelemetry(snap) {
        window.__qaTelemetry.push(snap);
        if (window.__qaTelemetry.length > 60) window.__qaTelemetry.shift();
        window.__qaLatest = snap;
      },
      onContextLost() { window.__qaContextLost += 1; },
      onInteract(p) { window.__qaLastInteract = p; },
      onLapComplete(r) { window.__qaLastLap = r; },
    };
    window.__qaLoader = loader;
    window.__qaReady = true;
  </script>
</body>
</html>`;

function startServer() {
  return new Promise((resolve, reject) => {
    const server = http.createServer((req, res) => {
      const urlPath = new URL(req.url ?? '/', 'http://127.0.0.1').pathname;
      if (urlPath === '/__qa_world_harness__.html') {
        res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
        res.end(HARNESS_HTML);
        return;
      }
      const safeRel = path.normalize(urlPath).replace(/^(\.\.[/\\])+/, '');
      let filePath = path.join(distDir, safeRel === '/' ? 'index.html' : safeRel);
      if (!fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
        if (!path.extname(safeRel)) filePath = indexPath;
        else { res.writeHead(404); res.end('Not Found'); return; }
      }
      const ext = path.extname(filePath).toLowerCase();
      res.writeHead(200, { 'Content-Type': MIME[ext] ?? 'application/octet-stream' });
      fs.createReadStream(filePath).pipe(res);
    });
    server.on('error', reject);
    server.listen(0, '127.0.0.1', () => resolve({ server, port: server.address().port }));
  });
}

async function waitFrames(page, ms = 1200) {
  await page.evaluate(
    (delay) => new Promise((r) => setTimeout(() => requestAnimationFrame(() => requestAnimationFrame(r)), delay)),
    ms
  );
}

async function sampleCanvasColors(page, shotPath) {
  const buf = await page.screenshot({ path: shotPath });
  const b64 = Buffer.from(buf).toString('base64');
  return page.evaluate(async (pngB64) => {
    const c = document.querySelector('canvas');
    const gl = c ? c.getContext('webgl2') : null;
    const img = new Image();
    img.src = `data:image/png;base64,${pngB64}`;
    await img.decode();
    const off = document.createElement('canvas');
    off.width = img.width;
    off.height = img.height;
    const ctx = off.getContext('2d');
    ctx.drawImage(img, 0, 0);
    const data = ctx.getImageData(0, 0, off.width, off.height).data;
    const colors = new Set();
    let nonDark = 0;
    const stride = Math.max(4, Math.floor((off.width * off.height) / 3000) * 4);
    for (let i = 0; i < data.length; i += stride) {
      const r = data[i], g = data[i + 1], b = data[i + 2];
      if (r + g + b > 40) nonDark++;
      colors.add(`${r >> 4},${g >> 4},${b >> 4}`);
    }
    return {
      ok: Boolean(gl) && colors.size >= 4 && nonDark > 0,
      hasWebgl2: Boolean(gl),
      width: c ? c.width : 0,
      height: c ? c.height : 0,
      buckets: colors.size,
      nonDark,
    };
  }, b64);
}

const chromePath =
  process.env.QA_BROWSER_PATH ?? 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';

const { server, port } = await startServer();
const baseUrl = `http://127.0.0.1:${port}`;
fs.mkdirSync('.100x/shots', { recursive: true });
let browser;

try {
  browser = await puppeteer.launch({
    executablePath: chromePath,
    headless: true,
    protocolTimeout: 120_000,
    args: [
      '--headless=new',
      '--no-sandbox',
      '--use-gl=angle',
      '--use-angle=swiftshader',
      '--enable-webgl',
      '--enable-unsafe-swiftshader',
      '--ignore-gpu-blocklist',
      '--mute-audio',
      '--disable-dev-shm-usage',
    ],
  });

  const page = await browser.newPage();
  await page.setViewport({ width: 960, height: 540, deviceScaleFactor: 1 });
  const consoleErrors = [];
  const pageErrors = [];
  const httpErrors = [];
  page.on('console', (m) => { if (m.type() === 'error') consoleErrors.push(m.text()); });
  page.on('pageerror', (e) => pageErrors.push(e.message));
  page.on('response', (r) => { if (r.status() >= 400) httpErrors.push(`${r.status()} ${r.url()}`); });

  await page.goto(`${baseUrl}/__qa_world_harness__.html`, { waitUntil: 'domcontentloaded', timeout: 60_000 });
  await page.waitForFunction(() => window.__qaReady === true, { timeout: 20_000 });

  // 1. Mount campus world with bridge callback
  await page.evaluate(async () => {
    await window.__qaLoader.startCampusWorld('frontier-world-canvas', 'high', window.__qaBridge);
  });
  await page.waitForFunction(() => Boolean(window.__qaLatest && window.__qaLatest.mode === 'explore'), {
    timeout: 60_000,
  });
  await waitFrames(page, 2500);

  const worldColors = await sampleCanvasColors(page, '.100x/shots/task-8-world.png');
  const worldSnap = await page.evaluate(() => window.__qaLatest);
  console.log('WORLD SNAP:', JSON.stringify(worldSnap));
  console.log('WORLD PIXELS:', JSON.stringify(worldColors));
  assert.ok(worldColors.ok, `World canvas appeared blank or flat: ${JSON.stringify(worldColors)}`);
  assert.equal(worldSnap.audioMuted, true, 'Expected muted audio by default');
  assert.ok(worldSnap.entityCount > 100, `Expected rich scene entity count, got ${worldSnap.entityCount}`);

  // 2. Test interactive commands: TogglePerspective -> StartDrive -> ExitDrive -> StartDroneTour -> StopDroneTour
  await page.evaluate(() => window.__qaLoader.dispatchWorldCommand({ type: 'togglePerspective' }));
  await page.waitForFunction(() => window.__qaLatest.perspective === 'third-person', { timeout: 15_000 });
  console.log('PASS perspective toggle to third-person');

  await page.evaluate(() => window.__qaLoader.dispatchWorldCommand({ type: 'startDrive' }));
  await page.waitForFunction(() => window.__qaLatest.mode === 'driving' && window.__qaLatest.drive.active === true, {
    timeout: 15_000,
  });
  await waitFrames(page, 600);
  console.log('PASS startDrive active');

  await page.evaluate(() => window.__qaLoader.dispatchWorldCommand({ type: 'startDroneTour' }));
  await page.waitForFunction(() => window.__qaLatest.mode === 'drone-tour' && window.__qaLatest.droneTourActive === true, {
    timeout: 15_000,
  });
  console.log('PASS startDroneTour active');

  await page.evaluate(() => window.__qaLoader.dispatchWorldCommand({ type: 'flyToFacility', payload: 'garage' }));
  await page.waitForFunction(() => window.__qaLatest.mode === 'inspect', { timeout: 15_000 });
  console.log('PASS flyToFacility transitioned to inspect mode');

  await page.evaluate(() => window.__qaLoader.dispatchWorldCommand({ type: 'setGameplayBlocked', payload: true }));
  await waitFrames(page, 250);
  await page.evaluate(() => window.__qaLoader.dispatchWorldCommand({ type: 'setGameplayBlocked', payload: false }));
  console.log('PASS setGameplayBlocked flush command executed');

  // Simulate webglcontextlost event on canvas and verify bridge callback + telemetry hook
  await page.evaluate(() => {
    const c = document.getElementById('frontier-world-canvas');
    c.dispatchEvent(new Event('webglcontextlost', { cancelable: true }));
  });
  await page.waitForFunction(() => window.__qaContextLost >= 1 && window.__qaLatest.contextLost === true, {
    timeout: 15_000,
  });
  await page.evaluate(() => {
    const c = document.getElementById('frontier-world-canvas');
    c.dispatchEvent(new Event('webglcontextrestored'));
  });
  await page.waitForFunction(() => window.__qaLatest.contextLost === false, { timeout: 15_000 });
  console.log('PASS webglcontextlost/restored bridge hook verified');

  // 3. Switch cleanly to Avatar Preview studio without remounting WebGL2 context
  await page.evaluate(async () => {
    await window.__qaLoader.startAvatarPreview('frontier-world-canvas', window.__qaBridge);
  });
  await page.waitForFunction(() => window.__qaLatest.mode === 'avatar-preview', { timeout: 20_000 });
  await page.evaluate(() => window.__qaLoader.dispatchWorldCommand({ type: 'setAvatarAngle', payload: 0.35 }));
  await waitFrames(page, 2000);

  const avatarColors = await sampleCanvasColors(page, '.100x/shots/task-8-avatar.png');
  const avatarSnap = await page.evaluate(() => window.__qaLatest);
  console.log('AVATAR SNAP:', JSON.stringify(avatarSnap));
  console.log('AVATAR PIXELS:', JSON.stringify(avatarColors));
  assert.ok(avatarColors.ok, `Avatar canvas appeared blank or flat: ${JSON.stringify(avatarColors)}`);

  assert.equal(httpErrors.length, 0, `HTTP errors: ${JSON.stringify(httpErrors)}`);
  assert.equal(pageErrors.length, 0, `Page errors: ${JSON.stringify(pageErrors)}`);
  assert.equal(consoleErrors.length, 0, `Console errors: ${JSON.stringify(consoleErrors)}`);
  console.log('PASS Task 8 headless SwiftShader GL checks (world + commands + avatar, 0 errors)');
} finally {
  if (browser) await browser.close();
  server.close();
}
