import assert from 'node:assert/strict';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import puppeteer from 'puppeteer-core';

const distDir = path.resolve('dist');
const indexPath = path.join(distDir, 'index.html');

if (!fs.existsSync(indexPath)) {
  console.error(`FAIL: ${indexPath} does not exist. Run trunk build --release and wasm-bindgen first.`);
  process.exit(1);
}

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.wasm': 'application/wasm',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.txt': 'text/plain; charset=utf-8',
};

function startStaticServer() {
  return new Promise((resolve, reject) => {
    const server = http.createServer((req, res) => {
      const urlPath = new URL(req.url ?? '/', 'http://127.0.0.1').pathname;
      const safeRel = path.normalize(urlPath).replace(/^(\.\.[/\\])+/, '');
      let filePath = path.join(distDir, safeRel === '/' ? 'index.html' : safeRel);

      if (!fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
        if (!path.extname(safeRel)) {
          filePath = indexPath;
        } else {
          res.writeHead(404);
          res.end('Not Found');
          return;
        }
      }

      const ext = path.extname(filePath).toLowerCase();
      res.writeHead(200, {
        'Content-Type': MIME_TYPES[ext] ?? 'application/octet-stream',
      });
      fs.createReadStream(filePath).pipe(res);
    });

    server.on('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const addr = server.address();
      resolve({ server, port: addr.port });
    });
  });
}

async function inspectWorldCanvas(page) {
  return page.evaluate(() => {
    const canvas = document.querySelector('canvas#frontier-world-canvas');
    if (!canvas) return { ok: false, reason: 'missing canvas', hasWebgl2Context: false };
    const gl = canvas.getContext('webgl2');
    return {
      ok: canvas.width > 100 && canvas.height > 100 && Boolean(gl),
      width: canvas.width,
      height: canvas.height,
      hasWebgl2Context: Boolean(gl),
      renderer: gl ? gl.getParameter(gl.RENDERER) : null,
    };
  });
}

const chromePath =
  process.env.QA_BROWSER_PATH ??
  'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';

