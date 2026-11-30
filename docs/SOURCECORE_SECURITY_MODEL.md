# FRONTIER SOURCECORE — SECURITY MODEL

SourceCore runs third-party-authored Python (this engineer's own repositories, but still
code the page did not write at runtime) in a visitor's browser. This document states the
actual boundary, including where it is weaker than a sandbox.

## The stated boundary

> A Web Worker is a scheduling and lifecycle boundary, not a sandbox for hostile code.
> SourceCore executes audited, allowlisted source only.

That sentence is the header of `workers/sourcecore-python.worker.ts`. The design does not
pretend WebAssembly or a worker isolates untrusted code; it removes the ability to supply
untrusted code:

| Attack surface | Status |
| --- | --- |
| Visitor-supplied Python | Not accepted. The worker ignores source text on the message channel; there is no `eval` of page input. |
| Arbitrary capsule IDs | Rejected. `capsuleIds` from the compiled registry is the allowlist; anything else returns `kind: "allowlist"`. |
| Repository URL fetched at runtime | None. Source is compiled into the bundle by `build-capsules.mjs`; there is no `fetch()` of source in the worker. |
| Package installation | None. No `micropip`, no `loadPackage`; the modules import only `__future__`, `dataclasses` and `collections.OrderedDict`. |
| Filesystem access | None. Nothing mounts a filesystem; the runtime is in-memory. |
| Network access from Python | None used. The only network request is the pinned Pyodide distribution itself. |
| Secrets | None in the client. No API keys, no tokens, no analytics identifiers in this feature. |
| Server-side execution | None. Every run is in the visitor's browser; no visitor input reaches a backend. |
| Persistence of visitor runs | None. Results live in React state and disappear on reload; the proof report is generated client-side. |

## Input validation

Visitor numbers never reach Python unvalidated. `coerceParameters()`
(`lib/sourcecore/capsuleSchema.ts`) rejects non-finite values, non-integers where an
integer is required, and anything outside the manifest's `min`/`max` — it does not clamp:

> Values outside the approved bounds are rejected by the adapter, not clamped. The
> original algorithm is never silently modified.

Event sequences are validated by `validateEvents()`: maximum 8 events, non-empty strings,
96-character limit, no control characters, and no `|` in the session or type segment
(identity is exempt because upstream identities are pipe-delimited). Payload size is
bounded at 2,000,000 characters before anything is compiled.

## Integrity gate

Before a run, `verifyCapsuleIntegrity()` re-computes sha256 over the packaged bytes in the
browser and compares them with the manifest. A mismatch blocks execution with an explicit
message rather than running the wrong code. This is a defence against a corrupted or
tampered bundle; it is not a substitute for the audit trail in
`docs/SOURCECORE_SOURCE_INTEGRITY.md`.

## Supply chain

- Pyodide is pinned to `0.28.3` and loaded from jsDelivr. The version is a constant, not a
  floating tag, but the CDN response itself is not integrity-checked with SRI. This is the
  largest remaining trust assumption in the feature and is recorded in
  `docs/SOURCECORE_LIMITATIONS_AND_ROADMAP.md`.
- No npm dependency was added for this feature; the Python runtime is a runtime asset, not
  a package.
- `generated/sources.ts` is a build artifact with a "do not edit by hand" header, and the
  build refuses to regenerate it from bytes that do not match `pinnedDigests.json`.

## Availability failure modes

| Failure | Behaviour |
| --- | --- |
| CDN blocked or offline | `kind: "runtime"` error, console shows the load failure, no result is displayed |
| Runtime slower than 180 s | Init timeout, run does not proceed |
| Run exceeds 15 s | Timeout, reported as an error, never as a result |
| Integrity mismatch | Execution blocked before the worker is involved |
| No reference vector for a fixture | Conformance `NOT_VERIFIED`, never a fabricated `PASS` |

## Not claimed

No isolation from the rest of the page beyond the worker boundary, no protection against
a compromised CDN, no per-visitor rate limiting (there is no backend to rate-limit), and
no audit of anyone else's code. Only the two pinned modules were audited.
