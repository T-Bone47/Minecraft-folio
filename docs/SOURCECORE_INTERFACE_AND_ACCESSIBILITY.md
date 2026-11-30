# FRONTIER SOURCECORE — INTERFACE AND ACCESSIBILITY

## What the page is

`/sourcecore` opens on the first reactor bay; `/sourcecore/<capsule>` is a static route per
capsule. The page is deliberately a console, not a landing page: it states the runtime
phase, the source identity, the contract, the output and the comparison in that order.

Reading order down the page:

1. **Runtime HUD** — phase, Python version, `2 / 4 executable`.
2. **Procedure strip** — `01 SELECT SOURCE … 09 REPLAY OR RESET`, with
   `aria-current="step"` on the active step.
3. **Reactor bays** — two executable capsules and two `SOURCE ONLY` candidates. The
   candidates are `<div>` elements with an explanatory `aria-label` ("source inspection
   only, not executable"), never buttons, so nothing invites a click that does nothing.
4. **Configure experiment** — approved fixture select plus bounded numeric inputs, each
   showing its approved range and the note that out-of-range values are rejected, not
   clamped. Every numeric input also has a linked slider; both write the same state.
5. **Source reactor** — execution mode chip, verification chip, repository link,
   execution contract (`analyze()` · adapter `run_undercut`, Python version, stdlib
   imports), packaged-digest statement, Execute / Cancel / Reset, live status.
6. **Actual output** — pretty-printed JSON from the worker, with execution id, elapsed ms
   and environment string.
7. **Native / browser conformance** — `CONFORMANCE PASS` (or `FAIL`, or `NOT VERIFIED`)
   plus the field-by-field table.
8. **Proof report** — source identity, mode, input, output, reference, comparison,
   environment, limitations, permalinks.
9. **Original source viewer** — three tabs (original module / approved adapter / test
   evidence), the sha256 of the packaged bytes, and the permalink at the pinned commit.

## Honest states

Every state that can appear has copy that says what is actually true:

| State | Copy |
| --- | --- |
| Before any run | "No Python has been downloaded. The runtime loads only when you execute." |
| Loading | "Downloading WebAssembly Python 0.28.3 runtime" |
| Running | "Invoking the original Python module in the worker" |
| Success | "Execution complete in 134.6 ms · conformance PASS" |
| Module raised | "Execution raised an error inside the original module." with the module's own message |
| Container failed | "Execution failed before a result was produced." |
| Cancel | "Cancellation terminates the worker; the next run cold-starts the runtime." |
| Reset | "Reactor reset. The runtime will cold-start on the next execution." |
| No reference | "No native reference vector exists for this fixture, so conformance cannot be asserted." |
| Stale reference | "The bundled reference vector was produced from a different source revision than this capsule. Conformance is refused rather than approximated." |

There is no success animation that plays before a result exists, and no progress bar that
advances without a real phase change.

## Accessibility

Implemented:

- Semantic landmarks: `<main>`, `<nav>`, `<ol>` procedure with an accessible name,
  `<section aria-labelledby>` for bays and candidates, `<fieldset>/<legend>` for the
  fixture select and the bounded inputs.
- Live regions: `role="status" aria-live="polite"` on the HUD phase and the console status,
  `role="alert"` on execution errors. A screen reader hears phase changes and failures
  without polling the page.
- The source viewer is a real tab set: `role="tablist"`, `role="tab"` with `aria-selected`,
  `role="tabpanel"` with `aria-labelledby`.
- Visible focus: every interactive element carries
  `focus-visible:outline focus-visible:outline-2 focus-visible:outline-cyan-300`.
- Disabled controls are real `disabled` attributes (Cancel is disabled when not running,
  Execute while running), not click-blocked divs.
- Colour is never the only signal: conformance shows the word `PASS`/`FAIL` next to the
  lamp colour, and the mode chips are text.

Not verified:

- No screen-reader walkthrough was performed (NVDA/JAWS/VoiceOver untested).
- No zoom or 400% reflow audit of this page specifically.
- The numeric sliders rely on native `input[type=range]` keyboard behaviour, including
  arrow keys, which was not exercised with assistive technology.

The feature inherits the site's existing reduced-motion handling; SourceCore itself adds
no looping animation of its own — the lamps change state, they do not pulse.

## Visual language

The vault uses the site's existing voxel panel primitives (`VoxelPanel`, deepslate
material, redstone/emerald/cyan lamps) so it reads as part of the same world rather than a
bolted-on dashboard. Accent per capsule: racing-red for RaceMind, telemetry-cyan for
Live F1, amber for the un-promoted Sentinel reactor, green for VyaparPulse.

Not viewed in this build: no screenshots of the page at multiple breakpoints were taken
during the verification pass; the layout was checked at desktop width in the browser used
for the conformance runs.
