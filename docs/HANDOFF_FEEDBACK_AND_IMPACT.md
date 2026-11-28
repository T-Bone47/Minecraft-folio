# ENGINEERING IMPACT AND FEEDBACK

## 1. Current state

| Measure | Value |
| --- | --- |
| External testers | 0 |
| Published feedback records | 0 |
| Onboarding studies | 0 |
| Testimonials | 0 |
| Adoption metrics | none displayed |

No user, tester, recruiter or collaborator is invented anywhere in this feature. The page states the absence and
explains the process that would replace it.

## 2. Why publish an empty section

A testimonial wall is unfalsifiable and therefore worthless to a careful reviewer. An empty section with a defined
consent process is a weaker visual but a stronger claim: it shows the candidate knows the difference between a product
having users and a portfolio asserting that it does.

## 3. What a published record requires

| Field | Requirement |
| --- | --- |
| Project | Must resolve in the project registry |
| Category | Installation, incorrect behaviour, usability, documentation, performance, feature request, accessibility |
| Date | The date the feedback was received |
| Anonymised context | Role and environment only; no employer or personal contact without consent |
| Reported issue | The tester's words, quoted with permission |
| Candidate response | What was done, or an explicit decision not to act |
| Related change | A commit or an honest "no change" |
| Verification | How the fix was checked, or that it was not |
| Outcome | What the tester confirmed afterwards |
| Publication consent | Required; the gate refuses without it |

## 4. Consent and data minimisation

- Feedback is collected out-of-band by the candidate with explicit permission.
- Only the fields above are stored; no email address, IP address, analytics identifier or free-form personal history.
- The tester may withdraw consent; the record is then removed rather than anonymised further without permission.
- No feedback is displayed as a hiring endorsement.

## 5. Onboarding validation study

The intended study is described in `HANDOFF_CANDIDATE_PARTICIPATION.md` §E: a small number of consenting developers
follow a handover and report where they got stuck. Measurements would be time to locate the main module, time to first
successful test, and the number of documentation blockers.

None of that has happened. If it does, the report must state participant count and conditions, and must not describe an
informal session of a few developers as a representative hiring assessment.

## 6. Tests

`tests/handoff.test.ts` asserts that the registry is empty, that `getPublishedFeedback()` returns nothing, and that a
record marked `PUBLISHED` without consent is refused. The test suite itself would fail if a fabricated record were added
with `publicationConsent: false`.
