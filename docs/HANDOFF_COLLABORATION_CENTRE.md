# FRONTIER HANDOFF — 3D ENGINEERING COLLABORATION CENTRE

**Facility id:** `collaboration`
**Code:** `FAC-06 / HND`
**Position:** `[-26, 0, -2]` — west campus, between the Race Engineering Garage and Engineering HQ
**Implementation:** `components/handoff/CollaborationCentre.tsx`
**Station registry:** `lib/handoff/collaborationStations.ts`

## 1. Why a facility rather than a floating panel

The brief asks for a physical collaboration centre whose stations open real functionality. A floating overlay would
break the campus metaphor and, worse, could show screens that only pretend to work. This building is a normal facility:
its pad flattens the terrain, its walls are the same collision segments the player walks into, its map pin comes from
`data/facilities.ts`, and every terminal is bound to a Handoff module through the interaction registry.

## 2. Layout

- Chrome foundation, graphite floor, brushed-metal perimeter built from the collision segments (`FacilityWalls`).
- Entrance glazing on the south face with the sign `FRONTIER HANDOFF / WORK WITH ME BEFORE YOU HIRE ME`.
- Blueprint wall on the north face — the same records the Ownership Archive and Decision Court render, not decoration.
- A chrome engineering table with three seats in the centre.
- Seven terminals with emissive screens, each anchored to one station id.

## 3. Stations

| Station id | Physical label | Opens | Accessible route |
| --- | --- | --- | --- |
| `handoff_hub` | Project Handover Terminal | Project hub, three handovers, status counters | `/handoff` |
| `handoff_ownership` | Ownership Archive | Withheld ledger with reasons and evidence | `/handoff/ownership` |
| `handoff_decisions` | Decision Court | Alternatives, trade-offs, reopening conditions | `/handoff/decisions` |
| `handoff_reviews` | Code Review Workbench | Before/after source, reasoning, pinning tests | `/handoff/reviews` |
| `handoff_walkthroughs` | Walkthrough Library | Recording plans; no fake player | `/handoff/walkthroughs` |
| `handoff_tasks` | Work Order Board | Four bounded tasks with acceptance criteria | `/handoff/tasks` |
| `handoff_ask` | Technical Discussion Desk | Question drafting; nothing is sent automatically | `/handoff` |

The station list is a single registry consumed by the 3D component, the HUD dialog and the tests. `isHandoffStation()`
is the only way a modal id enters the Handoff branch, so a new station cannot exist without a title and a module.

## 4. Loading and performance

The station payloads are imported with `next/dynamic` (`ssr: false`) inside `StationModal`, so walking the campus does
not download the entire interface. The Handoff bundle is fetched the first time a station is opened. The 3D component
itself uses four shared voxel materials and one sign texture; screens share seven small standard materials.

World route size after the change: **365 kB / 606 kB first load** — the same as before the facility was added, which is
the intended effect of the lazy station payloads.

## 5. Navigation

- `data/facilities.ts` supplies the map pin, camera framing, approach point and collision.
- The command palette has `/handoff-centre` (travel to the facility) and `/handoff-stations` (open the handover terminal).
- The 2D fallback (`WorldFallback`) lists the centre like any other facility, so visitors without WebGL still reach it.

## 6. Verification

`tests/handoff-collaboration.test.ts` asserts:

- the facility exists with `FAC-06 / HND`, its pad is flattened to `0.5` and does not overlap another pad;
- the south wall is split by a doorway wider than two blocks;
- exactly seven unique stations, each with a real `/handoff` route and a dialog title;
- every station sits inside the pad and at a reachable screen height;
- the hub route and the three project handovers are consistent.

Browser checks are recorded in `HANDOFF_BROWSER_QA.md`. Walking into the building and pressing `[E]` at each terminal
is a raycast interaction that was **not** exercised by automation; the station dialogs themselves were opened through the
HUD's own hook and rendered their real modules.

## 7. Limits

- No dedicated NPCs were added; the existing workforce system was not modified.
- No door animation, no audio ambience, no collision test for the table and chairs (visual only).
- The building is a single storey; the "premium chrome meeting table" is voxel furniture, not a modelled asset.
