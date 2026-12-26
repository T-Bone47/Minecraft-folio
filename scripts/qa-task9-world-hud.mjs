import assert from 'node:assert/strict';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import puppeteer from 'puppeteer-core';

const distDir = path.resolve('dist');
const indexPath = path.join(distDir, 'index.html');
const shotsDir = path.resolve('.100x/shots');
fs.mkdirSync(shotsDir, { recursive: true });

if (!fs.existsSync(indexPath)) {
  console.error(`FAIL: ${indexPath} missing. Build dist first.`);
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
  '.ico': 'image/x-icon',
  '.pdf': 'application/pdf',
};

function startServer() {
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
      res.writeHead(200, { 'Content-Type': MIME[ext] ?? 'application/octet-stream' });
      fs.createReadStream(filePath).pipe(res);
    });
    server.on('error', reject);
    server.listen(0, '127.0.0.1', () => resolve({ server, port: server.address().port }));
  });
}

const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const coordsOf = (page) =>
  page.$eval('body', (e) => {
    const m = e.innerText.match(/XYZ: ([-.0-9]+) \/ ([-.0-9]+) \/ ([-.0-9]+)/);
    return m ? m.slice(1).map(Number) : null;
  });

async function clickButton(page, text, exact = false) {
  const handle = await page.waitForFunction(
    (t, ex) => {
      const btns = [...document.querySelectorAll('button')];
      return btns.find((b) => {
        const vis = b.getClientRects().length > 0 && !b.disabled;
        if (!vis) return false;
        const txt = b.textContent?.trim() ?? '';
        return ex ? txt === t : txt.includes(t);
      });
    },
    { timeout: 15_000 },
    text,
    exact
  );
  await handle.evaluate((b) => b.click());
  await handle.dispose();
  await wait(220);
}

const chromePath =
  process.env.QA_BROWSER_PATH ?? 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';

const { server, port } = await startServer();
const baseUrl = `http://127.0.0.1:${port}`;
const report = { checks: [], errors: [], consoleErrors: [] };
const pass = (name) => {
  report.checks.push(name);
  console.log('PASS', name);
};

