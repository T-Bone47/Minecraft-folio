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

let contactPostCount = 0;

function startStaticServer() {
  return new Promise((resolve, reject) => {
    const server = http.createServer((req, res) => {
      const urlPath = new URL(req.url ?? '/', 'http://127.0.0.1').pathname;
      if (urlPath === '/api/contact' && req.method === 'POST') {
        // Static QA server simulates an unconfigured mail relay (503) with a short delay
        // so the test can verify the double-submit Enter guard and fallback panel.
        contactPostCount += 1;
        setTimeout(() => {
          res.writeHead(503, { 'Content-Type': 'application/json; charset=utf-8' });
          res.end(
            JSON.stringify({
              ok: false,
              message: 'Mail relay is not configured on this preview.',
              fallback: 'mailto:dreamteamoliver@gmail.com?subject=Portfolio%20enquiry',
              email: 'dreamteamoliver@gmail.com',
              linkedin: 'https://www.linkedin.com/in/asish-oliver-56b454324',
            })
          );
        }, 180);
        return;
      }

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
  '/',
  '/work',
  '/work/live-f1-intelligence',
  '/projects',
  '/projects/racemind-ai',
  '/recruiter',
  '/recruiter?role=ai-ml',
  '/recruiter?role=software-engineering',
  '/summary',
  '/dossier',
  '/dossier?track=architect',
  '/experience',
  '/experience/motorsport',
  '/experience/motorsport/evidence?layer=algorithm',
  '/about',
  '/contact',
  '/profile',
  '/visit',
  '/work/does-not-exist',
];

fs.mkdirSync('.100x/shots', { recursive: true });
const { server, port } = await startStaticServer();
const baseUrl = `http://127.0.0.1:${port}`;
let browser;

async function checkRouteHealth(page, route, label) {
  await page.goto(`${baseUrl}${route}`, { waitUntil: 'networkidle0', timeout: 60_000 });
  await page.waitForSelector('#main-content', { timeout: 15_000 });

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
    const bodyText = document.body.innerText.toLowerCase();
    return {
      seqError,
      scrollWidth: document.documentElement.scrollWidth,
      innerWidth: window.innerWidth,
      hasMain: Boolean(document.getElementById('main-content')),
      hasStaleCount:
        bodyText.includes('7 systems') ||
        bodyText.includes('seven systems') ||
        bodyText.includes('6 hubs'),
    };
  });

  assert.equal(stats.hasMain, true, `${label} ${route}: missing #main-content`);
  assert.equal(stats.seqError, null, `${label} ${route}: ${stats.seqError}`);
  assert.equal(stats.hasStaleCount, false, `${label} ${route}: stale count detected`);
  assert.ok(
    stats.scrollWidth <= stats.innerWidth,
    `${label} ${route}: horizontal overflow scrollWidth=${stats.scrollWidth} > innerWidth=${stats.innerWidth}`
  );
}

try {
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
  let allowContact503 = false;

  desktop.on('response', (res) => {
    const url = res.url();
    if (allowContact503 && url.includes('/api/contact') && res.status() === 503) {
      return;
    }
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
      if (allowContact503 && txt.includes('503')) {
        return;
      }
      if (!txt.includes('fonts.googleapis.com') && !txt.includes('fonts.gstatic.com')) {
        desktopConsoleErrors.push(txt);
      }
    }
  });
  desktop.on('pageerror', (err) => desktopPageErrors.push(err.message));

  for (const route of ROUTES) {
    await checkRouteHealth(desktop, route, 'desktop');
    if (route === '/') {
      await desktop.screenshot({ path: '.100x/shots/task-6-home.png', fullPage: true });
    } else if (route === '/work') {
      await desktop.screenshot({ path: '.100x/shots/task-6-work.png', fullPage: false });
    } else if (route === '/recruiter?role=ai-ml') {
      const order = await desktop.$$eval('[data-role-resume]', (els) =>
        els.map((el) => el.getAttribute('data-role-resume'))
      );
      assert.deepEqual(order, ['ai-ml', 'software-engineering'], `Unexpected ?role=ai-ml order: ${order}`);
      await desktop.screenshot({ path: '.100x/shots/task-6-recruiter.png', fullPage: false });
      console.log('PASS /recruiter?role=ai-ml orders ai-ml first');
    } else if (route === '/recruiter?role=software-engineering') {
      const order = await desktop.$$eval('[data-role-resume]', (els) =>
        els.map((el) => el.getAttribute('data-role-resume'))
      );
      assert.deepEqual(order, ['software-engineering', 'ai-ml'], `Unexpected ?role=software-engineering order: ${order}`);
      console.log('PASS /recruiter?role=software-engineering orders software-engineering first');
    } else if (route === '/dossier?track=architect') {
      const activePressed = await desktop.$eval('[data-track-btn="architect"]', (el) =>
        el.getAttribute('aria-pressed')
      );
      assert.equal(activePressed, 'true', 'Expected architect track button aria-pressed=true');
      await desktop.click('[data-track-btn="systems"]');
      await desktop.waitForFunction(
        () => document.querySelector('[data-track-btn="systems"]')?.getAttribute('aria-pressed') === 'true',
        { timeout: 5_000 }
      );
      console.log('PASS /dossier?track=architect activates architect and switches cleanly to systems');
    } else if (route === '/experience/motorsport/evidence?layer=algorithm') {
      const hasLayer3 = await desktop.evaluate(() => document.body.innerText.includes('LAYER 3 OF 6'));
      assert.equal(hasLayer3, true, 'Expected LAYER 3 OF 6 on algorithm evidence tab');
      console.log('PASS /experience/motorsport/evidence?layer=algorithm renders Layer 3');
    } else if (route === '/work/does-not-exist') {
      const has404 = await desktop.evaluate(() => document.body.innerText.includes('SYSTEM NOT FOUND'));
      assert.equal(has404, true, 'Expected SYSTEM NOT FOUND on unknown work slug');
      console.log('PASS /work/does-not-exist renders NotFoundPage');
    }
  }

  // Contact form: a11y error wiring + double-submit guard + dynamic 503 fallback
  await desktop.goto(`${baseUrl}/contact`, { waitUntil: 'networkidle0', timeout: 60_000 });
  await desktop.waitForSelector('form', { timeout: 15_000 });
  await desktop.$eval('input[name="organisation"]', (el) => {
    el.value = 'X'.repeat(121);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await desktop.click('button[type="submit"]');
  await desktop.waitForSelector('#contact-error-name', { timeout: 5_000 });
  await desktop.waitForSelector('#contact-error-email', { timeout: 5_000 });
  await desktop.waitForSelector('#contact-error-organisation', { timeout: 5_000 });
  await desktop.waitForSelector('#contact-error-message', { timeout: 5_000 });
  const a11yErrors = await desktop.evaluate(() => {
    const checks = [
      ['input[name="name"]', 'contact-error-name'],
      ['input[name="email"]', 'contact-error-email'],
      ['input[name="organisation"]', 'contact-error-organisation'],
      ['textarea[name="message"]', 'contact-error-message'],
    ];
    return checks.map(([sel, errId]) => {
      const field = document.querySelector(sel);
      const err = document.getElementById(errId);
      return {
        sel,
        invalid: field?.getAttribute('aria-invalid'),
        describedBy: field?.getAttribute('aria-describedby'),
        role: err?.getAttribute('role'),
      };
    });
  });
  for (const row of a11yErrors) {
    assert.equal(row.invalid, 'true', `${row.sel}: expected aria-invalid="true"`);
    assert.ok(row.describedBy, `${row.sel}: expected aria-describedby wired`);
    assert.equal(row.role, 'alert', `${row.sel}: expected role="alert" on error element`);
  }
  console.log('PASS /contact client validation wires aria-invalid, aria-describedby, and role="alert" for all 4 fields');

  allowContact503 = true;
  contactPostCount = 0;
  await desktop.$eval('input[name="organisation"]', (el) => {
    el.value = 'Apex Telemetry';
    el.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await desktop.type('input[name="name"]', 'Priya Raman');
  await desktop.type('input[name="email"]', 'priya@example.com');
  await desktop.type(
    'textarea[name="message"]',
    'Would love to discuss AI/ML and telemetry systems engineering roles.'
  );
  // Rapid Enter-key double-submit inside text input must dispatch strictly 1 POST request
  await desktop.focus('input[name="name"]');
  await desktop.keyboard.press('Enter');
  await desktop.keyboard.press('Enter');
  await desktop.waitForSelector('[data-testid="contact-fallback"]', { timeout: 10_000 });
  assert.equal(contactPostCount, 1, `Expected 1 POST /api/contact during rapid Enter presses, got ${contactPostCount}`);
  const fallbackMailto = await desktop.$eval(
    '[data-testid="contact-fallback"] a[href^="mailto:"]',
    (el) => el.getAttribute('href')
  );
  assert.ok(fallbackMailto && fallbackMailto.startsWith('mailto:'), 'Expected mailto: link in fallback');
  // Editing message while Unsent must recompute mailto: dynamically so it stays in sync with COPY DRAFT
  await desktop.$eval('textarea[name="message"]', (el) => {
    el.value = 'UPDATED_DRAFT_TOKEN discussing telemetry systems architecture.';
    el.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await desktop.waitForFunction(
    () =>
      document
        .querySelector('[data-testid="contact-fallback"] a[href^="mailto:"]')
        ?.getAttribute('href')
        ?.includes('UPDATED_DRAFT_TOKEN'),
    { timeout: 5_000 }
  );
  await desktop.screenshot({ path: '.100x/shots/task-6-contact.png', fullPage: false });
  allowContact503 = false;
  console.log('PASS /contact double-submit guard + 503 fallback + live mailto draft sync');

  // Profile modal: open -> click non-focusable text -> Escape -> focus restore
  await desktop.goto(`${baseUrl}/profile`, { waitUntil: 'networkidle0', timeout: 60_000 });
  await desktop.waitForSelector('[data-testid="open-profile-dossier"]', { timeout: 15_000 });
  await desktop.click('[data-testid="open-profile-dossier"]');
  await desktop.waitForSelector('[role="dialog"][aria-modal="true"]', { timeout: 5_000 });
  await desktop.screenshot({ path: '.100x/shots/task-6-profile.png', fullPage: false });
  // Click non-focusable paragraph text inside modal
  await desktop.evaluate(() => {
    const p = document.querySelector('[role="dialog"] p');
    if (p) p.click();
  });
  await desktop.keyboard.press('Escape');
  await desktop.waitForFunction(() => !document.querySelector('[role="dialog"]'), { timeout: 5_000 });
  await desktop.waitForFunction(
    () => document.activeElement?.getAttribute('data-testid') === 'open-profile-dossier',
    { timeout: 5_000 }
  );
  console.log('PASS /profile VoxelModal closes on Escape after clicking text and restores focus');

  // Visit page: persona switch, tour start/advance, project exhibits 3 depths
  await desktop.goto(`${baseUrl}/visit`, { waitUntil: 'networkidle0', timeout: 60_000 });
  await desktop.waitForSelector('nav[aria-label="Visitor journeys"]', { timeout: 15_000 });
  await desktop.evaluate(() => {
    const btn = Array.from(document.querySelectorAll('nav[aria-label="Visitor journeys"] button')).find(
      (b) => b.textContent?.includes('Developer')
    );
    btn?.click();
  });
  await desktop.evaluate(() => {
    const btn = Array.from(document.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Start short tour')
    );
    btn?.click();
  });
  await desktop.waitForSelector('[role="status"]', { timeout: 5_000 });
  await desktop.evaluate(() => {
    const btn = Array.from(document.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Read stop and continue')
    );
    btn?.click();
  });
  const tourStatus = await desktop.$eval('[role="status"]', (el) => el.textContent?.trim());
  assert.ok(tourStatus?.includes('Stop 2 of'), `Expected Stop 2 in tour status, got ${tourStatus}`);

  await desktop.evaluate(() => {
    const btn = Array.from(document.querySelectorAll('nav[aria-label="Campus field guide"] button')).find(
      (b) => b.textContent?.includes('Project exhibits')
    );
    btn?.click();
  });
  await desktop.waitForSelector('nav[aria-label="Project depth"]', { timeout: 5_000 });
  await desktop.evaluate(() => {
    const btn = Array.from(document.querySelectorAll('nav[aria-label="Project depth"] button')).find(
      (b) => b.textContent?.includes('3. Deep dive')
    );
    btn?.click();
  });
  const hasTradeoffs = await desktop.evaluate(() => document.body.innerText.includes('Design trade-offs'));
  assert.equal(hasTradeoffs, true, 'Expected Deep dive depth content on /visit');
  console.log('PASS /visit persona switch, tour controls, and 3 project depths');

  assert.deepEqual(desktopPageErrors, [], `Desktop pageerror(s): ${desktopPageErrors.join(' | ')}`);
  assert.deepEqual(desktopConsoleErrors, [], `Desktop console error(s): ${desktopConsoleErrors.join(' | ')}`);
  assert.deepEqual(desktopHttpErrors, [], `Desktop HTTP >= 400: ${desktopHttpErrors.join(' | ')}`);

  // Mobile 390x844 overflow checks across ALL routes + screenshot of /dossier
  const mobile = await browser.newPage();
  await mobile.setViewport({ width: 390, height: 844 });
  const mobileErrors = [];
  mobile.on('pageerror', (err) => mobileErrors.push(err.message));

  for (const route of ROUTES) {
    await checkRouteHealth(mobile, route, 'mobile');
    if (route === '/dossier') {
      await mobile.screenshot({ path: '.100x/shots/task-6-dossier-mobile.png', fullPage: true });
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
