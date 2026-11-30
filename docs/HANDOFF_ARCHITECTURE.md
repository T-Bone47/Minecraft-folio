# FRONTIER HANDOFF — ARCHITECTURE

## 1. Shape

Handoff is a static, server-rendered slice of the portfolio. There is no database, no API route, no visitor account and
no runtime GitHub call. Every page is generated from typed registries at build time.

```
lib/handoff/types.ts                  contracts (ownership, decisions, reviews, tasks, recordings, feedback)
lib/handoff/evidenceAdapter.ts        revision-pinned evidence registry + SourceCore capsule adapter
lib/handoff/projectHandoffRegistry.ts three project handovers
lib/handoff/ownershipRegistry.ts      withheld ownership records
lib/handoff/decisionRegistry.ts       decision court records
lib/handoff/reviewCaseRegistry.ts     code review laboratory cases
lib/handoff/walkthroughRegistry.ts    recording plans (no video assets)
lib/handoff/taskRegistry.ts           proposed work orders
lib/handoff/feedbackRegistry.ts       empty, with the consent contract
lib/handoff/publicationPolicy.ts      the gates + candidate questionnaires
lib/handoff/questionBuilder.ts        Ask the Engineer draft builder
lib/handoff/validation.ts             content validation, run by tests and available in development
```

Components in `components/handoff/` render those registries; routes in `app/handoff/` compose them.

## 2. Evidence model

A `HandoffEvidenceRef` is `{ id, projectId, kind, repository, commit, path }`. The adapter refuses to construct a
reference without a full commit, and `evidencePermalink()` always produces `/blob/<40-hex>/<path>` so a link cannot
silently follow a moving branch. Three SourceCore artefacts exist only on the unpushed local commit `0089d64`; those
references carry `localOnly: true` and `evidenceHref()` returns null, so the UI prints "local commit, not pushed"
instead of a permalink that would 404 for every visitor.

Evidence kinds:

- `SOURCE_PATH`, `TEST_PATH`, `DOC_PATH` — repository artefacts at the pin.
- `PORTFOLIO_TEST` — a test in this repository.
- `SOURCE_CORE_CAPSULE` — exposed indirectly: `executableCapsulesFor()` reads the SourceCore registry and returns only
  capsules whose `executionMode` is a real execution path. Sentinel and EA FC return an empty list, so their handovers
  show a "no browser execution path" panel rather than a disabled run button.

## 3. Publication gates

`publicationPolicy.ts` returns a decision plus reasons, never a silent boolean:

| Gate | Requirement |
| --- | --- |
| Ownership | `PUBLISHED` + `candidateApproved` + non-empty problem and responsibility + evidence + attribution without `UNKNOWN` |
| Review case | Findings and correction; `VERIFIED_HISTORICAL` additionally needs a before/after commit pair and test evidence |
| Walkthrough | `PUBLISHED` + video URL + captions + transcript + recorded date + audited revision |
| Feedback | Consent + `PUBLISHED` + meaningful anonymised context + response + outcome |

The UI uses the same functions the tests use. There is no second, weaker rendering path.

## 4. Validation

`validateHandoffContent()` produces a problem list covering:

- duplicate ids;
- non-canonical repositories and non-40-character commits;
- entry points whose evidence path or project does not match;
- missing evidence ids on projects, records, alternatives, reviews and tasks;
- `PUBLISHED` ownership that policy would refuse;
- decisions with fewer than two alternatives or an unresolvable selection;
- historical review cases without commits or tests;
- unpublished recordings that nonetheless expose a video asset;
- proposed tasks that claim an issue URL, or GitHub tasks with a URL outside the project repository;
- environment examples that look like real credentials.

`tests/handoff.test.ts` asserts the problem list is empty and then attacks each gate individually.

## 5. Routes

| Route | Module | Rendering |
| --- | --- | --- |
| `/handoff` | Hub, status, project entry | Static |
| `/handoff/[project]` | Onboarding + Ask the Engineer | SSG for `racemind`, `sentinel`, `ea-fc` |
| `/handoff/ownership` | Ownership ledger | Static |
| `/handoff/decisions` | Decision Court | Static shell + client selection |
| `/handoff/reviews` | Code Review Laboratory | Static shell + client selection |
| `/handoff/walkthroughs` | Recording plans | Static |
| `/handoff/tasks` | Work order board | Static |
| `/handoff/feedback` | Feedback status and consent contract | Static |

Each module is also reachable inside the 3D collaboration centre; the same components are rendered through a lazily
loaded station dialog.

Build output: hub 115 kB first load, project page 131 kB, decisions 135 kB, reviews 127 kB, shared JS 103 kB. These are
build-reported figures, not Lighthouse measurements.

## 6. Relationship to existing evidence systems

The brief asks Handoff to reuse the existing Evidence Authority. It does so at the level of **project identity and
audited commits**, not by importing `ENGINEERING_EVIDENCE_GRAPH` directly. The reason is concrete: that graph contains
paths and short SHAs that do not resolve (see `HANDOFF_BASELINE_AUDIT.md` §2.4). Importing it would have propagated
broken links into a feature whose entire purpose is evidence integrity.

The correct sequence is:

1. repair the graph (done for `projectRegistry` and `evidenceManifest` this milestone),
2. re-audit its remaining paths and short SHAs (outstanding; Live Pulse and ProofCast remain),
3. then collapse the two registries into one.

Until step 3, `lib/handoff/evidenceAdapter.ts` is the authoritative registry for Handoff and every entry in it was
HTTP-verified at its pin.

## 7. Bundle and loading

Handoff pages are ordinary App Router pages. They do not import Three.js, the world scene or any WebGL dependency, so
visiting `/handoff` does not initialise the 3D campus. The largest client component is the Decision Court (selectors and
comparison panels); the review workbench carries the code excerpts.

## 8. 3D collaboration centre

The campus facility `collaboration` (`FAC-06 / HND`) renders `components/handoff/CollaborationCentre.tsx`. It is a
canonical facility: `data/facilities.ts` supplies its pad, collision, map pin and camera framing, and `WorldScene` maps
the id to the component. Seven terminals register through `useInteractionRegistry`; their ids, labels, routes and
dialog titles come from `lib/handoff/collaborationStations.ts`, which the tests also consume.

Station payloads are loaded with `next/dynamic` inside `StationModal`, so the world does not download the Handoff
interface until a station is opened. The world route stayed at 365 kB / 606 kB first load after the facility was added.

## 9. What was deliberately not built

- No server-side persistence or admin editor for ownership records.
- No GitHub issue creation, reaction or write API.
- No video hosting or transcoding.
- No AI chatbot answering as the candidate.

Each is an explicit release-readiness item rather than a hidden omission.
