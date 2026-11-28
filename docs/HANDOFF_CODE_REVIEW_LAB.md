# ENGINEERING CODE REVIEW LABORATORY

## 1. Purpose

Generated code that compiles is not reviewed code. The Lab exists to show the difference: a requirement, the change, the
defect, the reasoning, the correction, the test that pins it, and what remains imperfect.

## 2. Classification rules

| Label | Requirement |
| --- | --- |
| `VERIFIED_HISTORICAL` | A resolvable before/after commit pair plus test evidence. **No case qualifies today.** |
| `EDUCATIONAL_EXERCISE` | A reconstructed or currently-present defect without a commit pair. Must say so on its face. |

All three current cases are `EDUCATIONAL_EXERCISE`. Two of them describe defects that genuinely existed in this
repository at the time of the audit; the label is still educational because no verified commit pair was established for
the before-state. The policy deliberately refuses to upgrade a real defect into a historical claim without that pair.

## 3. Cases

### `review-mission-budget` — Correctness / test quality

- **Requirement:** a compiled mission must never exceed the visitor's time budget.
- **Defect:** the selector accepted a step that alone exceeded the budget because it required
  `selectedSteps.length === 0` to keep something. The accompanying test allowed a 15% overshoot
  (`<= BUDGET * 1.15`).
- **Why it matters:** the test encoded the bug, so a green suite proved the wrong behaviour.
- **Correction:** choose the highest-scoring step that fits the remaining budget; if none fits, return an empty
  compilation with the reason instead of an over-budget mission.
- **Pinning test:** `tests/roleforge.test.ts` now asserts the compiled total is `<= budget` across a matrix of budgets
  and profiles, and fails if the tolerance returns.
- **Residual limit:** duration estimates are authored constants, so accuracy depends on the constants, not on the
  scheduler.

### `review-dossier-commit-references` — Evidence integrity

- **Defect:** commit "SHAs" in `lib/dossier/dossierData.ts` were 15 characters and did not exist; repository URLs pointed
  at repositories that are not the projects.
- **Root cause of acceptance:** the test regex accepted 7–40 hex characters, which any fabricated string satisfies.
- **Correction:** real 40-character commits, canonical URLs, and a verification scale that distinguishes measured,
  documented and unverified claims.
- **Pinning test:** `tests/dossier.test.ts` requires 40 hex characters, a canonical repository allowlist and the new
  levels.
- **Residual limit:** the underlying external metrics (R², P99 latency) remain unverified and are labelled `UNVERIFIED`.

### `review-onboarding-env-command` — Maintainability

- **Defect:** a handover instructs `cp .env.example .env` for a repository that has no such file (404 at the pin).
- **Correction:** the setup step is marked `BLOCKED`, with the variable table supplied inline so a developer can proceed.
- **Pinning test:** `tests/handoff.test.ts` asserts that step is `BLOCKED` and carries an explanation.
- **Residual limit:** the upstream README still contains the broken command; this portfolio does not modify external
  repositories.

## 4. Interface

For each case the reviewer sees: requirement, category, classification, before excerpt with a path label, after excerpt,
findings, corrective approach, test evidence links, limitations and the reasoning note. Additions and deletions are
labelled with text (`+` / `−` rows and an explicit "ADDED"/"REMOVED" tag), not conveyed by colour alone.

## 5. Candidate reasoning

The Lab does **not** contain a first-person story. It contains the question set:

- What initially looked correct?
- What made you investigate further?
- Which requirement was violated?
- How did you reproduce the failure?
- Why was the first proposed fix insufficient?
- How did you verify the correction?
- What would prevent recurrence?

The candidate's answers belong in `candidateExplanation`, which is empty, and the interface says so.

## 6. Limits

- No AI tool is blamed. The cases concern reviewable behaviour, not attribution of blame to a generator.
- No historical case is published as verified.
- A real before/after pair for `review-mission-budget` would require a commit where the tolerant assertion existed and a
  later commit that removed it; that pair was not established.
