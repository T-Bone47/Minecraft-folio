# FRONTIER HANDOFF — CANDIDATE PARTICIPATION PACKAGE

This is the mandatory human-input list. Nothing in this document may be completed by an AI on the candidate's behalf.
The application renders the withholdings until these answers exist.

## Minimum content required to publish anything personal

1. One completed contribution questionnaire (§A) for at least one project.
2. One approved architecture decision rationale, or explicit approval to keep the retrospective label (§B).
3. One code-review explanation in the candidate's own words (§C).
4. Optional: one recorded walkthrough with captions and transcript (§D).
5. Optional: consenting feedback from a real tester (§E).
6. A signed-off publication checklist (§F) for every statement that will carry the candidate's name.

Until items 1–3 exist, **zero** personal claims can be published. That is the intended state, not a bug.

---

## §A — Contribution questionnaire (per project)

Answer in plain language. Do not write what you think a reviewer wants; write what happened.

1. What problem did you want to solve, and for whom?
2. What was your responsibility on this project? Name the parts you owned and the parts you did not.
3. Which alternatives did you consider before choosing the approach?
4. What did AI development tools contribute? Which files or functions came from generation?
5. Which generated changes did you review line by line, and what did you change?
6. What defects did you discover, and how?
7. How did you validate the final implementation — tests you ran, data you checked, behaviour you observed?
8. What would you improve today, and why?
9. Who else contributed, and would they confirm your description?
10. Which commit range best represents your work? (A SHA is context, not proof of authorship.)

Mapping to code: `lib/handoff/ownershipRegistry.ts` → `problem`, `responsibility`, `attribution`,
`candidateApproved`, `publicationState`. Keep `attribution` truthful, including `AI_ASSISTED`.

## §B — Architecture decision questionnaire

1. What was the decision, stated as a choice between at least two options?
2. What constraints forced a choice (time, data availability, runtime limits, team size)?
3. What did each option cost — implementation effort, performance, maintainability, risk?
4. Why did the selected option win at the time?
5. What did you observe after shipping it?
6. What would make you reopen the decision?
7. Was this decided contemporaneously, or reconstructed afterwards?

If reconstructed, the record must stay `RETROSPECTIVE_ANALYSIS`. Map to `lib/handoff/decisionRegistry.ts`.

## §C — Code review questionnaire

For each case you want attributed to you:

1. What initially looked correct?
2. What made you investigate further?
3. Which requirement or invariant was violated?
4. How did you reproduce the failure?
5. Why was the first proposed fix insufficient?
6. How did you verify the correction?
7. What change prevents recurrence?
8. If this was AI-generated code, what did the tool produce and what did you change?

Map to `candidateExplanation` in `reviewCaseRegistry.ts`. Supply a resolvable before/after commit pair if you want a case
labelled `VERIFIED_HISTORICAL`; otherwise it stays `EDUCATIONAL_EXERCISE`.

## §D — Recording guide

Per recording, supply:

- Subject: one technical claim, not a project tour.
- Length: 2–5 minutes.
- Structure: problem (20 s) → approach (60 s) → one concrete code path (60 s) → failure or limitation (30 s) →
  what you would change (20 s).
- Show the real file at the pinned commit; state the commit out loud or on screen.
- Disclose AI assistance where it is relevant to the code you are showing.
- Deliver: video or approved hosting URL, caption file, transcript, recording date, described commit.
- Approval to publish.

Unedited is acceptable. Misrepresentation is not.

## §E — Onboarding study guide

1. Recruit 2–5 consenting developers who have not seen the repository.
2. Give them only the handover URL. Do not guide them.
3. Observe, do not assist. Note the first blocker in their words.
4. Record: time to locate the main entry point, time to first successful test, number of documentation blockers.
5. Ask the five questions: entry point found? architecture understood? setup clear? tests ran? first task clear?
6. Report participant count and conditions. Never call a handful of developers a representative study.
7. Ask permission before quoting anyone.

## §F — Publication checklist

For each personal statement:

- [ ] It is my own wording, or I have edited the draft until it is.
- [ ] It does not claim authorship of code I did not write.
- [ ] AI assistance is disclosed where it applies.
- [ ] Every linked file exists at the stated commit.
- [ ] Every number is either measured or labelled as the project's claim.
- [ ] Limitations are stated, not omitted.
- [ ] No employer, client or colleague is named without permission.
- [ ] No private conversation, prompt or dataset is exposed.
- [ ] I approve publication under my name.

Record approval by setting `candidateApproved: true` and `publicationState: "APPROVED"`; publish only after §F is
complete. `npm test` will reject an approved record that policy would refuse.
