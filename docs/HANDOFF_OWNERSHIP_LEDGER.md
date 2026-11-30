# FRONTIER HANDOFF — ENGINEERING OWNERSHIP LEDGER

## 1. The problem this solves

A public repository is evidence that code exists. It is not evidence that the candidate designed it, wrote it, reviewed
it or validated it. Recruiters routinely read repository contents as personal authorship, and portfolios rarely correct
that inference because the stronger claim is more useful.

The ledger refuses that trade. It distinguishes:

| Question | Evidence that can answer it |
| --- | --- |
| Does the file exist at a revision? | A commit and a path |
| Does the behaviour work? | A test or an executed capsule |
| Who decided the approach? | The candidate's statement, optionally corroborated |
| Who typed it? | The candidate's statement; commits are a weak signal at best |
| How much was AI-assisted? | Only a disclosure by the candidate |
| Did someone else contribute? | A collaborator's consenting confirmation |

## 2. Contract

`OwnershipRecord` (see `lib/handoff/types.ts`) carries:

- identity: `id`, `projectId`, `title`;
- candidate-authored fields: `problem`, `responsibility` — **empty by default**;
- classification: `attribution: AttributionKind[]`, which must include an explicit value, and `UNKNOWN` blocks
  publication;
- approval: `candidateApproved: boolean`;
- evidence: `sourceEvidenceIds`, all revision-pinned;
- `limitations`;
- `verificationState`: `SELF_REPORTED`, `COMMIT_SUPPORTED`, `PULL_REQUEST_SUPPORTED`, `TEST_SUPPORTED`,
  `CANDIDATE_EXPLAINED`, `COLLABORATOR_CONFIRMED`, `UNVERIFIED`;
- `publicationState`: `DRAFT`, `AWAITING_REVIEW`, `APPROVED`, `PUBLISHED`, `ARCHIVED`;
- `withholdingReason`, rendered publicly so absence has an explanation.

## 3. Current state

| Measure | Value |
| --- | --- |
| Records | 5 |
| Published | **0** |
| Withheld | 5 |
| Awaiting a responsibility statement | 5 |

The five records cover RaceMind's undercut strategy, RaceMind telemetry transport, Sentinel's detection rules, EA FC's
frozen suitability engine and the SourceCore vault in this portfolio. Each points at real, revision-pinned evidence.

`COMMIT_SUPPORTED` and `TEST_SUPPORTED` mean exactly what they say: a commit contains related code, or a test exercises
the behaviour. Neither is rendered as authorship, because neither establishes it.

## 4. What the page shows

1. Three counters: published, withheld, awaiting a statement.
2. A plain explanation of why the published list is empty.
3. A withheld inventory table: project, area, evidence links, verification state and every failed publication reason.
4. The attribution vocabulary with its meanings.
5. The authoring questions the candidate must answer.

The page does not hide the empty list in a corner. The absence is the most honest thing on it.

## 5. Tests that keep it honest

`tests/handoff.test.ts` asserts:

- `getPublishedOwnershipRecords()` is empty;
- every record is `AWAITING_REVIEW`, unapproved, and has an empty `responsibility`;
- a record with `UNKNOWN` attribution is refused even if someone marks it `PUBLISHED`;
- adding a candidate-authored, AI-assisted, approved, evidence-backed record *does* publish — the gate is a rule, not a
  permanent block;
- the authoring questions exist and no record contains invented answers.

`validateHandoffContent()` additionally fails the build if a `PUBLISHED` record would not pass policy, or if an
`APPROVED` record has no approval.

## 6. How the candidate completes it

1. Answer the eight questions in `HANDOFF_CANDIDATE_PARTICIPATION.md` §A for one project.
2. Fill `problem` and `responsibility` in the record.
3. Set `attribution` honestly, including `AI_ASSISTED` where applicable.
4. Keep `candidateApproved: false` until the wording is final.
5. Set `publicationState: "APPROVED"`, then `"PUBLISHED"` after review.
6. Run `npm test`; the ledger will render the record only when every gate passes.

## 7. Limits

- The ledger cannot verify a candidate statement. It can only make the statement attributable and dated.
- A collaborator confirmation requires that person's consent; none exists yet.
- Repository ownership disputes are outside this system's scope.
- No record currently describes a pull request or review, because none was verified.
