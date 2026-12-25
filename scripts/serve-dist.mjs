#!/usr/bin/env node
/**
 * Local static server for `dist/` that honors `vercel.json` redirects,
 * query-aware rewrites, headers, and static 404.html handling.
 *
 * Usage:
 *   node scripts/serve-dist.mjs [port] [--dist dist]
 */

import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.wasm': 'application/wasm',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon',
  '.pdf': 'application/pdf',
  '.txt': 'text/plain; charset=utf-8',
  '.xml': 'application/xml; charset=utf-8',
  '.woff2': 'font/woff2',
};

function patternToRegex(source) {
  if (source === '/(.*)') return /^\/.*$/;
  let rx = '^';
  let i = 0;
  while (i < source.length) {
    if (source.startsWith('/:path*', i)) {
      rx += '(?:/.*)?';
      i += '/:path*'.length;
    } else if (source[i] === ':') {
      i += 1;
      while (i < source.length && /[A-Za-z0-9_]/.test(source[i])) i += 1;
      rx += '[^/]+';
    } else {
      const ch = source[i];
      rx += ch.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
      i += 1;
    }
  }
  rx += '$';
  return new RegExp(rx);
}

function hasMatches(hasRules, url) {
  if (!hasRules || hasRules.length === 0) return true;
  return hasRules.every((rule) => {
    if (rule.type === 'query') {
      const val = url.searchParams.get(rule.key);
      return rule.value === undefined ? val !== null : val === rule.value;
    }
    return false;
  });
}

function resolveStaticFile(distDir, pathname) {
  const safeRel = path.normalize(decodeURIComponent(pathname)).replace(/^(\.\.[/\\])+/, '');
  const trimmed = safeRel.replace(/^[/\\]+/, '');
  if (!trimmed) {
    const idx = path.join(distDir, 'index.html');
    return fs.existsSync(idx) && fs.statSync(idx).isFile() ? idx : null;
  }
  const direct = path.join(distDir, trimmed);
  if (fs.existsSync(direct)) {
    const st = fs.statSync(direct);
    if (st.isFile()) return direct;
    if (st.isDirectory()) {
      const idx = path.join(direct, 'index.html');
      if (fs.existsSync(idx) && fs.statSync(idx).isFile()) return idx;
    }
  }
  return null;
}

export function startVercelStaticServer({
  distDir = path.resolve('dist'),
  vercelJsonPath = path.resolve('vercel.json'),
  port = 0,
  host = '127.0.0.1',
} = {}) {
  const vercelCfg = fs.existsSync(vercelJsonPath)
    ? JSON.parse(fs.readFileSync(vercelJsonPath, 'utf8'))
    : { redirects: [], rewrites: [], headers: [] };

  const redirects = (vercelCfg.redirects ?? []).map((r) => ({
    ...r,
    regex: patternToRegex(r.source),
  }));
  const rewrites = (vercelCfg.rewrites ?? []).map((r) => ({
    ...r,
    regex: patternToRegex(r.source),
  }));
  const headerRules = (vercelCfg.headers ?? []).map((r) => ({
    ...r,
    regex: patternToRegex(r.source),
  }));

  function applyHeaders(res, pathname) {
    for (const rule of headerRules) {
      if (rule.regex.test(pathname)) {
        for (const h of rule.headers ?? []) {
          res.setHeader(h.key, h.value);
        }
      }
    }
  }

  return new Promise((resolve, reject) => {
    const server = http.createServer((req, res) => {
      const url = new URL(req.url ?? '/', `http://${host}`);
      const pathname = url.pathname.length > 1 ? url.pathname.replace(/\/+$/, '') : url.pathname;

      // 1. Mock unconfigured mail relay endpoint cleanly on local preview so /contact behaves honestly
      if (pathname === '/api/contact' && req.method === 'POST') {
        applyHeaders(res, pathname);
        res.writeHead(503, { 'Content-Type': 'application/json; charset=utf-8' });
        res.end(
          JSON.stringify({
            ok: false,
            message: 'Mail relay is not configured on this local static preview.',
            fallback: 'mailto:dreamteamoliver@gmail.com?subject=Portfolio%20enquiry',
            email: 'dreamteamoliver@gmail.com',
            linkedin: 'https://www.linkedin.com/in/asish-oliver-56b454324',
          })
        );
        return;
      }

      // 2. Permanent / temporary redirects from vercel.json
      for (const r of redirects) {
        if (r.regex.test(pathname) && hasMatches(r.has, url)) {
          applyHeaders(res, pathname);
          res.writeHead(r.permanent ? 308 : 307, { Location: r.destination });
          res.end();
          return;
        }
      }

      // 3. Explicit query-bearing rewrites take precedence (e.g. /recruiter?role=ai-ml)
      let filePath = null;
      for (const r of rewrites) {
        if (r.has && r.has.length > 0 && r.regex.test(pathname) && hasMatches(r.has, url)) {
          filePath = resolveStaticFile(distDir, r.destination);
          break;
        }
      }

      // 4. Static files directly inside dist/
      if (!filePath) {
        filePath = resolveStaticFile(distDir, pathname);
      }

      // 5. Path rewrites without `has` conditions
      if (!filePath) {
        for (const r of rewrites) {
          if ((!r.has || r.has.length === 0) && r.regex.test(pathname)) {
            filePath = resolveStaticFile(distDir, r.destination);
            if (filePath) break;
          }
        }
      }

      const status = filePath ? 200 : 404;
      if (!filePath) {
        const nf = path.join(distDir, '404.html');
        filePath = fs.existsSync(nf) ? nf : null;
      }

      applyHeaders(res, pathname);
      if (filePath) {
        const ext = path.extname(filePath).toLowerCase();
        if (!res.getHeader('Content-Type')) {
          res.setHeader('Content-Type', MIME_TYPES[ext] ?? 'application/octet-stream');
        }
        res.writeHead(status);
        fs.createReadStream(filePath).pipe(res);
      } else {
        res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' });
        res.end('Not Found');
      }
    });

    server.on('error', reject);
    server.listen(port, host, () => {
      const addr = server.address();
      resolve({
        server,
        host,
        port: addr.port,
        url: `http://${host}:${addr.port}`,
      });
    });
  });
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const args = process.argv.slice(2);
  let port = 0;
  let distDir = path.resolve('dist');
  for (let i = 0; i < args.length; i += 1) {
    if (args[i] === '--dist' && args[i + 1]) {
      distDir = path.resolve(args[i + 1]);
      i += 1;
    } else if (/^\d+$/.test(args[i])) {
      port = Number(args[i]);
    }
  }
  const srv = await startVercelStaticServer({ distDir, port });
  console.log(`Serving ${distDir} with vercel.json rules at ${srv.url}`);
  const shutdown = () => srv.server.close(() => process.exit(0));
  process.on('SIGINT', shutdown);
  process.on('SIGTERM', shutdown);
}