const { server, port } = await startStaticServer();
const baseUrl = `http://127.0.0.1:${port}`;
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
  const requests = [];
  const consoleErrors = [];
  const pageErrors = [];
  const httpErrors = [];

  page.on('request', (req) => requests.push(req.url()));
  page.on('response', (res) => {
    if (res.status() >= 400) {
      httpErrors.push(`${res.status()} ${res.url()}`);
    }
  });
  page.on('console', (msg) => {
    if (msg.type() === 'error') {
      consoleErrors.push(msg.text());
    }
  });
  page.on('pageerror', (err) => pageErrors.push(err.message));

  // 1. Load "/" — must mount Leptos shell without requesting frontier_world_bg.wasm
  await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle0', timeout: 60_000 });
  await page.waitForSelector('[data-testid="frontier-shell"]', { timeout: 30_000 });
  if (process.env.QA_SPIKE_SHOTS === '1') {
    fs.mkdirSync('.100x/shots', { recursive: true });
    await page.screenshot({ path: '.100x/shots/task-0-home.png' });
  }

  const homeWorldRequests = requests.filter((u) => u.includes('frontier_world'));
  assert.equal(
    homeWorldRequests.length,
    0,
    `Expected 0 frontier_world requests on "/", got: ${JSON.stringify(homeWorldRequests)}`
  );
  console.log('PASS / renders without downloading frontier_world_bg.wasm');

  // 2. Navigate to "/world" — must lazily download frontier_world_bg.wasm and initialize WebGL2 canvas
  await page.goto(`${baseUrl}/world`, { waitUntil: 'domcontentloaded', timeout: 60_000 });
  await page.waitForSelector('canvas#frontier-world-canvas', { timeout: 30_000 });
  await page.waitForFunction(
    () => {
      const el = document.querySelector('[data-testid="world-mount-status"]');
      return el && el.getAttribute('data-world-ready') === 'true';
    },
    { timeout: 60_000 }
  );

  const worldWasmRequests = requests.filter((u) => u.includes('frontier_world_bg.wasm'));
  assert.equal(
    worldWasmRequests.length,
    1,
    `Expected 1 lazy frontier_world_bg.wasm request on "/world", got: ${JSON.stringify(worldWasmRequests)}`
  );
  console.log('PASS /world lazily fetched frontier_world_bg.wasm once');

  const canvasCheck = await inspectWorldCanvas(page);
  assert.equal(
    canvasCheck.hasWebgl2Context,
    true,
    `Expected WebGL2 context on "/world", got: ${JSON.stringify(canvasCheck)}`
  );
  assert.ok(canvasCheck.ok, `Canvas failed WebGL2 check: ${JSON.stringify(canvasCheck)}`);
  console.log('PASS /world initialized WebGL2 canvas:', JSON.stringify(canvasCheck));
  if (process.env.QA_SPIKE_SHOTS === '1') {
    await new Promise((r) => setTimeout(r, 400));
    await page.screenshot({ path: '.100x/shots/task-0-world.png' });
  }

  // 3. SPA re-navigation: /world -> / -> /world must re-attach live WebGL2 canvas with zero extra WASM fetch
  await page.click('a[href="/"]');
  await page.waitForSelector('[data-testid="frontier-shell"]', { timeout: 15_000 });
  await page.click('a[href="/world"]');
  await page.waitForSelector('canvas#frontier-world-canvas', { timeout: 15_000 });
  await page.waitForFunction(
    () => {
      const el = document.querySelector('[data-testid="world-mount-status"]');
      return el && el.getAttribute('data-world-ready') === 'true';
    },
    { timeout: 15_000 }
  );

  const reentryCanvasCheck = await inspectWorldCanvas(page);
  assert.equal(
    reentryCanvasCheck.hasWebgl2Context,
    true,
    `Expected live WebGL2 context after /world -> / -> /world re-entry, got: ${JSON.stringify(reentryCanvasCheck)}`
  );
  assert.ok(
    reentryCanvasCheck.ok,
    `Re-entry canvas failed check: ${JSON.stringify(reentryCanvasCheck)}`
  );
  const reentryWasmRequests = requests.filter((u) => u.includes('frontier_world_bg.wasm'));
  assert.equal(
    reentryWasmRequests.length,
    1,
    `Expected still 1 total frontier_world_bg.wasm request after re-entry, got: ${JSON.stringify(reentryWasmRequests)}`
  );
  console.log(
    'PASS SPA re-navigation (/world -> / -> /world) preserved WebGL2 canvas with 0 extra WASM fetches:',
    JSON.stringify(reentryCanvasCheck)
  );

  assert.equal(httpErrors.length, 0, `HTTP errors: ${JSON.stringify(httpErrors)}`);
  assert.equal(pageErrors.length, 0, `Page errors: ${JSON.stringify(pageErrors)}`);
  assert.equal(consoleErrors.length, 0, `Console errors: ${JSON.stringify(consoleErrors)}`);
  console.log('PASS 0 HTTP, page, and console errors');

  // 4. Transient load failure recovery: failed first fetch must reset lock and retry on re-entry
  const retryPage = await browser.newPage();
  const retryPageErrors = [];
  retryPage.on('pageerror', (err) => retryPageErrors.push(err.message));
  await retryPage.setRequestInterception(true);
  let failNextWorldWasm = true;
  retryPage.on('request', (req) => {
    if (failNextWorldWasm && req.url().includes('frontier_world_bg.wasm')) {
      failNextWorldWasm = false;
      req.respond({ status: 503, contentType: 'text/plain', body: 'Simulated transient error' });
      return;
    }
    req.continue();
  });

  await retryPage.goto(`${baseUrl}/world`, { waitUntil: 'domcontentloaded', timeout: 60_000 });
  await retryPage.waitForFunction(
    () => {
      const el = document.querySelector('[data-testid="world-mount-status"]');
      return el && el.textContent && el.textContent.includes('WORLD MOUNT ERROR');
    },
    { timeout: 30_000 }
  );
  const failedStatusReady = await retryPage.$eval('[data-testid="world-mount-status"]', (el) =>
    el.getAttribute('data-world-ready')
  );
  assert.equal(failedStatusReady, 'false', 'Expected data-world-ready to remain false after load error');

  await retryPage.click('a[href="/"]');
  await retryPage.waitForSelector('[data-testid="frontier-shell"]', { timeout: 15_000 });
  await retryPage.click('a[href="/world"]');
  await retryPage.waitForFunction(
    () => {
      const el = document.querySelector('[data-testid="world-mount-status"]');
      return el && el.getAttribute('data-world-ready') === 'true';
    },
    { timeout: 60_000 }
  );
  const recoveredCheck = await inspectWorldCanvas(retryPage);
  assert.equal(
    recoveredCheck.hasWebgl2Context,
    true,
    `Expected WebGL2 recovery after transient failure, got: ${JSON.stringify(recoveredCheck)}`
  );
  assert.equal(retryPageErrors.length, 0, `Retry page errors: ${JSON.stringify(retryPageErrors)}`);
  console.log('PASS transient /world load failure resets lock and recovers on re-entry');
  await retryPage.close();
} finally {
  if (browser) await browser.close();
  server.close();
}
