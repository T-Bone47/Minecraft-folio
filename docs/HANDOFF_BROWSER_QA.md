# FRONTIER HANDOFF — BROWSER QA

**Build:** production (`next build` → `next start -H 127.0.0.1`), commit content as of this branch, 2026-11-28.
**Browser:** packaged Chromium in the desktop preview panel, viewport 1280×800 and 390×844.
**Method:** the preview panel loaded the real production server; checks were made by reading the rendered
accessibility tree and evaluating the live DOM. This is scripted observation, not a human usability session.

## 1. Routes

| URL | Result |
| --- | --- |
| `/handoff` | 200 |
| `/handoff/racemind` | 200 |
| `/handoff/sentinel` | 200 |
| `/handoff/ea-fc` | 200 |
| `/handoff/ownership` | 200 |
| `/handoff/decisions` | 200 |
| `/handoff/reviews` | 200 |
| `/handoff/walkthroughs` | 200 |
| `/handoff/tasks` | 200 |
| `/handoff/feedback` | 200 |
| `/handoff/nope` | 404 |

## 2. Verified behaviour

| Check | Result |
| --- | --- |
| Hub tagline and status counters | "WORK WITH ME BEFORE YOU HIRE ME"; 3 projects, **0** published claims, 5 withheld, 3 review cases, 0 recordings |
| Project card → handover navigation | PASS — clicking the RaceMind card changed the route to `/handoff/racemind` and rendered "JOIN RACEMIND AI AS AN ENGINEER" |
| Onboarding sections present | PURPOSE, ARCHITECTURE MAP, SOURCE ENTRY POINTS, LOCAL DEVELOPMENT SETUP, ENVIRONMENT CONFIGURATION, TESTING STRATEGY, KNOWN LIMITATIONS, EXECUTABLE EVIDENCE, FIRST TASK |
| RaceMind pinned commit rendered | PASS — `850d3c97e4fdf4aa37112efdde2e1eb7bfbd992d` |
| RaceMind blocked setup step | PASS — one `BLOCKED` entry with its explanation |
| Sentinel / EA FC status | PASS — "REQUIRES EXTERNAL SERVICE" rendered for both |
| Ownership ledger | PASS — 5 rows, all `UNKNOWN`, evidence links listed, "local commit, not pushed" shown for SourceCore artefacts |
| Decision Court selection | PASS — selecting the pit-loss record revealed "RETROSPECTIVE ANALYSIS — NOT A RECORDED DECISION", alternatives, selected option and reopening conditions |
| Review Lab selection | PASS — selecting the dossier case showed "EDUCATIONAL EXERCISE", BEFORE/AFTER panels, explicit `ADDED CODE` / `DELETED / REPLACED CODE` labels, test evidence and "candidate reasoning not supplied" |
| Ask the Engineer | PASS — question typed, draft prepared, commit SHA included in the draft, `mailto:` links present, notice "Nothing has been sent…" rendered |
| Work order board | PASS — 4 work orders with scope boundaries; **0** issue URLs |
| Feedback page | PASS — "NO USERS, NO TESTIMONIALS" with zero counts |
| Dead external links | PASS — every `github.com/T-Bone47/*` link in the rendered pages returned HTTP 200 (three SourceCore artefacts are rendered as text because they exist only on the unpushed local commit) |
| Legacy labels / typos | PASS — 0 occurrences of `PRODUCTION_VERIFIED`, `BENCHMARK_PROVED`, `ASIGH` |
| Console errors | PASS — none |
| Network failures | PASS — all requests 200 (scripts, CSS, two Google Fonts requests) |
| Mobile 390×844 | PASS on `/handoff/reviews`, `/handoff/ownership`, `/handoff/tasks`: no page-level horizontal overflow; code blocks scroll internally |
| Keyboard entry | PARTIAL — Tab reaches the skip link first and it shows a visible 2.4 px focus outline; the full tab order was not traversed |

## 3. Not tested

- The 3D world, player movement (first/third person), vehicles and the Engineering Collaboration Centre — **the centre
  was not built**.
- Existing features: Multiverse, RoleForge, X-Ray, Defense Arena, Systems Forge, ProofCast, Live Pulse, SourceCore
  capsule execution.
- Screen-reader announcement quality, 200% zoom, forced-colours mode, reduced-motion preference.
- Viewports other than 390 px and the panel's desktop width.
- Safari, Firefox and mobile hardware.
- Any performance measurement beyond the build's reported first-load sizes.

## 4. Findings during QA

1. **Fixed:** three SourceCore evidence links 404'd against remote `main` because they live only on the unpushed local
   commit. They are now `localOnly` and render as text. Re-checked: zero 404 links.
2. **Fixed:** the review panels conveyed change direction mainly through colour; they now carry explicit
   `ADDED CODE` / `DELETED / REPLACED CODE` tags.
3. No other defect was found in the rendered Handoff routes.

## 5. What this means

The accessible 2D slice works on the production build for the paths above. It is not evidence that the three
dimensional or existing simulation features still work, and it is not a substitute for a human walkthrough.
