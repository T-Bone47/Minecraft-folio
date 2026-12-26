/**
 * FRONTIER HANDOFF — TECHNICAL WALKTHROUGH LIBRARY
 *
 * No recording exists. This registry therefore contains plans, not videos: the
 * questions a recording should answer and the chapters it should cover. The
 * player renders a pending state and never a synthetic presenter.
 */

import type { WalkthroughRecord } from "./types";

export const WALKTHROUGHS: WalkthroughRecord[] = [
  {
    id: "walk-racemind-telemetry",
    projectId: "racemind",
    title: "How RaceMind turns a UDP packet into a pit call",
    subject: "Telemetry pipeline and strategy engine, end to end",
    status: "NOT_RECORDED",
    durationTargetSeconds: 240,
    topics: ["Telemetry transport", "Packet routing boundary", "Strategy inputs", "Known limitations"],
    chapters: [
      { title: "The provider abstraction", summary: "Why one telemetry model sits in front of several game titles." },
      { title: "Transport versus decoding", summary: "What the UDP listener really guarantees, and where decoding stops." },
      { title: "From gap to decision", summary: "How gap, fresh-tyre advantage and laps-to-stop become an undercut margin." },
      { title: "What the model cannot see", summary: "Traffic, warm-up, safety cars and per-circuit pit loss." },
    ],
    interviewQuestions: [
      "How do you distinguish a transport defect from a decoder that was never implemented?",
      "Which input would you instrument first if a strategy call looked wrong?",
      "Why is a stub preferable to a guessed byte layout here?",
    ],
    sourcePaths: ["backend/telemetry/udp_listener.py", "backend/strategy/undercut.py", "backend/strategy/pit_window.py"],
    videoUrl: null,
    captionsAvailable: false,
    transcript: null,
    recordedOn: null,
    auditedCommit: null,
    limitations: ["No recording supplied. The outline is not a substitute for the candidate's explanation."],
  },
  {
    id: "walk-sentinel-boundaries",
    projectId: "sentinel",
    title: "Security boundaries and deterministic detection in Sentinel AI",
    subject: "Event contract, detection rules and evidence coverage",
    status: "NOT_RECORDED",
    durationTargetSeconds: 210,
    topics: ["Security boundaries", "Event contract", "Detection rules", "Evidence coverage"],
    chapters: [
      { title: "Who can see what", summary: "Per-record permissions and why the client is never trusted." },
      { title: "The event contract", summary: "What an event must carry before a rule may evaluate it." },
      { title: "Deterministic rules", summary: "Pre-registered contracts and synthetic fixtures." },
      { title: "Negative results", summary: "What the real-data evaluation did not catch, and why that is published." },
    ],
    interviewQuestions: [
      "Which failure would be worse: a missed detection or an unreproducible one?",
      "How do you keep an append-only evidence store honest when an administrator has database access?",
      "What would you need before trusting these rules on production identity data?",
    ],
    sourcePaths: ["sentinel-ai-backend/app/detections/rules.py", "docs/EVENT_CONTRACT.md", "docs/PROGRESS.md"],
    videoUrl: null,
    captionsAvailable: false,
    transcript: null,
    recordedOn: null,
    auditedCommit: null,
    limitations: ["No recording supplied. Sentinel's own README describes it as research software, not production."],
  },
  {
    id: "walk-eafc-identity",
    projectId: "ea-fc",
    title: "Player identity, provenance and the frozen suitability engine",
    subject: "Canonical player identity and deterministic recommendation",
    status: "NOT_RECORDED",
    durationTargetSeconds: 240,
    topics: ["Player identity", "Data provenance", "Weighted suitability", "Version isolation"],
    chapters: [
      { title: "Identity before ranking", summary: "Why a player must resolve to one entity before scoring." },
      { title: "Six explicit components", summary: "Walking the frozen V3.2.1 weights instead of a black box." },
      { title: "Version walls", summary: "Keeping FC26 and FC27 data from contaminating each other." },
      { title: "Licensing and data limits", summary: "What may not be redistributed, and what the CV baseline can and cannot claim." },
    ],
    interviewQuestions: [
      "How do you detect that two records are the same player without a shared identifier?",
      "Which component weight would you challenge first, and what evidence would change your mind?",
      "How do you keep a 'frozen' engine frozen while data keeps arriving?",
    ],
    sourcePaths: ["backend/tests/test_golden_fixtures_v3_2.py", "docs/ARCHITECTURE.md", "docs/KNOWN_LIMITATIONS.md"],
    videoUrl: null,
    captionsAvailable: false,
    transcript: null,
    recordedOn: null,
    auditedCommit: null,
    limitations: [
      "No recording supplied.",
      "Restricted game datasets must not be redistributed in any recording.",
    ],
  },
  {
    id: "walk-portfolio-evidence",
    projectId: "portfolio",
    title: "Separating execution, simulation and evidence in the Engineering Frontier",
    subject: "How this portfolio avoids pretending",
    status: "NOT_RECORDED",
    durationTargetSeconds: 300,
    topics: ["Execution modes", "SourceCore", "Conformance", "Ownership ethics"],
    chapters: [
      { title: "Three kinds of demonstration", summary: "Live execution, recorded replay and educational reconstruction." },
      { title: "Pinned source execution", summary: "Why the browser runs the original Python and compares to native CPython." },
      { title: "What conformance does not prove", summary: "Digests, coverage and the limits of self-attestation." },
      { title: "Ownership and AI disclosure", summary: "Why this handover withholds claims it cannot support." },
    ],
    interviewQuestions: [
      "Where is the line between a demonstration and a claim?",
      "How would you attack this portfolio's evidence model?",
      "What should a recruiter distrust here?",
    ],
    sourcePaths: ["docs/SOURCECORE_ARCHITECTURE.md", "lib/handoff/publicationPolicy.ts"],
    videoUrl: null,
    captionsAvailable: false,
    transcript: null,
    recordedOn: null,
    auditedCommit: null,
    limitations: ["No recording supplied. The written architecture documents are the current substitute."],
  },
];

export function getWalkthrough(id: string): WalkthroughRecord | null {
  return WALKTHROUGHS.find((record) => record.id === id) ?? null;
}

export const RECORDED_WALKTHROUGH_COUNT = WALKTHROUGHS.filter((record) => record.status === "PUBLISHED").length;
