import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

test("primary navigation declares landmark label, current page, and drawer state", () => {
  const nav = fs.readFileSync(
    path.resolve(process.cwd(), "components/navigation/PortfolioNav.tsx"),
    "utf-8"
  );
  assert.ok(nav.includes('aria-label="Primary navigation"'));
  assert.ok(nav.includes("aria-current="));
  assert.ok(nav.includes("aria-expanded={mobileOpen}"));
  assert.ok(nav.includes('aria-controls="mobile-nav-drawer"'));
});

test("skip-to-main target exists on key portfolio routes", () => {
  const layout = fs.readFileSync(path.resolve(process.cwd(), "app/layout.tsx"), "utf-8");
  assert.ok(layout.includes('href="#main-content"'));

  const pages = [
    "app/page.tsx",
    "app/recruiter/page.tsx",
    "app/summary/page.tsx",
    "app/contact/page.tsx",
    "app/work/page.tsx",
    "app/work/[slug]/page.tsx",
    "app/experience/page.tsx",
    "app/about/page.tsx",
    "app/cli/page.tsx",
    "app/roleforge/page.tsx",
    "app/dossier/page.tsx",
    "components/handoff/HandoffPage.tsx",
    "components/profile/ProfileSpawn.tsx",
  ];

  for (const file of pages) {
    const content = fs.readFileSync(path.resolve(process.cwd(), file), "utf-8");
    assert.ok(content.includes('id="main-content"'), `${file} must expose #main-content`);
  }
});

test("Quake CLI modal declares dialog semantics and avoids empty Tab keyboard trap", () => {
  const globalCli = fs.readFileSync(
    path.resolve(process.cwd(), "components/cli/GlobalQuakeTerminal.tsx"),
    "utf-8"
  );
  assert.ok(globalCli.includes('role="dialog"'));
  assert.ok(globalCli.includes('aria-modal="true"'));

  const terminal = fs.readFileSync(
    path.resolve(process.cwd(), "components/cli/TerminalWindow.tsx"),
    "utf-8"
  );
  assert.ok(terminal.includes('aria-label="Engineering shell command input"'));
  // Tab completion may only swallow Tab when a command actually matches, and never on Shift+Tab.
  assert.match(terminal, /e\.key === "Tab"[\s\S]{0,160}if \(e\.shiftKey\) return;/);
  assert.match(terminal, /if \(matches\.length === 0\) return;\s*e\.preventDefault\(\)/);
});

test("skip link is the first focusable element in the document", () => {
  const layout = fs.readFileSync(path.resolve(process.cwd(), "app/layout.tsx"), "utf-8");
  const skip = layout.indexOf('href="#main-content"');
  assert.ok(skip > -1, "layout must render the skip link");
  for (const marker of ["<MinecraftAtmosphere", "<CursorTelemetryFX", "<GlobalQuakeTerminal"]) {
    assert.ok(skip < layout.indexOf(marker), `skip link must come before ${marker}`);
  }
});

test("Quake CLI dialog keeps Tab focus inside the dialog", () => {
  const globalCli = fs.readFileSync(
    path.resolve(process.cwd(), "components/cli/GlobalQuakeTerminal.tsx"),
    "utf-8"
  );
  assert.ok(globalCli.includes("dialogRef"), "dialog needs a ref to scope focus");
  assert.match(globalCli, /e\.key !== "Tab"/);
  assert.ok(globalCli.includes("node.contains(active)"), "focus outside the dialog must be pulled back in");
});

test("home and roleforge do not skip heading levels", () => {
  const home = fs.readFileSync(path.resolve(process.cwd(), "app/page.tsx"), "utf-8");
  assert.ok(!home.includes("<h4"), "home page should not jump from h2 to h4");

  const selector = fs.readFileSync(
    path.resolve(process.cwd(), "components/roleforge/RoleSelector.tsx"),
    "utf-8"
  );
  assert.ok(selector.includes("<h2"), "RoleSelector section heading should be h2 under RoleForge h1");
  assert.ok(!selector.includes("<h4"), "RoleSelector preset cards should use h3 under h2");
});
