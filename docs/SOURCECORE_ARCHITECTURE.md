# FRONTIER SOURCECORE — ARCHITECTURE

SourceCore is a reactor vault that executes **original, pinned Python modules** from
this engineer's own repositories inside the browser, then compares the browser result
against a native Python reference for the same input.

It is not a JavaScript re-implementation of an algorithm, and it is not a recorded
replay dressed up as execution. The bytes that run in the browser are the bytes that
were audited, and the comparison is shown field by field, including when it fails.

## The honesty contract

Four labels are used everywhere (types in `lib/sourcecore/types.ts`), and the UI renders
the label it is given rather than inferring one:

| Execution mode | Meaning |
| --- | --- |
| `ORIGINAL_BROWSER` | The original source file runs in the browser Python runtime during your visit. Both shipped capsules use this. |
| `ORIGINAL_CI_REPLAY` | A stored CI result is replayed. **Not implemented and not used.** |
| `VERIFIED_PORT` | A port in another language, checked against the original. **Not implemented and not used.** |
| `EDUCATIONAL_RECONSTRUCTION` | A teaching re-implementation. **Not implemented and not used.** |
| `SOURCE_ONLY` | Source is displayed for inspection; nothing executes. Used for Sentinel AI and VyaparPulse. |

Verification state (`VERIFIED`, `PARTIAL`, `STALE`, `FAILED`, `UNAVAILABLE`) is stored
per capsule and is independent of the execution mode, so "it ran" and "it matched" are
never the same claim.

## Request path

```
visitor clicks EXECUTE
    └── components/sourcecore/SourceReactorVault.tsx
          ├── coerceParameters()            bounds-checked, rejects out-of-range input
          ├── verifyCapsuleIntegrity()      sha256 of packaged bytes vs pinned digest
          └── SourceCoreRuntimeClient       lib/sourcecore/runtimeController.ts
                └── new Worker(workers/sourcecore-python.worker.ts)   (lazy, once)
                      ├── importScripts(jsDelivr pyodide@0.28.3)
                      ├── exec(original module bytes from the compiled bundle)
                      ├── exec(approved adapter bytes)  ← byte-identical to native harness
                      └── dispatch(capsuleId, mod, params_json, events_json) → JSON
    └── compareOutputs(browserOutput, nativeReference)   lib/sourcecore/conformance.ts
          └── ConformanceViewer + ProofReportView
```

Nothing in the pipeline may substitute a JavaScript implementation for a failed
Python run. If the runtime cannot load, the panel says so and the run ends in an error
state with no result.

## The single adapter

`lib/sourcecore/py/adapters.py` is one file, used by both runtimes:

- `scripts/sourcecore/run-native-reference.mjs` imports it as a module with the system
  CPython interpreter to generate the reference vectors;
- `scripts/sourcecore/build-capsules.mjs` inlines its exact bytes into
  `lib/sourcecore/generated/sources.ts`, which the worker `exec`s.

The adapter may only construct the module's input object, call the approved entry
point, and serialise the result. It contains no algorithm. Because both sides run the
same adapter text, a divergence in conformance can only come from the module itself or
from the Python runtime — never from two hand-written harnesses drifting apart.

## Capsule model

A capsule is a manifest plus packaged source plus fixtures plus reference vectors:

| Artifact | Location |
| --- | --- |
| Manifest (commit SHA, digests, bounds, limitations, licence) | `lib/sourcecore/capsuleRegistry.ts` |
| Structural validation of that manifest at runtime | `lib/sourcecore/capsuleSchema.ts` |
| Audited source bytes | `lib/sourcecore/capsules/<capsule>/` |
| Pinned sha256 per file | `lib/sourcecore/pinnedDigests.json` |
| Approved fixtures | `lib/sourcecore/fixtures.json` |
| Compiled bundle (source + adapter) | `lib/sourcecore/generated/sources.ts` |
| Native reference vectors | `lib/sourcecore/generated/referenceVectors.json` |
| Proof report builder | `lib/sourcecore/proofReport.ts` |
| Evidence links | `lib/sourcecore/evidenceAdapter.ts` |

Manifests are validated structurally at import time, not merely typed: an invalid
manifest throws `CapsuleSchemaError` with the specific issues, which fails the build
rather than shipping a capsule with, for example, a short commit SHA or a missing
digest.

## Shipped capsules

| Capsule | Project | Module | Entry point |
| --- | --- | --- | --- |
| `racemind-undercut` | RaceMind AI | `backend/strategy/undercut.py` | `analyze()` |
| `livef1-dedup` | Live F1 Intelligence | `backend/app/analysis/common/dedup.py` | `EventDeduplicator.is_duplicate()` |

Two further reactors are displayed as **candidate reactors, not promoted**: Sentinel AI's
detection rules (contracts not audited) and VyaparPulse's forecast metrics (imports
NumPy; the runtime is standard-library only). They have no run control and show no
results. See `docs/SOURCECORE_LIMITATIONS_AND_ROADMAP.md`.

## Pages

| Route | File | Behaviour |
| --- | --- | --- |
| `/sourcecore` | `app/sourcecore/page.tsx` | Vault overview, defaults to the first capsule |
| `/sourcecore/[capsule]` | `app/sourcecore/[capsule]/page.tsx` | One reactor bay, statically generated per capsule |

Both routes are statically prerendered (`●` in the Next build output). Multiverse project
pages link into the matching capsule through `capsulesForProject()` /
`capsuleHref()` in `app/multiverse/[slug]/page.tsx`, and the global navigation carries a
`SOURCECORE VAULT` entry.

## Client component map

| Component | Responsibility |
| --- | --- |
| `SourceReactorVault` | State machine: capsule, fixture, parameters, runtime phase, result, proof report |
| `SourceCoreHUD` | Runtime phase, Python version, capsule counts |
| `CapsuleSelector` | The four reactor bays (two executable, two display-only) |
| `CapsuleParameterPanel` | Approved fixtures and bounded numeric inputs |
| `ExecutionConsole` | Execute / cancel / reset, live status, actual output |
| `ConformanceViewer` | Field-by-field native vs browser comparison |
| `ProofReportView` | Downloadable proof report |
| `OriginalSourceViewer` | Original module, approved adapter, upstream test evidence, sha256 |

## Deliberate non-goals

No Python REPL, no visitor-supplied Python, no package installation, no fetching source
from a repository URL at runtime, no server-side execution, no stored history of visitor
runs, no secrets in the client. The worker is a lifecycle and scheduling boundary, not a
security sandbox for hostile code — which is exactly why only audited source is compiled
into it.
