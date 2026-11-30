# ENGINEERING WORK ORDER BOARD

## 1. Purpose

A task board is only useful if the work can be finished and checked. This board contains four bounded work orders, all
proposed by this handover. None is presented as a filed GitHub issue.

## 2. Status vocabulary

| Status | Meaning |
| --- | --- |
| `PROPOSED` | Authored here; not filed upstream, not assigned, not tracked by GitHub |
| `OPEN` | A real public issue exists and its URL is recorded |
| `IN_PROGRESS` | Someone is actively working on it (requires a real reference) |
| `BLOCKED` | A prerequisite is missing; the blocker is named |
| `READY_FOR_REVIEW` | Implementation exists and awaits review |
| `COMPLETED` | Merged or otherwise accepted, with evidence |
| `ARCHIVED` | No longer relevant; reason retained |

`proposedBy` is either `CANDIDATE_PLAN` or `GITHUB_ISSUE`. A `GITHUB_ISSUE` record must carry a URL inside its project's
canonical repository; validation rejects mismatches and rejects a `CANDIDATE_PLAN` that carries a URL.

## 3. Current board

| Task | Project | Status | Core acceptance criterion |
| --- | --- | --- | --- |
| `task-racemind-undercut-boundary-test` | RaceMind | PROPOSED | Import the real function and assert exact fields at zero margin and zero laps |
| `task-racemind-env-example` | RaceMind | PROPOSED | A committed `.env.example` with placeholder-only values, referenced by the README |
| `task-sentinel-event-contract-test` | Sentinel | PROPOSED | A malformed synthetic event is rejected before a detection rule interprets it |
| `task-eafc-identity-conflict` | EA FC | PROPOSED | Two synthetic records resolve to one player, with the decision path inspectable |

Each record also carries: problem, context, relevant source with an evidence reference, expected outcome, scope
boundaries, testing approach, dependencies and a last-verified date (2026-11-28).

## 4. Why these four

- Each is small enough to finish in a sitting and specific enough to fail review.
- Each fixes a real weakness found in this audit: an untested numeric boundary, a broken setup instruction, an
  unexercised validation boundary, and an undocumented resolution rule.
- None requires private data: RaceMind telemetry fixtures are synthetic, Sentinel fixtures are fictional, EA FC examples
  must be synthetic because the repository's data rights are unresolved.

## 5. GitHub integration

There is **no runtime GitHub integration** in this milestone. No API call is made, no token is used, no cache is
populated, and no visitor can create or modify an issue. Repository links are ordinary public URLs. This avoids
duplicating Live Pulse's metadata fetching and avoids exposing write credentials.

When a real issue is filed, the record changes `proposedBy` to `GITHUB_ISSUE`, adds the URL and sets `OPEN`; the
validator will then require the URL to belong to that project's repository.

## 6. Anti-patterns rejected

Tasks such as "make AI smarter", "improve performance" or "add more features" are not accepted. A work order without an
observable acceptance criterion is a wish, and validation requires at least three criteria plus a testing approach.
