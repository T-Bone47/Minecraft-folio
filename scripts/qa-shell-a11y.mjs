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

const { server, port } = await startStaticServer();
const baseUrl = `http://127.0.0.1:${port}`;
let browser;

try {
  browser = await puppeteer.launch({
    executablePath: chromePath,
    headless: true,
    protocolTimeout: 120_000,
    args: launchArgs,
  });

  // 1. Desktop 1280x720 checks + denied localStorage/sessionStorage SecurityError guard
  const page = await browser.newPage();
  await page.setViewport({ width: 1280, height: 720 });
  await page.evaluateOnNewDocument(() => {
    const deny = () => {
      throw new DOMException('Blocked by sandbox', 'SecurityError');
    };
    Object.defineProperty(window, 'localStorage', { get: deny, configurable: true });
    Object.defineProperty(window, 'sessionStorage', { get: deny, configurable: true });
  });

  const consoleErrors = [];
  const pageErrors = [];
  const httpErrors = [];
  page.on('response', (res) => {
    if (res.status() >= 400 && !res.url().includes('fonts.googleapis.com') && !res.url().includes('fonts.gstatic.com')) {
      httpErrors.push(`${res.status()} ${res.url()}`);
    }
  });
  page.on('console', (msg) => {
    if (msg.type() === 'error') {
      const txt = msg.text();
      if (!txt.includes('fonts.googleapis.com') && !txt.includes('fonts.gstatic.com')) {
        consoleErrors.push(txt);
      }
    }
  });
  page.on('pageerror', (err) => pageErrors.push(err.message));

  await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle0', timeout: 60_000 });
  await page.waitForSelector('nav[aria-label="Primary navigation"]', { timeout: 30_000 });
  await page.waitForSelector('#main-content', { timeout: 15_000 });

  // Verify all 5 cursor PNGs serve 200 OK
  for (const cursor of [
    'minecraft-arrow.png',
    'minecraft-hand.png',
    'minecraft-text.png',
    'minecraft-grab.png',
    'minecraft-denied.png',
  ]) {
    const status = await page.evaluate(async (c) => {
      const r = await fetch(`/cursors/${c}`);
      return r.status;
    }, cursor);
    assert.equal(status, 200, `Expected 200 for /cursors/${cursor}, got ${status}`);
  }
  console.log('PASS all 5 voxel cursor PNGs served HTTP 200');

  // Verify skip-link is focusable element index 0 in DOM order
  const firstFocusable = await page.evaluate(() => {
    const focusables = Array.from(
      document.querySelectorAll(
        'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'
      )
    );
    const first = focusables[0];
    return {
      tag: first?.tagName ?? null,
      href: first?.getAttribute('href') ?? null,
      text: first?.textContent?.trim() ?? null,
    };
  });
  assert.equal(firstFocusable.tag, 'A', `Expected first focusable to be <a>, got ${JSON.stringify(firstFocusable)}`);
  assert.equal(firstFocusable.href, '#main-content', `Expected skip link href="#main-content", got ${JSON.stringify(firstFocusable)}`);
  console.log('PASS skip-link #main-content is focusable index 0');

  // Verify live WASM DOM ordering places skip link strictly before ambient FX, cursor FX, CLI pill, nav, and main
  const domOrderOk = await page.evaluate(() => {
    const skip = document.querySelector('a[href="#main-content"]');
    const markers = [
      document.querySelector('[data-ambient="minecraft-atmosphere"]'),
      document.querySelector('[data-ambient="cursor-telemetry-fx"]'),
      document.getElementById('cli-trigger-btn'),
      document.querySelector('nav[aria-label="Primary navigation"]'),
      document.getElementById('main-content'),
    ];
    if (!skip || markers.some((el) => !el)) return false;
    return markers.every((el) => Boolean(skip.compareDocumentPosition(el) & Node.DOCUMENT_POSITION_FOLLOWING));
  });
  assert.equal(domOrderOk, true, 'Skip link must precede ambient FX, cursor FX, CLI pill, nav, and main in live DOM');
  console.log('PASS skip-link precedes ambient FX, cursor FX, CLI pill, nav, and main in live WASM DOM');

  // Verify @media print renders white background and dark ink (chrome-era.css must not override print)
  await page.emulateMediaType('print');
  const printStyle = await page.evaluate(() => {
    const cs = getComputedStyle(document.body);
    return { bg: cs.backgroundColor, color: cs.color };
  });
  await page.emulateMediaType('screen');
  assert.equal(printStyle.bg, 'rgb(255, 255, 255)', `Expected white print body background, got ${JSON.stringify(printStyle)}`);
  assert.equal(printStyle.color, 'rgb(17, 24, 39)', `Expected dark print body color, got ${JSON.stringify(printStyle)}`);
  console.log('PASS @media print body renders white background and dark text');

  // Verify no heading-level jump to h4 on Home
  const hasH4 = await page.evaluate(() => Boolean(document.querySelector('h4')));
  assert.equal(hasH4, false, 'Home page must not contain skipped <h4>');

  // Verify MORE dropdown Escape restores focus
  await page.click('button[aria-haspopup="true"]');
  await page.waitForSelector('[data-testid="nav-more-menu"]', { timeout: 5_000 });
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !document.querySelector('[data-testid="nav-more-menu"]'));
  const focusedAfterMoreEsc = await page.evaluate(() => document.activeElement?.getAttribute('aria-haspopup'));
  assert.equal(focusedAfterMoreEsc, 'true', 'Escape on MORE dropdown must restore focus to MORE button');
  console.log('PASS MORE dropdown closes on Escape and restores focus');

  // Verify Escape inside CLI (even outside <input>, e.g. on CLEAR button) does NOT leak to close open MORE dropdown
  await page.click('button[aria-haspopup="true"]');
  await page.waitForSelector('[data-testid="nav-more-menu"]', { timeout: 5_000 });
  await page.keyboard.press('`');
  await page.waitForSelector('[role="dialog"][aria-modal="true"]', { timeout: 5_000 });
  await page.click('button[aria-label="Clear Terminal Output"]');
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !document.querySelector('[role="dialog"]'), { timeout: 5_000 });
  await page.waitForFunction(() => document.activeElement?.id === 'cli-trigger-btn', { timeout: 5_000 });
  const moreStillOpen = await page.evaluate(() => Boolean(document.querySelector('[data-testid="nav-more-menu"]')));
  assert.equal(moreStillOpen, true, 'Escape inside open CLI dialog must NOT close MORE dropdown behind it');
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !document.querySelector('[data-testid="nav-more-menu"]'), { timeout: 5_000 });
  console.log('PASS CLI Escape (outside input) isolates modal and leaves MORE dropdown open');

  if (process.env.QA_SHOTS === '1') {
    fs.mkdirSync('.100x/shots', { recursive: true });
    await page.screenshot({ path: '.100x/shots/task-5-desktop.png', fullPage: true });
  }

  // Navigate to /work and check aria-current="page"
  await page.click('nav[aria-label="Primary navigation"] a[href="/work"]');
  await page.waitForFunction(
    () => document.querySelector('nav[aria-label="Primary navigation"] a[href="/work"]')?.getAttribute('aria-current') === 'page',
    { timeout: 10_000 }
  );
  console.log('PASS nav sets aria-current="page" on active /work route');

  // Open Quake CLI with backtick (`)
  await page.keyboard.press('`');
  await page.waitForSelector('[role="dialog"][aria-modal="true"]', { timeout: 5_000 });
  await page.waitForSelector('input.cli-prompt-input[aria-label="Engineering shell command input"]', { timeout: 5_000 });
  await page.waitForFunction(() => document.activeElement?.classList.contains('cli-prompt-input'));
  console.log('PASS backtick opens CLI modal and focuses command input');

  // Autocomplete single match: "tel" + Tab -> "telemetry "
  await page.keyboard.type('tel');
  await page.keyboard.press('Tab');
  const completedVal = await page.$eval('input.cli-prompt-input', (el) => el.value);
  assert.equal(completedVal, 'telemetry ', `Expected autocomplete 'telemetry ', got '${completedVal}'`);
  console.log('PASS CLI Tab autocomplete completes unique match');

  // Execute "help" via clear input + Enter
  await page.$eval('input.cli-prompt-input', (el) => {
    el.value = '';
    el.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await page.keyboard.type('help');
  await page.keyboard.press('Enter');
  await page.waitForFunction(
    () => document.querySelector('[role="log"]')?.textContent?.includes('QUAKE CLI v2.4'),
    { timeout: 5_000 }
  );
  console.log('PASS CLI executes real frontier_core::cli help command');

  if (process.env.QA_SHOTS === '1') {
    await page.screenshot({ path: '.100x/shots/task-5-cli.png' });
  }

  // Empty autocomplete must NOT block Tab from leaving the input
  await page.keyboard.type('zzzunknown');
  await page.keyboard.press('Tab');
  const afterUnknownTab = await page.evaluate(() => ({
    inDialog: Boolean(document.activeElement?.closest('[role="dialog"]')),
    isInput: Boolean(document.activeElement?.classList.contains('cli-prompt-input')),
  }));
  assert.equal(afterUnknownTab.isInput, false, 'Tab with no autocomplete match must advance focus off input');
  assert.equal(afterUnknownTab.inDialog, true, 'Tab must stay trapped inside CLI dialog');
  console.log('PASS Tab with 0 matches advances focus without escaping dialog');

  // Shift+Tab must step backwards to input cleanly
  await page.keyboard.down('Shift');
  await page.keyboard.press('Tab');
  await page.keyboard.up('Shift');
  const afterShiftTab = await page.evaluate(() =>
    Boolean(document.activeElement?.classList.contains('cli-prompt-input'))
  );
  assert.equal(afterShiftTab, true, 'Shift+Tab must return focus cleanly to CLI input');

  // Strict Tab wrap inside dialog (cycle 25 times, always remain inside dialog)
  for (let i = 0; i < 25; i++) {
    await page.keyboard.press('Tab');
    const inside = await page.evaluate(() =>
      Boolean(document.activeElement?.closest('[role="dialog"]'))
    );
    assert.equal(inside, true, `Focus escaped CLI dialog on Tab step ${i}`);
  }
  console.log('PASS strict Tab focus trap holds over 25 sequential Tab presses');

  // Execute "goto /garage" to prove SPA navigation + CLI auto-close
  await page.focus('input.cli-prompt-input');
  await page.$eval('input.cli-prompt-input', (el) => {
    el.value = '';
    el.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await page.keyboard.type('goto /garage');
  await page.keyboard.press('Enter');
  await page.waitForFunction(() => window.location.pathname === '/garage', { timeout: 10_000 });
  await page.waitForFunction(() => !document.querySelector('[role="dialog"]'), { timeout: 5_000 });
  console.log('PASS CLI goto /garage navigates and closes overlay');

  // Re-open with tilde (~) and close with Escape — focus must restore to #cli-trigger-btn
  await page.keyboard.press('~');
  await page.waitForSelector('[role="dialog"][aria-modal="true"]', { timeout: 5_000 });
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !document.querySelector('[role="dialog"]'), { timeout: 5_000 });
  await page.waitForFunction(() => document.activeElement?.id === 'cli-trigger-btn', { timeout: 5_000 });
  const activeAfterCliEsc = await page.evaluate(() => document.activeElement?.id ?? null);
  assert.equal(activeAfterCliEsc, 'cli-trigger-btn', `Expected Escape to focus #cli-trigger-btn, got ${activeAfterCliEsc}`);
  console.log('PASS CLI Escape closes dialog and restores focus to trigger button');

  // Verify no horizontal overflow at 390x844 mobile + mobile drawer ARIA + Escape restore
  await page.setViewport({ width: 390, height: 844 });
  await page.goto(`${baseUrl}/`, { waitUntil: 'networkidle0', timeout: 60_000 });
  await page.waitForSelector('button[aria-controls="mobile-nav-drawer"]', { timeout: 15_000 });

  const closedOverflow = await page.evaluate(() => ({
    scrollWidth: document.documentElement.scrollWidth,
    innerWidth: window.innerWidth,
  }));
  assert.ok(
    closedOverflow.scrollWidth <= closedOverflow.innerWidth,
    `Horizontal overflow on 390x844 closed nav: ${JSON.stringify(closedOverflow)}`
  );

  await page.click('button[aria-controls="mobile-nav-drawer"]');
  await page.waitForSelector('#mobile-nav-drawer', { timeout: 5_000 });
  const expandedVal = await page.$eval('button[aria-controls="mobile-nav-drawer"]', (el) =>
    el.getAttribute('aria-expanded')
  );
  assert.equal(expandedVal, 'true', 'Mobile menu button must set aria-expanded="true"');

  const openOverflow = await page.evaluate(() => ({
    scrollWidth: document.documentElement.scrollWidth,
    innerWidth: window.innerWidth,
  }));
  assert.ok(
    openOverflow.scrollWidth <= openOverflow.innerWidth,
    `Horizontal overflow on 390x844 open drawer: ${JSON.stringify(openOverflow)}`
  );

  if (process.env.QA_SHOTS === '1') {
    await page.screenshot({ path: '.100x/shots/task-5-mobile.png', fullPage: true });
  }

  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !document.querySelector('#mobile-nav-drawer'), { timeout: 5_000 });
  const mobileEscFocus = await page.evaluate(() =>
    document.activeElement?.getAttribute('aria-controls')
  );
  assert.equal(mobileEscFocus, 'mobile-nav-drawer', 'Escape on mobile drawer must restore focus to toggle button');
  console.log('PASS mobile 390x844 zero overflow + drawer aria-expanded + Escape focus restore');

  assert.equal(httpErrors.length, 0, `HTTP errors: ${JSON.stringify(httpErrors)}`);
  assert.equal(pageErrors.length, 0, `Page errors: ${JSON.stringify(pageErrors)}`);
  assert.equal(consoleErrors.length, 0, `Console errors: ${JSON.stringify(consoleErrors)}`);
  console.log('PASS 0 HTTP, page, and console errors (even with SecurityError storage)');
} finally {
  if (browser) await browser.close();
  server.close();
}
