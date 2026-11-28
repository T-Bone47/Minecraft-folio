# FRONTIER HANDOFF — EVIDENCE POLICY

## 1. Rules

1. **A path without a revision is not evidence.** Every reference pins a full 40-character commit.
2. **A digest in the same bundle is not independent proof of origin.** SourceCore's pinned digests establish integrity
   of the packaged bytes, not who authored them.
3. **File existence is not authorship.** `COMMIT_SUPPORTED` is a weak classification and is labelled as such.
4. **Test existence is not a test result**, and an external project's reported test count is that project's claim.
5. **A label must have a definition.** `PRODUCTION_VERIFIED` was removed from the dossier because nothing defined or
   supported it.
6. **Unknown is a valid answer.** `UNKNOWN` attribution blocks publication instead of being rounded to a plausible
   story.
7. **Retrospective reasoning is labelled.** Reading intent out of code is analysis, not a recorded decision.
8. **Absence is displayed.** Withheld records, unrecorded walkthroughs and missing feedback are shown as such.

## 2. Dossier evidence scale (after repair)

| Level | Meaning |
| --- | --- |
| `PORTFOLIO_MEASURED` | Measured in this repository and reproducible from its test/build output |
| `REPOSITORY_DOCUMENTED` | Asserted by the project's own committed documentation, not reproduced here |
| `UNVERIFIED` | No supporting record was found; displayed only because removing the number would hide the claim |

The repair replaced every `PRODUCTION_VERIFIED`, `BENCHMARK_PROVED` and `CRYPTOGRAPHIC_AUDIT` label. Current examples:

- 213/213 tests — `PORTFOLIO_MEASURED`.
- 60 Hz fixed step — `REPOSITORY_DOCUMENTED`.
- 1.06M events, R² 0.984, 11.4 ms P99, CLS 0.00 — `UNVERIFIED`, with the reason in the subtext.

## 3. Onboarding classifications

| Status | Meaning in this build |
| --- | --- |
| `DOCUMENTATION_ONLY` | Read but not even path-checked |
| `COMMANDS_REVIEWED` | Commands and paths were read and paths resolve; nothing was installed or run |
| `CLEAN_SETUP_VERIFIED` | A clean environment was provisioned and the documented commands succeeded — **not claimed anywhere** |
| `PARTIAL_SETUP_VERIFIED` | Some steps ran — not claimed anywhere |
| `BLOCKED` | A prerequisite is missing, e.g. the absent `.env.example` |
| `REQUIRES_EXTERNAL_SERVICE` | PostgreSQL/Redis or similar must exist before setup can be judged |

Per-command status is separate: `REVIEWED`, `UNVERIFIED`, `BLOCKED`. A blocked command must carry an explanation;
validation enforces that.

## 4. Where claims are checked

| Surface | Check |
| --- | --- |
| Build | `validateHandoffContent()` is available and tests assert zero problems |
| Tests | `tests/handoff.test.ts` (gates and regressions), `tests/dossier.test.ts` (SHAs, canonical repos, levels), `tests/multiverse.test.ts` (full SHA, no verification claim) |
| Browser | `/handoff/*` renders only registry data; no fetch, no localStorage |
| External | Paths were HTTP-checked at pinned commits on 2026-11-28; API rate limits required raw.githubusercontent checks |

## 5. What the audit did not verify

- It did not run any external project's test suite.
- It did not reproduce any external numerical metric.
- It did not confirm EA FC's licence at the pin.
- It did not re-audit Live Pulse or ProofCast short SHAs, which remain suspect.
- It did not perform a screen-reader pass or a multi-device performance measurement.

## 6. Handling a discovered error

1. Do not delete the claim silently; record what it said.
2. Add the corrected value with the evidence that supports it.
3. Add or tighten a test so the shape of the error cannot recur.
4. Disclose the correction in the release notes.

This is the procedure that was applied to the dossier, the Multiverse sources and the mission compiler, and it is what
the Code Review Laboratory demonstrates.
