import { execFileSync, execSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const inputCss = path.resolve('crates/frontier-web/style/tailwind-input.css');
const outputCss = path.resolve('crates/frontier-web/style/generated.css');

function resolveTailwindCli() {
  const localCandidate = path.resolve('node_modules/@tailwindcss/cli/dist/index.mjs');
  if (fs.existsSync(localCandidate)) {
    return localCandidate;
  }

  try {
    const globalRoot = execSync('npm root -g', { encoding: 'utf8' }).trim();
    const globalCandidate = path.join(globalRoot, '@tailwindcss/cli/dist/index.mjs');
    if (fs.existsSync(globalCandidate)) {
      return globalCandidate;
    }
  } catch {
    // Fall through to explicit error below.
  }

  throw new Error(
    'Unable to locate @tailwindcss/cli/dist/index.mjs locally or under `npm root -g`.'
  );
}

const cliPath = resolveTailwindCli();
execFileSync(
  process.execPath,
  [cliPath, '-i', inputCss, '-o', outputCss, '--minify'],
  { stdio: 'inherit' }
);

const stat = fs.statSync(outputCss);
console.log(`Built ${path.relative(process.cwd(), outputCss)} (${stat.size} bytes)`);
