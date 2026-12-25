import assert from 'node:assert/strict';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import puppeteer from 'puppeteer-core';

const distDir = path.resolve('dist');
const indexPath = path.join(distDir, 'index.html');

if (!fs.existsSync(indexPath)) {
  console.error(`FAIL: ${indexPath} does not exist. Run trunk build --release first.`);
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
  '.ico': 'image/x-icon',
  '.pdf': 'application/pdf',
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

const chromePath =
  process.env.QA_BROWSER_PATH ??
  'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';

const launchArgs = [
  '--headless=new',
  '--no-sandbox',
  '--mute-audio',
  '--disable-dev-shm-usage',
];
if (process.env.QA_SOFTWARE_GL === '1') {
  launchArgs.push(
    '--use-gl=angle',
    '--use-angle=swiftshader',
    '--enable-webgl',
    '--enable-unsafe-swiftshader',
    '--ignore-gpu-blocklist'
  );
}

const ROUTES = [
  '/garage',
  '/strategy',
  '/telemetry',
  '/chaos',
  '/silicon',
  '/forge',
  '/proofcast',
  '/proofcast/motorsport',
  '/observatory',
  '/roleforge',
  '/roleforge/defense',
  '/roleforge/defense/systems-reliability',
  '/roleforge/mission/default',
  '/roleforge/role/motorsport-software',
  '/roleforge/passport',
  '/roleforge/review',
  '/multiverse',
  '/multiverse/racemind',
  '/multiverse/live-f1',
  '/multiverse/sentinel',
  '/multiverse/vyaparpulse',
  '/multiverse/racemind/engineering',
  '/handoff',
  '/handoff/ownership',
  '/handoff/decisions',
  '/handoff/reviews',
  '/handoff/walkthroughs',
  '/handoff/tasks',
  '/handoff/feedback',
  '/handoff/racemind',
  '/engineering',
  '/engineering/xray',
  '/engineering/lab',
  '/engineering/history',
  '/sourcecore',
  '/sourcecore/racemind-undercut',
  '/sourcecore/livef1-dedup',
  '/sourcecore/sentinel-rules',
  '/sourcecore/vyaparpulse-metrics',
  '/cli',
  '/multiverse/does-not-exist',
  '/handoff/does-not-exist',
  '/sourcecore/unknown-capsule',
  '/proofcast/nonexistent-role',
  '/roleforge/mission/nonexistent-mission',
  '/roleforge/defense/motorsport-lap-delta',
];

fs.mkdirSync('.100x/shots', { recursive: true });
const { server, port } = await startStaticServer();
const baseUrl = `http://127.0.0.1:${port}`;
let browser;

async function checkRouteHealth(page, route, label) {
  await page.goto(`${baseUrl}${route}`, { waitUntil: 'domcontentloaded', timeout: 60_000 });
  await page.waitForSelector('#main-content', { timeout: 15_000 });
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));

  const stats = await page.evaluate(() => {
    const headings = Array.from(document.querySelectorAll('h1, h2, h3, h4, h5, h6')).map((el) =>
      Number(el.tagName[1])
    );
    let seqError = null;
    if (!headings.length || headings[0] !== 1) {
      seqError = `First heading must be h1, got ${JSON.stringify(headings)}`;
    } else if (headings.filter((l) => l === 1).length !== 1) {
      seqError = `Expected exactly 1 h1, got ${JSON.stringify(headings)}`;
    } else {
      for (let i = 1; i < headings.length; i += 1) {
        if (headings[i] > headings[i - 1] + 1) {
          seqError = `Skipped heading h${headings[i - 1]} -> h${headings[i]} in ${JSON.stringify(headings)}`;
          break;
        }
      }
    }
    const text = document.body.innerText;
    return {
      seqError,
      scrollWidth: document.documentElement.scrollWidth,
      innerWidth: window.innerWidth,
      hasMain: Boolean(document.getElementById('main-content')),
      hasScaffold: text.includes('SCAFFOLD //'),
    };
  });

  assert.equal(stats.hasMain, true, `${label} ${route}: missing #main-content`);
  assert.equal(stats.hasScaffold, false, `${label} ${route}: still contains SCAFFOLD //`);
  assert.equal(stats.seqError, null, `${label} ${route}: ${stats.seqError}`);
  assert.ok(
    stats.scrollWidth <= stats.innerWidth,
    `${label} ${route}: horizontal overflow scrollWidth=${stats.scrollWidth} > innerWidth=${stats.innerWidth}`
  );
}

