# FRONTIER SOURCECORE — LIMITATIONS AND ROADMAP

Everything below is a real gap in the shipped feature, stated so a reader does not have to
discover it.

## Scope limitations

1. **Two capsules, not four.** The vault shows four reactor bays; only RaceMind's
   `undercut.py` and Live F1's `dedup.py` execute. Sentinel AI and VyaparPulse are marked
   `SOURCE ONLY` / `NOT PROMOTED` with a stated reason and next step. No result, button or
   reference vector exists for them.
2. **One function per project.** Executing `analyze()` proves the numerical strategy logic
   is real code; it does not prove the RaceMind telemetry backend, its API, or its data
   pipeline. Same for the deduplicator versus the Live F1 ingestion stack.
3. **Standard library only.** VyaparPulse's `ml2/evaluation/metrics.py` imports NumPy and
   therefore cannot run in this runtime. Adding NumPy means pinning and auditing a package
   layer, not flipping a flag.
4. **Synthetic, bounded fixtures.** Approved inputs are small and curated: 8 RaceMind
   number triples, 5 Live F1 event sequences capped at 8 events. The upstream eviction test
   uses 150 keys at capacity 100; the capsule mirrors the semantics at readable scale.
5. **No free-form input.** A visitor cannot type an arbitrary Python expression or an
   arbitrary event stream. Parameters are bounded numbers inside a manifest, and everything
   else is a fixed fixture. That is a deliberate security and honesty decision, but it does
   make the vault an experiment bench rather than a playground.
6. **No persistence.** Results and proof reports live in React state; reloading clears
   them. There is no server, so there is no history, no share link for a run, and no
   comparison across visitors.

## Verification limitations

7. **Python versions differ between the two sides.** Native vectors come from CPython
   3.15.1; the browser runs 3.13.2. All 13 approved fixtures agree to `1e-9`, but that is
   evidence about these fixtures, not a general guarantee across arbitrary inputs.
8. **RaceMind has no upstream test.** The expectation set for that capsule was built here;
   it is an independent native run of the original module, not an upstream assertion.
9. **Live F1 has no licence file** at the pinned commit. The manifest records
   `NOASSERTION` and the page says so; redistribution rests on authorship, not on a grant.
10. **CDN trust.** Pyodide is loaded from jsDelivr at a pinned version without subresource
    integrity. A compromised or unavailable CDN breaks the feature; the failure is visible
    (a runtime error, no result) rather than silent.
11. **No assistive-technology acceptance.** Keyboard focus, live regions and landmarks are
    implemented and inspected, but no screen-reader session was run, and no 400% reflow
    audit of this page was performed.
12. **Single-machine performance.** The 8.3 s cold start is one desktop measurement with a
    warm HTTP cache. No throttled or mobile number exists.

## Roadmap, in the order that adds the most evidence per unit of risk

1. **Promote a Sentinel AI rule.** Pick one deterministic detection rule, audit its event
   contract and any upstream tests, write synthetic fixtures, and promote it through the
   same pipeline — no new runtime work required, only audit and vectors.
2. **Add the NumPy package layer** with an explicit pin, then promote VyaparPulse's metrics
   module and its MAE/RMSE fixtures. This turns "cannot run" into an audited dependency
   declaration.
3. **Attach SRI or self-host the Pyodide assets** so the runtime download is integrity
   checked, removing limitation 10.
4. **Add a shareable proof report** (URL-encoded or statically generated per fixture) so a
   recruiter can open a specific verified run without executing it — clearly labelled as a
   report of a past browser run, not a live execution.
5. **Broaden each capsule's fixture set** toward upstream test coverage, especially the
   150-key eviction case, to make the expectation set closer to the project's own tests.
6. **Record a screen-reader and 400% reflow pass** for this page, then update
   `docs/SOURCECORE_INTERFACE_AND_ACCESSIBILITY.md` from "not verified" to measured.

Not on the roadmap, because they would weaken the feature: a Python REPL, arbitrary source
submission, installing packages at runtime, or a JavaScript "equivalent" shown when the
runtime fails.
