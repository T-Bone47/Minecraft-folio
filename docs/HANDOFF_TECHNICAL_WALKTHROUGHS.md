# TECHNICAL WALKTHROUGHS

## 1. Status

| Measure | Value |
| --- | --- |
| Planned recordings | 4 |
| Recorded | **0** |
| Published | **0** |
| Video assets bundled | 0 |

Every record is `NOT_RECORDED`. The page renders the plan, the chapters and the questions each recording must answer —
never a placeholder video, a synthetic voice or an avatar presented as the candidate.

## 2. Planned recordings

| # | Project | Subject | Target |
| --- | --- | --- | --- |
| 1 | RaceMind AI | Telemetry transport and the strategy engine; what is real and what is a stub | 210 s |
| 2 | Sentinel AI | Security boundaries, the event contract and deterministic detection | 210 s |
| 3 | EA FC Intelligence | Canonical player identity, provenance and the frozen suitability engine | 240 s |
| 4 | Engineering Frontier | How this portfolio separates real execution from educational simulation | 180 s |

Each plan lists chapters with a time range and a one-line intent, so a recording can be cut without improvisation and a
reviewer can see the intended scope before any video exists.

## 3. Player requirements (for when recordings exist)

- `preload="none"`, no autoplay, no autoplay with sound.
- Captions required for `PUBLISHED`; the publication gate refuses a published record without them.
- Transcript required for `PUBLISHED`; the technical content must be readable without playing the video.
- Chapters link to time offsets only when a real asset exists.
- Related source paths and test evidence shown beside the player.
- Recorded date and audited revision displayed, so a recording cannot silently describe an older commit.

## 4. What is forbidden

- Generating a synthetic candidate video, cloned voice or AI avatar.
- Writing a first-person debugging narrative and attributing it to the candidate.
- Filling the section with stock footage or an unrelated technical video.
- Claiming a recording exists because a plan exists.

## 5. Publication gate

`evaluateWalkthroughPublication()` requires: `PUBLISHED`, a video URL, captions, a transcript, a recorded date, an
audited revision and at least three chapters. `validateHandoffContent()` additionally rejects any non-published record
that exposes a video URL.

## 6. What the candidate must supply

For each recording: the video file or an approved hosting URL, a caption track, a transcript, the recording date, the
revision it describes, and approval to publish. Until then, the honest state is "not recorded" and that is what ships.