try {
  // Verify SourceCore worker script is copied into dist/static-bridge/ and served cleanly
  const workerRes = await fetch(`${baseUrl}/static-bridge/sourcecore-python.worker.js`);
  assert.equal(workerRes.status, 200, 'Expected /static-bridge/sourcecore-python.worker.js HTTP 200');
  const workerText = await workerRes.text();
  assert.ok(workerText.includes('0.28.3'), 'Expected Pyodide 0.28.3 in worker script');
  assert.ok(workerText.includes('racemind-undercut') && workerText.includes('livef1-dedup'));
  assert.ok(
    workerText.includes('EXPECTED_ADAPTER_DIGEST') && workerText.includes('crypto.subtle.digest'),
    'Expected runtime SHA-256 verification of source and adapter inside worker script'
  );
  console.log('PASS /static-bridge/sourcecore-python.worker.js served HTTP 200 with runtime SHA-256 checks');

  browser = await puppeteer.launch({
    executablePath: chromePath,
    headless: true,
    protocolTimeout: 120_000,
    args: launchArgs,
  });

  const desktop = await browser.newPage();
  await desktop.setViewport({ width: 1280, height: 720 });
  const desktopConsoleErrors = [];
  const desktopPageErrors = [];
  const desktopHttpErrors = [];

  desktop.on('response', (res) => {
    const url = res.url();
    if (
      res.status() >= 400 &&
      !url.includes('fonts.googleapis.com') &&
      !url.includes('fonts.gstatic.com')
    ) {
      desktopHttpErrors.push(`${res.status()} ${url}`);
    }
  });
  desktop.on('console', (msg) => {
    if (msg.type() === 'error') {
      const txt = msg.text();
      if (!txt.includes('fonts.googleapis.com') && !txt.includes('fonts.gstatic.com')) {
        desktopConsoleErrors.push(txt);
      }
    }
  });
  desktop.on('pageerror', (err) => desktopPageErrors.push(err.message));

  for (const route of ROUTES) {
    await checkRouteHealth(desktop, route, 'desktop');

    if (route === '/garage') {
      const beforeLap = await desktop.$eval('[data-testid="garage-lap-time"]', (el) => el.textContent);
      await desktop.click('[data-testid="garage-circuit-monaco"]');
      await desktop.waitForFunction(
        (prev) => document.querySelector('[data-testid="garage-lap-time"]')?.textContent !== prev,
        { timeout: 5_000 },
        beforeLap
      );
      await desktop.screenshot({ path: '.100x/shots/task-7-garage.png', fullPage: false });
      console.log('PASS /garage interactive circuit switch updates lap time');
    } else if (route === '/strategy') {
      await desktop.click('[data-testid="strategy-run-btn"]');
      const hasExec2 = await desktop.evaluate(() => document.body.innerText.includes('Execution #2'));
      assert.equal(hasExec2, true, 'Expected Execution #2 after clicking Monte Carlo Run');
      console.log('PASS /strategy Monte Carlo simulation re-runs');
    } else if (route === '/forge') {
      // Inject a cyclic blueprint JSON and verify strict Rust refusal in UI
      await desktop.evaluate(() => {
        const ta = document.querySelector('textarea[aria-label="Blueprint JSON payload"]');
        if (!ta) return;
        const bp = JSON.parse(ta.value);
        if (bp.nodes?.length >= 2) {
          bp.edges.push({
            id: 'qa-cycle',
            sourceNodeId: bp.nodes[1].id,
            sourcePortId: 'out',
            targetNodeId: bp.nodes[0].id,
            targetPortId: 'in',
          });
          ta.value = JSON.stringify(bp);
          ta.dispatchEvent(new Event('input', { bubbles: true }));
        }
      });
      await desktop.click('[data-testid="forge-import-btn"]');
      await desktop.waitForFunction(
        () => document.body.innerText.includes('CYCLE_DETECTED'),
        { timeout: 5_000 }
      );
      await desktop.screenshot({ path: '.100x/shots/task-7-forge.png', fullPage: false });
      console.log('PASS /forge blocks cyclic JSON blueprint import with CYCLE_DETECTED');
    } else if (route === '/proofcast/motorsport') {
      await desktop.click('[data-testid="proofcast-inspect-btn"]');
      await desktop.waitForSelector('[data-testid="proofcast-source-panel"]', { timeout: 5_000 });
      // Verify JD Evidence Matcher textarea keeps DOM node identity and focus across 500ms playback ticks
      await desktop.evaluate(() => {
        window.__jdEl = document.querySelector('[data-testid="proofcast-jd-input"]');
      });
      const t0 = await desktop.$eval('[data-testid="proofcast-time"]', (el) => el.textContent);
      await desktop.click('[data-testid="proofcast-play-btn"]');
      await desktop.focus('[data-testid="proofcast-jd-input"]');
      await desktop.waitForFunction(
        (prev) => document.querySelector('[data-testid="proofcast-time"]')?.textContent !== prev,
        { timeout: 4_000 },
        t0
      );
      await new Promise((r) => setTimeout(r, 650));
      const jdStable = await desktop.evaluate(() => {
        const cur = document.querySelector('[data-testid="proofcast-jd-input"]');
        return {
          sameNode: cur === window.__jdEl,
          focused: document.activeElement === cur,
        };
      });
      assert.deepEqual(jdStable, { sameNode: true, focused: true }, 'JD textarea lost identity/focus during playback');
      await desktop.click('[data-testid="proofcast-play-btn"]');
      console.log('PASS /proofcast source panel opens & JD textarea retains identity/focus across playback');
    } else if (route === '/observatory') {
      const hasSnap = await desktop.evaluate(() =>
        document.body.innerText.includes('2026-11-13T09:00:00Z')
      );
      assert.equal(hasSnap, true, 'Expected static snapshot timestamp on /observatory');
      await desktop.screenshot({ path: '.100x/shots/task-7-observatory.png', fullPage: false });
      console.log('PASS /observatory displays honest static snapshot timestamp');
    } else if (route === '/roleforge') {
      await desktop.$eval('[data-testid="roleforge-jd-input"]', (el) => {
        el.value = '<script>alert(1)</script> Required: TypeScript and FastAPI. Do not include Docker.';
        el.dispatchEvent(new Event('input', { bubbles: true }));
      });
      await desktop.click('[data-testid="roleforge-compile-btn"]');
      await desktop.waitForFunction(
        () => {
          const prev = document.querySelector('[data-testid="roleforge-sanitized-preview"]')?.textContent?.toLowerCase() ?? '';
          return prev.includes('typescript') && !prev.includes('<script') && !prev.includes('alert(1)');
        },
        { timeout: 5_000 }
      );
      await desktop.screenshot({ path: '.100x/shots/task-7-roleforge.png', fullPage: false });
      console.log('PASS /roleforge sanitized preview strips script tags and compiles requirements');
    } else if (route === '/roleforge/defense/motorsport-lap-delta') {
      const sel = '[data-testid="defense-select-samplingResolutionMeters"]';
      await desktop.waitForSelector(sel, { timeout: 5_000 });
      await desktop.select(sel, '2');
      await new Promise((r) => setTimeout(r, 150));
      const snap2 = await desktop.evaluate(() => document.querySelector('table')?.innerText ?? '');
      await desktop.select(sel, '50');
      await desktop.waitForFunction(
        (prev) => (document.querySelector('table')?.innerText ?? '') !== prev,
        { timeout: 5_000 },
        snap2
      );
      console.log('PASS /roleforge/defense/motorsport-lap-delta numeric select updates simulation output');
    } else if (route === '/multiverse/live-f1') {
      const badLink = await desktop.$('a[href="/handoff/racemind"]');
      assert.equal(badLink, null, '/multiverse/live-f1 must not link to /handoff/racemind');
      console.log('PASS /multiverse/live-f1 avoids wrong cross-repo handover link');
    } else if (route === '/roleforge/defense/systems-reliability') {
      await desktop.click('[data-testid="defense-run-btn"]');
      await desktop.waitForFunction(
        () => document.body.innerText.toUpperCase().includes('RUN #2'),
        { timeout: 5_000 }
      );
      console.log('PASS /roleforge/defense runs counterfactual comparison');
    } else if (route === '/handoff/ownership') {
      const withheldCount = await desktop.evaluate(() => {
        return (document.body.innerText.match(/WITHHELD/g) ?? []).length;
      });
      assert.ok(withheldCount >= 5, `Expected >= 5 WITHHELD markers, got ${withheldCount}`);
      console.log('PASS /handoff/ownership enforces withheld claims honestly');
    } else if (route === '/sourcecore/racemind-undercut') {
      const ok = await desktop.evaluate(() =>
        document.body.innerText.includes('SHA-256 INTEGRITY: PASS')
      );
      assert.equal(ok, true, 'Expected SHA-256 INTEGRITY: PASS on racemind-undercut');
      const hasBtn = await desktop.$('[data-testid="sourcecore-run-btn"]');
      assert.ok(hasBtn, 'Expected runnable button on racemind-undercut');
      await desktop.screenshot({ path: '.100x/shots/task-7-sourcecore.png', fullPage: false });
      console.log('PASS /sourcecore/racemind-undercut passes Rust SHA-256 integrity gate');
    } else if (route === '/sourcecore/sentinel-rules') {
      const hasOnly = await desktop.evaluate(() => document.body.innerText.includes('SOURCE_ONLY'));
      assert.equal(hasOnly, true, 'Expected SOURCE_ONLY badge on sentinel-rules');
      const hasBtn = await desktop.$('[data-testid="sourcecore-run-btn"]');
      assert.equal(hasBtn, null, 'SOURCE_ONLY reactor must NOT render execute button');
      console.log('PASS /sourcecore/sentinel-rules refuses execution button honestly');
    } else if (route === '/cli') {
      const hasCli = await desktop.evaluate(() => document.body.innerText.includes('QUAKE CLI'));
      assert.equal(hasCli, true, 'Expected QUAKE CLI on /cli');
      console.log('PASS /cli renders full-page TerminalWindow');
    } else if (
      route === '/multiverse/does-not-exist' ||
      route === '/handoff/does-not-exist' ||
      route === '/sourcecore/unknown-capsule' ||
      route === '/proofcast/nonexistent-role' ||
      route === '/roleforge/mission/nonexistent-mission'
    ) {
      const has404 = await desktop.evaluate(() => document.body.innerText.includes('SYSTEM NOT FOUND'));
      assert.equal(has404, true, `Expected SYSTEM NOT FOUND on ${route}`);
    }
  }

  assert.deepEqual(desktopPageErrors, [], `Desktop pageerror(s): ${desktopPageErrors.join(' | ')}`);
  assert.deepEqual(desktopConsoleErrors, [], `Desktop console error(s): ${desktopConsoleErrors.join(' | ')}`);
  assert.deepEqual(desktopHttpErrors, [], `Desktop HTTP >= 400: ${desktopHttpErrors.join(' | ')}`);

  // Mobile 390x844 overflow checks across ALL routes + /silicon mobile screenshot
  const mobile = await browser.newPage();
  await mobile.setViewport({ width: 390, height: 844 });
  const mobileErrors = [];
  mobile.on('pageerror', (err) => mobileErrors.push(err.message));

  for (const route of ROUTES) {
    await checkRouteHealth(mobile, route, 'mobile');
    if (route === '/silicon') {
      await mobile.screenshot({ path: '.100x/shots/task-7-silicon-mobile.png', fullPage: true });
    }
  }
  assert.deepEqual(mobileErrors, [], `Mobile pageerror(s): ${mobileErrors.join(' | ')}`);
  console.log(`PASS mobile 390x844 zero overflow across all ${ROUTES.length} routes`);
  console.log(`PASS desktop 1280x720 zero errors across all ${ROUTES.length} routes`);
} finally {
  if (browser) {
    await browser.close();
  }
  server.close();
}
