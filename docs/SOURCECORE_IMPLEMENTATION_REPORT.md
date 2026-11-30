# FRONTIER SOURCECORE — IMPLEMENTATION REPORT

Date: 2026-11-28
Branch: `feat/frontier-sourcecore` (not merged, not deployed)
Base: `d943caf` on `main`

## Verdict

**GO for the two shipped capsules. NO-GO for the two candidate reactors, which are
displayed as source-only by design.**

The vault executes the original RaceMind AI and Live F1 Intelligence Python modules in the
browser, compares each result against a native CPython reference through the same adapter,
and passes 13/13 approved fixtures. Nothing is claimed that was not measured.

## What was built

| Area | Files |
| --- | --- |
| Capsule registry + runtime schema | `lib/sourcecore/capsuleRegistry.ts`, `capsuleSchema.ts`, `pinnedDigests.json` |
| Domain types | `lib/sourcecore/types.ts` |
| Packaged source | `lib/sourcecore/capsules/racemind-undercut/undercut.py`, `lib/sourcecore/capsules/livef1-dedup/dedup.py` |
| Approved adapter | `lib/sourcecore/py/adapters.py` |
| Generated artifacts | `lib/sourcecore/generated/sources.ts`, `lib/sourcecore/generated/referenceVectors.json` |
| Fixtures | `lib/sourcecore/fixtures.json`, `fixtureRegistry.ts` |
| Integrity | `lib/sourcecore/sourceIntegrity.ts`, `scripts/sourcecore/*.mjs` |
| Runtime | `workers/sourcecore-python.worker.ts`, `lib/sourcecore/runtimeController.ts`, `workerProtocol.ts` |
| Comparison + evidence | `lib/sourcecore/conformance.ts`, `referenceVectors.ts`, `proofReport.ts`, `evidenceAdapter.ts` |
| UI | `components/sourcecore/*` (8 components), `app/sourcecore/page.tsx`, `app/sourcecore/[capsule]/page.tsx` |
| Site integration | `components/navigation/PortfolioNav.tsx` (`SOURCECORE VAULT`), `app/multiverse/[slug]/page.tsx` (capsule CTA per project) |
| Tests | `tests/sourcecore.test.ts` (19 tests) |
| Scripts | `package.json`: `sourcecore:build`, `sourcecore:reference`, `sourcecore:verify` |

## Verification performed

| Check | Command | Result |
| --- | --- | --- |
| TypeScript | `npx tsc --noEmit` | exit 0 |
| Unit tests | `npm test` | 186 / 186 pass (19 SourceCore) |
| Production build | `npm run build` | exit 0; `/sourcecore` and both capsule routes prerendered |
| Capsule integrity | `node scripts/sourcecore/verify-capsules.mjs` | pinned digests match; native vectors reproducible |
| Real browser, RaceMind | `/sourcecore/racemind-undercut` | `SUCCESS`, `CONFORMANCE PASS`, 8/8 fixtures |
| Real browser, Live F1 | `/sourcecore/livef1-dedup` | `SUCCESS`, `CONFORMANCE PASS`, 5/5 fixtures |

Browser runs were performed on the production build served from
`http://127.0.0.1:3119`, in the packaged Chromium browser, by pressing the real Execute
control and reading the rendered result — not by calling the worker directly.

## Two defects found by real execution, both fixed

1. **Worker boot deadlock.** The main thread waited for `runtime-status: ready` while the
   worker waited for a `run` message before loading Pyodide. The worker now boots on
   start behind a single `setTimeout(0)` and the run handler awaits the same promise.
   Without this, every first run would have hung to the 180 s init timeout.
2. **Over-strict fixture validation.** The Live F1 capsule failed with
   `Event identity must not contain the key separator "|"` before any Python ran, because
   this repository's validator rejected `|` in event identities while upstream identities
   are pipe-delimited by contract. The rule now applies only to the session and type
   segments, control characters are still rejected, and a regression assertion was added.

Both were invisible to unit tests and to the native reference run. That is the argument for
having the browser path at all.

## Honest position on each capsule

| | RaceMind AI `undercut.py` | Live F1 `dedup.py` |
| --- | --- | --- |
| Mode | `ORIGINAL_BROWSER` | `ORIGINAL_BROWSER` |
| State | `VERIFIED` (13/13 across both capsules) | `VERIFIED` |
| Commit pinned | `850d3c97…` | `975836a2…` |
| Digest verified in browser | yes | yes |
| Upstream test | **none exists** — stated on the page | `backend/tests/test_events_engine.py` |
| Licence | MIT | **no LICENSE file** — stated on the page |
| Known model gaps | pit-loss cancels out, no warm-up/traffic/SC modelling, 2-decimal rounding | one class only, synthetic sequences, capacity clamped to 1–8 |

## What is not done

- Sentinel AI and VyaparPulse remain `SOURCE_ONLY` candidates with no execution path.
- No deployment was performed and nothing was pushed or merged; `main` is untouched.
- No screenshots at multiple breakpoints, no screen-reader session, no Lighthouse run.
- No mobile or throttled-device performance measurement.

See `docs/SOURCECORE_LIMITATIONS_AND_ROADMAP.md` for the full list and the next steps.

## Reading order for a reviewer

1. `docs/SOURCECORE_ARCHITECTURE.md` — how the pieces fit and what the labels mean.
2. `docs/SOURCECORE_SOURCE_INTEGRITY.md` — commits, digests, licences, upstream tests.
3. `docs/SOURCECORE_RUNTIME_DESIGN.md` — the worker, the bootstrap, the timeouts.
4. `docs/SOURCECORE_CONFORMANCE_MATRIX.md` — the measured 13/13 evidence.
5. `docs/SOURCECORE_SECURITY_MODEL.md` — the boundary, stated without overclaiming.
6. `docs/SOURCECORE_INTERFACE_AND_ACCESSIBILITY.md` — what the page says and what it does not verify.
7. `docs/SOURCECORE_PERFORMANCE.md` — payload and timings.
8. `docs/SOURCECORE_LIMITATIONS_AND_ROADMAP.md` — the gaps.
