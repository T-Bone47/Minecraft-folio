# FRONTIER SOURCECORE — CONFORMANCE MATRIX

This is the measured evidence for the two shipped capsules, not a template.

## How the comparison works

- **Expected:** `lib/sourcecore/generated/referenceVectors.json`, produced by
  `npm run sourcecore:reference` — the original module executed with local CPython
  **3.15.1** through `lib/sourcecore/py/adapters.py`.
- **Actual:** the original module executed in the browser with Pyodide **0.28.3** /
  CPython **3.13.2** through the *same adapter bytes*.
- **Comparator:** `compareOutputs()` in `lib/sourcecore/conformance.ts`. Numbers pass
  within `1e-9`; booleans and strings must match exactly; arrays must match in length and
  element-wise; unexpected extra fields fail. The tolerance is far below the two-decimal
  rounding the modules themselves apply, so it cannot mask drift. Divergences are listed
  field by field and never suppressed.

## Browser run results — 13 / 13 fixtures PASS

Measured on the local production build (`next build` + `next start`) in the packaged
Chromium browser, one run per fixture, on 2026-11-28.

### RaceMind AI — `backend/strategy/undercut.py` @ `850d3c9`

| Fixture | Input (gap s / advantage s per lap / laps) | Output | Conformance | Execution |
| --- | --- | --- | --- | --- |
| `rm-baseline` | 2.4 / 0.6 / 5 | viable, margin 0.6, gain 3 | PASS | 21.6 ms |
| `rm-tight-margin` | 1.9 / 0.5 / 4 | viable, margin 0.1, gain 2 | PASS | 36.5 ms |
| `rm-not-viable` | 3.5 / 0.4 / 6 | not viable, margin −1.1, gain 2.4 | PASS | 26.9 ms |
| `rm-zero-gap` | 0.0 / 0.45 / 4 | viable, margin 1.8, gain 1.8 | PASS | 16.6 ms |
| `rm-zero-advantage` | 1.5 / 0.0 / 6 | not viable, margin −1.5, gain 0 | PASS | 16.8 ms |
| `rm-zero-laps` | 2.0 / 0.8 / 0 | not viable, margin −2, gain 0 | PASS | 15.4 ms |
| `rm-large-bounded` | 12.0 / 1.75 / 20 | viable, margin 23, gain 35 | PASS | 20.2 ms |
| `rm-precision` | 0.1 / 0.333 / 3 | viable, margin 0.9, gain 1 | PASS | 24.6 ms |

### Live F1 Intelligence — `backend/app/analysis/common/dedup.py` @ `975836a`

| Fixture | Capacity / events | Output | Conformance | Execution |
| --- | --- | --- | --- | --- |
| `lfd-basic` | 3 / 4 | 4 incoming, 3 unique, 1 duplicate (rate 0.25), cache 3 | PASS | 15.3 ms |
| `lfd-eviction` | 2 / 4 | 4 unique, 0 duplicates, cache 2, re-observed after eviction | PASS | 15.0 ms |
| `lfd-capacity-one` | 1 / 3 | 1 unique, 2 duplicates (rate 0.667), cache 1 | PASS | 25.2 ms |
| `lfd-ordering` | 3 / 5 | 3 unique, 2 duplicates (rate 0.4), cache 3 | PASS | 38.6 ms |
| `lfd-full-cache` | 4 / 8 | 6 unique, 2 duplicates (rate 0.25), cache 4 | PASS | 12.3 ms |

Full outputs, including the per-event trace with `key`, `is_duplicate` and `cache_size`,
are in `referenceVectors.json` and are visible in the browser after a run.

## The two results worth reading

**Eviction is real, not described.** `lfd-eviction` at capacity 2 sends
`PURPLE_SECTOR|1|S2|L5`, `PACE_DROP|4|W5|BUCKET3`, `PIT_ENTRY|16|L32`, then
`PURPLE_SECTOR|1|S2|L5` again. The fourth event returns `is_duplicate: false` and
`evicted_and_reobserved` names the key: the third insertion pushed it out of the
`OrderedDict`, exactly as the upstream `popitem(last=False)` does. This mirrors the
upstream test that accepts `k0` again after `k149` displaced it.

**Rounding behaves.** `rm-precision` sends `0.333 × 3 = 0.999` against a `0.1` gap. The
module returns `margin_s: 0.9` and `is_viable: true` because `analyze()` rounds to two
decimals — the guaranteed one-decimal margin from the fixture description. A
JavaScript port that forgot the rounding would report `0.899` and still claim `true`, but
the comparison would catch the difference.

## A real bug found by running it

The first browser execution of `livef1-dedup` failed before any Python ran:

```
EXECUTION FAILED
Event identity must not contain the key separator "|"
```

The message came from this repository's own fixture validator
(`lib/sourcecore/fixtureRegistry.ts`), which rejected `|` anywhere in an event — but
upstream identities are pipe-delimited by contract (`2025-monza-race|PURPLE_SECTOR|1|S2|L5`).
The native reference run never exercised the validator, so only the browser path exposed
it. The rule was narrowed to the session and type segments, control characters are still
rejected, and `tests/sourcecore.test.ts` now asserts both:

```ts
assert.ok(validateEvents([{ sessionId: "s", eventType: "T", identity: "a\nb" }]));
// Upstream identities are pipe-delimited ("1|S2|L5"), so they must be accepted.
assert.equal(validateEvents([{ sessionId: "s", eventType: "T", identity: "1|S2|L5" }]), null);
```

This is the failure mode the whole feature exists to make visible: without a browser run,
the capsule would have shipped looking verified and failing on first use.

## Reproducing

```bash
npm run sourcecore:verify   # digests + native vectors must be reproducible
npm test                    # 186 tests, 19 of them SourceCore
npm run build && npx next start -H 127.0.0.1 -p 3119
# open http://127.0.0.1:3119/sourcecore/racemind-undercut and /sourcecore/livef1-dedup
```

Native regeneration requires a local CPython: `SOURCECORE_PYTHON` overrides the binary
(`python` on Windows, `python3` elsewhere). The committed vectors were produced with
3.15.1 and the check compares byte-for-byte, so a different interpreter that formats
floats differently will fail `--check` loudly rather than pass quietly.
