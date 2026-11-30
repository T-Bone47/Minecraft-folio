# FRONTIER SOURCECORE — SOURCE INTEGRITY

Every executable capsule pins a full commit SHA and a sha256 digest of the exact packaged
bytes. This document records what was audited, what the digests are, and what the digests
do **not** prove.

## What a digest proves, and what it does not

A sha256 in the manifest proves the bundled file is the file that was reviewed: if
someone edits `lib/sourcecore/capsules/.../undercut.py`, the build fails closed and the
UI blocks execution. It does **not** prove the file came from the public repository.

Origin is evidenced separately and is meant to be checked by a reader:

1. the full 40-character commit SHA in the manifest,
2. the "view original source at commit" permalink rendered beside the digest
   (`sourcePermalink()` in `lib/sourcecore/capsuleRegistry.ts`),
3. the digest being reproducible from that permalink with `sha256sum`.

## Capsule 1 — RaceMind AI `undercut.py`

| Field | Value |
| --- | --- |
| Repository | `https://github.com/T-Bone47/RaceMind-AI` |
| Commit | `850d3c97e4fdf4aa37112efdde2e1eb7bfbd992d` |
| Path | `backend/strategy/undercut.py` |
| sha256 | `da418ddf5dad3a1dcb7d7aac6d477f3c305cd9675b2c23d4e46d79bd29317b34` |
| Licence at that commit | MIT (`LICENSE`) |
| Imports | `__future__`, `dataclasses` — standard library only |
| Upstream test coverage | **None.** A code search of the repository at this commit found no test importing `backend/strategy/undercut.py`. |

Because upstream has no test for this function, the capsule's expectation set was built
here: 8 approved fixtures executed with the system CPython interpreter through the same
adapter, committed as `lib/sourcecore/generated/referenceVectors.json`. The missing
upstream test is stated on the page in the "test evidence" tab rather than being papered
over with an unrelated test.

## Capsule 2 — Live F1 Intelligence `dedup.py`

| Field | Value |
| --- | --- |
| Repository | `https://github.com/T-Bone47/live-f1-intelligence` |
| Commit | `975836a2df0e50f9d8be25005ad010168241f985` |
| Path | `backend/app/analysis/common/dedup.py` |
| sha256 | `68d5d5c6be345157689b72ff6cd0aa0c35b6efd22d793d51d8b998b9d5db9025` |
| Licence at that commit | **No `LICENSE` file exists** (`SPDX: NOASSERTION` in the manifest) |
| Imports | `__future__`, `collections.OrderedDict` — standard library only |
| Upstream test coverage | `backend/tests/test_events_engine.py` covers `build_key` format, repeat suppression, and eviction-then-reobservation. |

The missing licence is recorded in the manifest limitations and shown on the page. The
module is quoted from a repository authored by the site owner, and the capsule says so;
it does not claim a licence grant that does not exist.

The `lfd-eviction` fixture mirrors the upstream eviction test's semantics (a key accepted
again after it was pushed out of the bounded cache), scaled down from 150 keys to four so
the trace stays readable. `fixtures.json` records that derivation in `derivedFrom`.

## How the pins are maintained

`lib/sourcecore/pinnedDigests.json` holds one sha256 per packaged path. The three scripts
enforce it:

```bash
npm run sourcecore:build      # verify digests, regenerate generated/sources.ts
npm run sourcecore:reference  # regenerate native vectors (needs local Python)
npm run sourcecore:verify     # build check + native vectors re-run, fail closed
```

`run-native-reference.mjs --check` regenerates the vectors in a temporary directory and
diffs them against the committed file, so a stale expectation set fails CI instead of
silently accepting a different answer.

## Changing a pinned module

The order is fixed, and skipping a step breaks the evidence chain:

1. update the packaged bytes in `lib/sourcecore/capsules/...`,
2. update the commit SHA and digest in `pinnedDigests.json` and the manifest,
3. add or adjust fixtures if the contract changed,
4. `npm run sourcecore:reference` to regenerate native vectors **and review the diff**,
5. `npm run sourcecore:verify`, then re-run the browser capsules and confirm conformance,
6. update `docs/SOURCECORE_CONFORMANCE_MATRIX.md`.

A vector generated from a different commit is refused at runtime rather than compared:
`SourceReactorVault` checks `reference.sourceCommit` and
`reference.sourceDigest` against the manifest and returns `NOT_VERIFIED` if they differ.