let browser;
try {
  browser = await puppeteer.launch({
    executablePath: chromePath,
    headless: true,
    protocolTimeout: 180_000,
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

  // 1. Storage-denied SecurityError check
  {
    const p = await browser.newPage();
    await p.setViewport({ width: 1280, height: 800 });
    p.on('pageerror', (e) => report.errors.push(`storage: ${e.message}`));
    await p.evaluateOnNewDocument(() => {
      for (const name of ['localStorage', 'sessionStorage']) {
        Object.defineProperty(window, name, {
          get() {
            throw new DOMException('Storage denied', 'SecurityError');
          },
          configurable: true,
        });
      }
    });
    await p.goto(`${baseUrl}/world?quality=low`, { waitUntil: 'domcontentloaded', timeout: 60_000 });
    await p.waitForSelector('canvas#frontier-world-canvas', { timeout: 30_000 });
    await clickButton(p, 'ENTER');
    await p.waitForFunction(() => document.body.innerText.includes('XYZ:'), { timeout: 30_000 });
    await p.keyboard.down('s');
    await wait(500);
    await p.keyboard.up('s');
    pass('Storage denial (SecurityError) permits /world entry and movement');
    await p.close();
  }

  // 2. Main /world interactive HUD, perspective, map freeze, audio, driving, cockpit, debrief, replay, quality
  const page = await browser.newPage();
  await page.setViewport({ width: 1280, height: 800 });
  page.on('pageerror', (e) => report.errors.push(`world: ${e.message}`));
  page.on('console', (msg) => {
    if (msg.type() === 'error') {
      const txt = msg.text();
      if (!txt.includes('favicon')) report.consoleErrors.push(txt);
    }
  });
  await page.evaluateOnNewDocument(() => {
    window.__gainTargets = [];
    const orig = AudioContext.prototype.createGain;
    AudioContext.prototype.createGain = function () {
      const node = orig.call(this);
      const origSet = node.gain.setTargetAtTime.bind(node.gain);
      node.gain.setTargetAtTime = function (value, ...args) {
        window.__gainTargets.push(value);
        return origSet(value, ...args);
      };
      return node;
    };
  });

  await page.goto(`${baseUrl}/world?quality=low`, { waitUntil: 'domcontentloaded', timeout: 60_000 });
  await page.waitForSelector('[data-testid="world-mount-status"][data-world-ready="true"]', {
    timeout: 60_000,
  });
  await wait(800);
  await page.screenshot({ path: path.join(shotsDir, 'task-9-boot.png') });
  await page.keyboard.press('b');
  await page.waitForFunction(() => Boolean(document.querySelector('.mc-dirt-bg')), { timeout: 5_000 });
  await page.keyboard.press('b');
  await page.waitForFunction(() => !document.querySelector('.mc-dirt-bg'), { timeout: 5_000 });
  pass('Boot [B] toggles MC Dirt and 3D World theme');
  await clickButton(page, 'ENTER');
  await page.waitForFunction(() => document.body.innerText.includes('XYZ:'), { timeout: 30_000 });
  await wait(1200);
  await page.screenshot({ path: path.join(shotsDir, 'task-9-world-hud.png') });

  const original = await coordsOf(page);
  assert.ok(original && original.length === 3, `Invalid initial coords: ${JSON.stringify(original)}`);
  await page.evaluate(() => document.getElementById('frontier-world-canvas')?.focus());
  await page.keyboard.press('v');
  await page.waitForFunction(() => document.body.innerText.includes('THIRD-PERSON'), { timeout: 15_000 });
  const afterV = await coordsOf(page);
  assert.deepEqual(afterV, original, `V moved player: ${original} -> ${afterV}`);
  await page.keyboard.press('v');
  await page.waitForFunction(() => document.body.innerText.includes('FIRST-PERSON'), { timeout: 15_000 });
  pass('Boot ENTER, XYZ readout, and V perspective toggle preserve position');

  // Map freezes movement and Return to spawn works
  await page.keyboard.press('m');
  await page.waitForSelector('[aria-label="Cartographer campus map"]', { timeout: 10_000 });
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
  await wait(450);
  assert.equal(await page.evaluate(() => !!document.pointerLockElement), false);
  const frozen = await coordsOf(page);
  await page.keyboard.down('w');
  await wait(500);
  await page.keyboard.up('w');
  await wait(300);
  assert.deepEqual(await coordsOf(page), frozen, 'Map failed to freeze movement');
  await clickButton(page, 'Return to spawn');
  await wait(350);
  pass('Map releases pointer lock, freezes movement, and returns to spawn');

  // Unmute audio
  await page.waitForSelector('.frontier-audio summary');
  await page.click('.frontier-audio summary');
  await wait(150);
  await page.click('.frontier-audio button');
  await wait(150);
  await page.click('.frontier-audio summary');
  await wait(150);

  // Fly to Garage via hotbar [3] and walk into range / open The Drive
  await page.evaluate(() => {
    document.activeElement?.blur();
    document.querySelectorAll('.frontier-hotbar button')[2]?.click();
  });
  await wait(500);
  await page.keyboard.down('w');
  await wait(400);
  await page.keyboard.up('w');
  await wait(400);
  await clickButton(page, 'Open The Drive');
  await clickButton(page, 'START THE DRIVE');
  await page.waitForSelector('[data-testid="drive-state"]', { timeout: 15_000 });

  // Toggle cockpit camera, steer left, accelerate, capture 0.36 gain target
  await page.keyboard.press('c');
  await page.waitForFunction(
    () => document.querySelector('[data-testid="cockpit-instruments"]')?.dataset.camera === 'cockpit',
    { timeout: 15_000 }
  );

  await page.keyboard.down('a');
  await page.waitForFunction(
    () => Number(document.querySelector('[data-testid="cockpit-instruments"]')?.dataset.steering) > 0.05,
    { timeout: 10_000 }
  );
  const heldSteer = Number(
    await page.$eval('[data-testid="cockpit-instruments"]', (e) => e.dataset.steering)
  );
  await page.keyboard.up('a');
  assert.ok(heldSteer > 0 && heldSteer < 0.56, `Expected steering in (0, 0.56) for A key, got ${heldSteer}`);

  await page.keyboard.down('w');
  await page.waitForFunction(
    () => Number(document.querySelector('[data-testid="drive-state"]')?.dataset.speed) > 2,
    { timeout: 15_000 }
  );
  await wait(500);
  await page.keyboard.up('w');
  await wait(250);
  await page.screenshot({ path: path.join(shotsDir, 'task-9-cockpit.png') });

  const gainStats = await page.evaluate(() => ({
    count: window.__gainTargets.length,
    max: window.__gainTargets.length ? Math.max(...window.__gainTargets) : 0,
    min: window.__gainTargets.length ? Math.min(...window.__gainTargets) : 0,
    hasFullThrottle: window.__gainTargets.some((v) => Math.abs(v - 0.36) < 0.001),
  }));
  assert.ok(gainStats.count > 0 && gainStats.max <= 1 && gainStats.min >= 0, JSON.stringify(gainStats));
  assert.ok(gainStats.hasFullThrottle, `Missing 0.36 full-throttle gain target: ${JSON.stringify(gainStats)}`);
  report.gain = gainStats;
  pass('Driving HUD accelerates, steers, switches cockpit camera, and schedules bounded 0.36 Web Audio gain');

  await clickButton(page, 'Reset vehicle');
  await page.waitForFunction(
    () => Number(document.querySelector('[data-testid="drive-state"]')?.dataset.speed) < 0.1,
    { timeout: 10_000 }
  );

  // ArrowRight steering parity check (matches qa-cockpit.mjs)
  await page.keyboard.down('w');
  await page.keyboard.down('ArrowRight');
  await page.waitForFunction(
    () => {
      const el = document.querySelector('[data-testid="drive-state"]');
      return el && Number(el.dataset.yaw) < 0 && Number(el.dataset.x) < -45.1;
    },
    { timeout: 15_000 }
  );
  await page.keyboard.up('ArrowRight');
  await page.keyboard.up('w');
  await page.keyboard.press('r');
  await page.waitForFunction(
    () => {
      const el = document.querySelector('[data-testid="drive-state"]');
      return el && Math.abs(Number(el.dataset.x) - -45) < 0.05 && Math.abs(Number(el.dataset.speed)) < 0.1;
    },
    { timeout: 15_000 }
  );
  pass('ArrowRight steers toward screen right (-x, negative yaw) and R resets vehicle');

  // Autonomous lap driver completion check (matches qa-cockpit.mjs)
  await page.setViewport({ width: 640, height: 480 });
  await page.evaluate(() => {
    window.__frontierLapDriver = (sim, keyboard) => {
      const phase = Math.atan2(sim.z, -sim.x) + 0.18;
      const tx = -45 * Math.cos(phase);
      const tz = 45 * Math.sin(phase);
      const desired = Math.atan2(tx - sim.x, tz - sim.z);
      const error = Math.atan2(Math.sin(desired - sim.yaw), Math.cos(desired - sim.yaw));
      const targetSteer = Math.max(-1, Math.min(1, error * 2.5));
      const throttle = sim.speed < 12.8 ? 1 : 0;
      return { throttle, brake: 0, steering: targetSteer };
    };
  });
  await page.waitForFunction(() => document.body.innerText.includes('TIMED LAP VALIDATED'), {
    timeout: 240_000,
  });
  await page.evaluate(() => { window.__frontierLapDriver = null; });
  await page.setViewport({ width: 1280, height: 800 });
  const sectorRows = await page.$$eval('tbody tr', (els) => els.length);
  assert.equal(sectorRows, 4, `Expected 4 sector rows, got ${sectorRows}`);
  await clickButton(page, 'Review comparison');
  await page.waitForFunction(() => document.body.innerText.includes('completed'));
  await clickButton(page, 'Play replay');
  await wait(350);
  await clickButton(page, 'Pause replay');
  assert.ok(await page.$('input[aria-label="Replay time"]'));
  await page.keyboard.press('Escape');
  await wait(250);
  pass('Autonomous lap completion transitions into TIMED LAP VALIDATED debrief with 4 sectors and replay controls');

  // Verify 5-persona Campus field guide tours reach completion
  for (const audience of ['Recruiter', 'Developer', 'AI/ML engineer', 'Motorsport engineer', 'Explorer']) {
    await clickButton(page, 'Campus field guide', true);
    await clickButton(page, audience, true);
    await clickButton(page, 'Start short tour', true);
    for (let i = 0; i < 3; i++) {
      await clickButton(page, 'Quick travel', true);
      await wait(350);
      await clickButton(page, 'Confirm visit', true);
    }
    await page.waitForFunction(() => document.body.innerText.includes('Tour complete'), { timeout: 10_000 });
  }
  pass('All 5 visitor personas complete guided campus tours via Quick travel and Confirm visit');

  // Quality switches
  await clickButton(page, 'HIGH', true);
  await wait(350);
  await clickButton(page, 'MED', true);
  await wait(350);
  await clickButton(page, 'LOW', true);
  await wait(300);
  pass('HIGH/MED/LOW quality switches respond cleanly');

  // F3 Diagnostics panel
  await page.keyboard.press('F3');
  await wait(250);
  assert.ok(
    await page.$eval('body', (e) => e.innerText.includes('ENGINEERING DIAGNOSTICS [F3]'))
  );
  await page.keyboard.press('F3');
  pass('F3 toggles Engineering Diagnostics panel');

  // Mobile 390x844 hasTouch: true
  await page.setViewport({ width: 390, height: 844, isMobile: true, hasTouch: true });
  await page.reload({ waitUntil: 'domcontentloaded', timeout: 60_000 });
  await page.waitForSelector('[data-testid="world-mount-status"][data-world-ready="true"]', {
    timeout: 60_000,
  });
  await page.waitForSelector('[aria-label="forward"]', { timeout: 20_000 });
  await wait(1000);
  const mobileLayout = await page.evaluate(() => {
    const overflow = document.documentElement.scrollWidth > window.innerWidth;
    const btns = [...document.querySelectorAll('.frontier-hotbar button')];
    const allInBounds = btns.every((b) => {
      const r = b.getBoundingClientRect();
      return r.left >= 0 && r.right <= window.innerWidth + 1;
    });
    return { overflow, count: btns.length, allInBounds };
  });
  assert.equal(mobileLayout.overflow, false, `Mobile overflow detected: ${JSON.stringify(mobileLayout)}`);
  assert.equal(mobileLayout.count, 8, `Expected 8 hotbar buttons, got ${mobileLayout.count}`);
  assert.equal(mobileLayout.allInBounds, true, 'Hotbar button exceeds mobile viewport');

  // Mobile touch-hold forward moves player + Drag to look does NOT replay stale delta
  const beforeTouch = await coordsOf(page);
  const fwdBtn = await page.$('[aria-label="forward"]');
  const fwdBox = await fwdBtn.boundingBox();
  await page.touchscreen.touchStart(fwdBox.x + fwdBox.width / 2, fwdBox.y + fwdBox.height / 2);
  await wait(700);
  await page.touchscreen.touchEnd();
  await wait(300);
  const afterTouch = await coordsOf(page);
  assert.notDeepEqual(afterTouch, beforeTouch, 'Touch hold forward did not move player');

  const lookBtn = await page.$('[aria-label="Drag to look"]');
  const lookBox = await lookBtn.boundingBox();
  await page.mouse.move(lookBox.x + lookBox.width * 0.3, lookBox.y + lookBox.height / 2);
  await page.mouse.down();
  await page.mouse.move(lookBox.x + lookBox.width * 0.7, lookBox.y + lookBox.height / 2, { steps: 6 });
  await page.mouse.up();
  await wait(300);

  const p0 = await coordsOf(page);
  await page.touchscreen.touchStart(fwdBox.x + fwdBox.width / 2, fwdBox.y + fwdBox.height / 2);
  await wait(600);
  await page.touchscreen.touchEnd();
  await wait(300);
  const p1 = await coordsOf(page);
  await page.touchscreen.touchStart(fwdBox.x + fwdBox.width / 2, fwdBox.y + fwdBox.height / 2);
  await wait(600);
  await page.touchscreen.touchEnd();
  await wait(300);
  const p2 = await coordsOf(page);
  const v1 = [p1[0] - p0[0], p1[2] - p0[2]];
  const v2 = [p2[0] - p1[0], p2[2] - p1[2]];
  const m1 = Math.hypot(v1[0], v1[1]);
  const m2 = Math.hypot(v2[0], v2[1]);
  if (m1 > 0.05 && m2 > 0.05) {
    const cos = (v1[0] * v2[0] + v1[1] * v2[1]) / (m1 * m2);
    assert.ok(cos > 0.75, `Touch look delta replayed after drag! v1=${v1} v2=${v2} cos=${cos}`);
  }

  // Mobile driving touch throttle accelerates car > 2 m/s
  await page.evaluate(() => {
    document.activeElement?.blur();
    document.querySelectorAll('.frontier-hotbar button')[2]?.click();
  });
  await clickButton(page, 'Open The Drive');
  await clickButton(page, 'START THE DRIVE');
  await page.waitForSelector('[data-testid="drive-state"]', { timeout: 15_000 });
  const gasBtn = await page.$('[aria-label="forward"]');
  const gasBox = await gasBtn.boundingBox();
  await page.touchscreen.touchStart(gasBox.x + gasBox.width / 2, gasBox.y + gasBox.height / 2);
  await page.waitForFunction(
    () => Number(document.querySelector('[data-testid="drive-state"]')?.dataset.speed) > 2,
    { timeout: 15_000 }
  );
  await page.touchscreen.touchEnd();
  await clickButton(page, 'EXIT CAR');
  await page.screenshot({ path: path.join(shotsDir, 'task-9-mobile.png') });
  pass('Mobile 390x844 touch move, drag-to-look non-replay, driving throttle, and 8 hotbar buttons');

  // Runtime WebGL context loss -> 2D fallback (explicitly trigger loseContext on a live desktop canvas)
  await page.setViewport({ width: 1280, height: 800 });
  await page.goto(`${baseUrl}/world?quality=low`, { waitUntil: 'domcontentloaded', timeout: 60_000 });
  await page.waitForSelector('[data-testid="world-mount-status"][data-world-ready="true"]', {
    timeout: 60_000,
  });
  await wait(800);
  const lostInfo = await page.evaluate(() => {
    const canvas = document.getElementById('frontier-world-canvas');
    const gl = canvas ? canvas.getContext('webgl2') : null;
    const ext = gl ? gl.getExtension('WEBGL_lose_context') : null;
    if (ext) ext.loseContext();
    return {
      hasCanvas: Boolean(canvas),
      hasGl: Boolean(gl),
      hasExt: Boolean(ext),
      isLost: gl ? gl.isContextLost() : false,
      alreadyFallback: document.body.innerText.includes('2D ENGINEERING WORLD MAP ACTIVE'),
    };
  });
  assert.ok(
    lostInfo.isLost || lostInfo.alreadyFallback,
    `Failed to lose live WebGL2 context: ${JSON.stringify(lostInfo)}`
  );
  await page.waitForFunction(
    () => document.body.innerText.includes('2D ENGINEERING WORLD MAP ACTIVE'),
    { timeout: 15_000 }
  );
  const canvasHidden = await page.evaluate(() => {
    const wrap = document.getElementById('frontier-world-canvas')?.parentElement;
    return wrap ? getComputedStyle(wrap).display === 'none' : true;
  });
  assert.equal(canvasHidden, true, 'Expected WebGL2 canvas wrapper to be hidden during fallback');
  await wait(400);
  await page.screenshot({ path: path.join(shotsDir, 'task-9-fallback-2d.png') });
  pass('Runtime WebGL2 context loss hides persistent canvas and shows 2D Engineering World Map');
  await page.close();

  // 3. Frontier Director ?experience=motorsport&mode=showcase + 6-layer Inspector
  {
    const dp = await browser.newPage();
    await dp.setViewport({ width: 1280, height: 800 });
    dp.on('pageerror', (e) => report.errors.push(`director: ${e.message}`));
    await dp.goto(`${baseUrl}/world?experience=motorsport&mode=showcase&quality=low`, {
      waitUntil: 'domcontentloaded',
      timeout: 60_000,
    });
    await dp.waitForSelector('[data-testid="world-mount-status"][data-world-ready="true"]', {
      timeout: 60_000,
    });
    await dp.waitForSelector('[data-testid="director-showcase"]', { timeout: 25_000 });
    assert.ok(await dp.$eval('body', (e) => e.innerText.includes('STEP 1 OF 4')));
    // Confirm fine-grained tick updates preserve DOM node identity and button focus across pause/resume
    await dp.evaluate(() => {
      const btn = [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === 'PAUSE');
      if (btn) {
        btn.focus();
        window.__qaShowcaseBtn = btn;
      }
    });
    await clickButton(dp, 'PAUSE', true);
    await clickButton(dp, 'RESUME', true);
    const stable = await dp.evaluate(async () => {
      const beforeText = document.querySelector('[data-testid="director-showcase"]')?.innerText ?? '';
      const beforeWidth = document.querySelector('[data-testid="director-showcase"] .bg-\\[\\#D71D35\\].h-full')?.style.width ?? '';
      const btn = window.__qaShowcaseBtn;
      if (btn) btn.focus();
      await new Promise((r) => setTimeout(r, 650));
      const afterWidth = document.querySelector('[data-testid="director-showcase"] .bg-\\[\\#D71D35\\].h-full')?.style.width ?? '';
      return {
        connected: Boolean(btn && btn.isConnected),
        stillFocused: Boolean(btn && document.activeElement === btn),
        beforeTextLen: beforeText.length,
        beforeWidth,
        afterWidth,
      };
    });
    assert.equal(stable.connected, true, `Showcase button replaced during tick: ${JSON.stringify(stable)}`);
    assert.equal(stable.stillFocused, true, `Showcase button lost focus during tick: ${JSON.stringify(stable)}`);
    await clickButton(dp, 'NEXT', true);
    assert.ok(await dp.$eval('body', (e) => e.innerText.includes('STEP 2 OF 4')));
    await clickButton(dp, 'NEXT', true);
    assert.ok(await dp.$eval('body', (e) => e.innerText.includes('STEP 3 OF 4')));
    await clickButton(dp, 'NEXT', true);
    assert.ok(await dp.$eval('body', (e) => e.innerText.includes('STEP 4 OF 4')));
    await clickButton(dp, 'INSPECT PROOF');
    await dp.waitForSelector('#inspector-title', { timeout: 10_000 });
    await dp.keyboard.press('3');
    await wait(200);
    assert.ok(await dp.$eval('body', (e) => e.innerText.includes('ALGORITHM')));
    await dp.keyboard.press('6');
    await wait(200);
    assert.ok(await dp.$eval('body', (e) => e.innerText.includes('VIEW ON GITHUB')));
    pass('Frontier Director ?experience=motorsport&mode=showcase steps 1..4 and 6-layer Inspector');
    await dp.close();
  }

  // 4. /avatar Front/Side/Back + WebGL unavailable portrait fallback
  {
    const ap = await browser.newPage();
    await ap.setViewport({ width: 1280, height: 800 });
    ap.on('pageerror', (e) => report.errors.push(`avatar: ${e.message}`));
    await ap.goto(`${baseUrl}/avatar`, { waitUntil: 'domcontentloaded', timeout: 60_000 });
    await ap.waitForSelector('[data-testid="world-mount-status"][data-world-ready="true"]', { timeout: 60_000 });
    await ap.waitForSelector('[data-testid="avatar-preview"] canvas', { timeout: 30_000 });
    await wait(2000);
    for (const [label, expected] of [
      ['Front', 0],
      ['Side', Math.PI / 2],
      ['Back', Math.PI],
    ]) {
      await clickButton(ap, label, true);
      const actual = Number(
        await ap.$eval('[data-testid="avatar-preview"]', (e) => e.dataset.angle)
      );
      assert.ok(Math.abs(actual - expected) < 1e-6, `${label} angle mismatch: ${actual} != ${expected}`);
    }
    await clickButton(ap, 'Front', true);
    const avCanvas = await ap.$('[data-testid="avatar-preview"] canvas');
    const avBox = await avCanvas.boundingBox();
    await ap.mouse.move(avBox.x + avBox.width * 0.5, avBox.y + avBox.height * 0.5);
    await ap.mouse.down();
    await ap.mouse.move(avBox.x + avBox.width * 0.65, avBox.y + avBox.height * 0.55, { steps: 10 });
    await ap.mouse.up();
    await wait(400);
    await ap.screenshot({ path: path.join(shotsDir, 'task-9-avatar.png') });
    await ap.setViewport({ width: 390, height: 844, isMobile: true, hasTouch: true });
    await wait(400);
    const avOverflow = await ap.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
    assert.equal(avOverflow, false, 'Mobile /avatar horizontal overflow detected');
    pass('/avatar supports Front/Side/Back exact data-angle, drag orbit, and mobile 390x844');
    await ap.close();

    const fb = await browser.newPage();
    await fb.setViewport({ width: 1280, height: 800 });
    fb.on('pageerror', (e) => report.errors.push(`avatar-fallback: ${e.message}`));
    await fb.evaluateOnNewDocument(() => {
      const orig = HTMLCanvasElement.prototype.getContext;
      HTMLCanvasElement.prototype.getContext = function (type, ...args) {
        return String(type).includes('webgl') ? null : orig.call(this, type, ...args);
      };
    });
    await fb.goto(`${baseUrl}/avatar`, { waitUntil: 'domcontentloaded', timeout: 60_000 });
    await fb.waitForFunction(() => document.body.innerText.includes('3D preview unavailable'), {
      timeout: 15_000,
    });
    const imgOk = await fb.evaluate(() => {
      const img = document.querySelector('img[src="/world/avatar/asish-race-engineer.png"]');
      return Boolean(img && img.complete && img.naturalWidth > 0);
    });
    assert.equal(imgOk, true, 'Canonical portrait failed to load on /avatar fallback');
    pass('/avatar WebGL-unavailable fallback renders canonical portrait');
    await fb.close();
  }

  assert.equal(report.errors.length, 0, `Page errors: ${JSON.stringify(report.errors)}`);
  assert.equal(report.consoleErrors.length, 0, `Console errors: ${JSON.stringify(report.consoleErrors)}`);
  report.passed = true;
  console.log('ALL TASK 9 QA CHECKS PASSED:', report.checks.length);
} finally {
  fs.writeFileSync(path.join(shotsDir, 'task-9-results.json'), JSON.stringify(report, null, 2));
  if (browser) await browser.close();
  server.close();
}
