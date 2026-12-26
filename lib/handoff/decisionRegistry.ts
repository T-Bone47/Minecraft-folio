/**
 * FRONTIER HANDOFF — ENGINEERING DECISION COURT
 *
 * A decision record is only admissible if a reviewer can reach the code or
 * documentation that the rationale describes. `rationaleProvenance` states how
 * the rationale was obtained:
 *
 *  - REPOSITORY_DOCUMENTED: the committed repository states this reasoning.
 *  - RETROSPECTIVE_ANALYSIS: reconstructed by reading the implementation; not
 *    evidence that the reasoning happened at the time.
 *
 * Nothing here is presented as a contemporaneous personal statement.
 */

import type { EngineeringDecisionRecord } from "./types";

export const DECISION_RECORDS: EngineeringDecisionRecord[] = [
  {
    id: "decision-racemind-packet-decoding",
    projectId: "racemind",
    title: "Fail closed on unknown telemetry byte layouts",
    context:
      "RaceMind ingests UDP packets from several Codemasters F1 titles. Each game year changes the binary packet layout, and the transport layer is shared across all of them.",
    constraints: [
      "A wrong byte offset does not throw — it silently produces plausible but incorrect telemetry.",
      "No packet captures existed for every supported title and year.",
      "The transport, queue and dispatch path had to remain usable without the per-year decoders.",
    ],
    alternatives: [
      {
        id: "guess-layouts",
        title: "Implement plausible byte layouts for each title/year",
        advantages: [
          "Would make live ingestion appear complete for every advertised provider.",
          "No additional hardware or capture files required to start.",
        ],
        disadvantages: [
          "Unverifiable offsets would pass arbitrary values into the strategy engine.",
          "Failures would surface as bad strategy calls rather than as a clear unsupported-format error.",
        ],
        risks: [
          "Silent numerical corruption is the worst failure mode in a race-strategy tool.",
          "Future contributors would assume the decoders had been validated.",
        ],
        evidenceIds: ["rm-router", "rm-backend-readme"],
      },
      {
        id: "registered-stubs",
        title: "Register explicit NotImplementedError stubs and keep the transport real",
        advantages: [
          "Unsupported formats fail loudly and immediately.",
          "The tested transport, replay and recorder paths remain usable today.",
          "Documents exactly what is missing for the next engineer.",
        ],
        disadvantages: [
          "Live per-year ingestion is unavailable until captures exist.",
          "The project looks less complete than a guessed implementation would.",
        ],
        risks: [
          "A stub can be mistaken for a bug by someone who has not read `packet_router.py`.",
        ],
        evidenceIds: ["rm-router", "rm-backend-readme", "rm-udp"],
      },
    ],
    selectedAlternativeId: "registered-stubs",
    rationale:
      "The repository README states that per-year byte decoding was intentionally left as a registered NotImplementedError stub rather than a guess, and points at `telemetry/packet_router.py` for the reasoning. A loudly unsupported format is preferable to silently wrong telemetry in a system whose outputs are numerical strategy calls.",
    rationaleProvenance: "REPOSITORY_DOCUMENTED",
    consequences: [
      "Transport, replay and recording are independently testable and tested.",
      "The project cannot claim live support for a game year until a capture-backed decoder is written.",
      "The boundary is discoverable in one file instead of being spread across decoders.",
    ],
    reconsiderationConditions: [
      "A reviewed packet capture exists for a specific title and year.",
      "A decoder can be checked field-by-field against recorded session data.",
      "The strategy engine can reject implausible telemetry ranges as a second line of defence.",
    ],
    attributionStatus:
      "Rationale quoted from committed repository documentation. It is not a candidate statement and no authorship is claimed.",
    candidateApproved: false,
    evidenceIds: ["rm-router", "rm-backend-readme", "rm-udp"],
    publicationState: "PUBLISHED",
  },
  {
    id: "decision-racemind-pit-loss",
    projectId: "racemind",
    title: "Cancel pit-lane loss instead of modelling it per circuit",
    context:
      "The undercut comparison asks whether stopping first gains enough lap time before the rival stops. Pit-lane transit loss differs by circuit, safety-car state and pit-box position.",
    constraints: [
      "The module must be a small, deterministic function with inspectable inputs.",
      "Both cars are assumed to stop within the comparison window, so both pay a stop.",
      "Per-circuit pit-loss data was not available as a verified table.",
    ],
    alternatives: [
      {
        id: "per-circuit-loss",
        title: "Model pit-lane loss explicitly per circuit and flag state",
        advantages: [
          "Would capture real differences between circuits and safety-car conditions.",
          "Could be calibrated from timing data where available.",
        ],
        disadvantages: [
          "Adds inputs that cannot be verified from the repository alone.",
          "A single uncalibrated constant can dominate the entire comparison.",
        ],
        risks: [
          "False precision: a modelled loss that looks authoritative but is guessed.",
        ],
        evidenceIds: ["rm-undercut", "rm-pitwindow"],
      },
      {
        id: "cancel-loss",
        title: "Compare the fresh-tyre margin and state that pit loss cancels",
        advantages: [
          "Keeps the function honest about what it actually computes.",
          "The assumption is explicit and can be tested at its boundary.",
          "Pit-stop timing remains a separate concern rather than a hidden constant.",
        ],
        disadvantages: [
          "Cannot answer questions where one car stops and the other does not.",
          "Understates differences on circuits with unusual pit lanes.",
        ],
        risks: [
          "A reader may assume the function models the whole pit decision when it models one component.",
        ],
        evidenceIds: ["rm-undercut", "rm-pitwindow"],
      },
    ],
    selectedAlternativeId: "cancel-loss",
    rationale:
      "This is a retrospective reading of the implementation and its published contract, not a recorded design meeting. The executed module compares the accumulated fresh-tyre advantage against the current gap; because both cars are assumed to stop, pit loss cancels out. The SourceCore capsule manifest states the same assumption as a limitation.",
    rationaleProvenance: "RETROSPECTIVE_ANALYSIS",
    consequences: [
      "The function is small enough to execute in a browser runtime and compare against native CPython.",
      "Its result is a strategy component, not a complete pit call.",
      "The limitation is visible at the point of use rather than buried in documentation.",
    ],
    reconsiderationConditions: [
      "Verified per-circuit pit-loss data becomes available.",
      "The model needs to represent a one-stop-versus-no-stop comparison.",
      "Safety-car pit loss must be distinguished from green-flag loss.",
    ],
    attributionStatus:
      "Retrospective analysis assembled from code and the SourceCore capsule contract. Not a candidate statement.",
    candidateApproved: false,
    evidenceIds: ["rm-undercut", "rm-pitwindow"],
    publicationState: "PUBLISHED",
  },
  {
    id: "decision-portfolio-original-execution",
    projectId: "portfolio",
    title: "Execute the pinned original Python instead of porting it to JavaScript",
    context:
      "The portfolio wanted to prove that algorithm demonstrations run real engineering code. A JavaScript re-implementation would be easier to ship and impossible to distinguish from a mock-up.",
    constraints: [
      "No server-side execution: the portfolio is statically hosted.",
      "No arbitrary visitor code, no repository fetching and no package installation.",
      "The runtime payload must not affect initial page load.",
      "Only standard-library modules can be executed without an audited package layer.",
    ],
    alternatives: [
      {
        id: "js-port",
        title: "Port the algorithm to TypeScript and label it verified",
        advantages: ["Small payload and instant execution on every device.", "Full control of the implementation."],
        disadvantages: [
          "The executed code is no longer the original source.",
          "A port can silently diverge while still producing plausible numbers.",
        ],
        risks: ["The strongest possible claim would rest on the weakest possible evidence."],
        evidenceIds: ["pf-sourcecore-arch"],
      },
      {
        id: "recorded-replay",
        title: "Ship recorded outputs and a replay player",
        advantages: ["Cheapest option and no runtime risk.", "Already a legitimate provenance tag elsewhere in the portfolio."],
        disadvantages: [
          "Cannot respond to new inputs.",
          "A replay is not execution and must be labelled as such.",
        ],
        risks: ["Visitors may read a replay as a live run if the label is weak."],
        evidenceIds: ["pf-sourcecore-report"],
      },
      {
        id: "pyodide",
        title: "Run the pinned module in a WebAssembly CPython runtime",
        advantages: [
          "The bytes that execute are the audited bytes.",
          "Native reference vectors can be generated from the same commit and compared field by field.",
          "No JavaScript re-implementation exists to drift.",
        ],
        disadvantages: [
          "A cold start of several seconds and a multi-megabyte lazy payload.",
          "Standard-library-only unless a package layer is audited and added.",
        ],
        risks: [
          "A digest stored in the same bundle is not independent proof of origin.",
          "One function does not demonstrate the whole repository.",
        ],
        evidenceIds: ["pf-sourcecore-arch", "pf-sourcecore-report", "pf-sourcecore-tests"],
      },
    ],
    selectedAlternativeId: "pyodide",
    rationale:
      "The committed SourceCore architecture and implementation report state the trade-off explicitly: execution is lazy-loaded only on an explicit run, the worker ignores source sent over the message channel, and output is compared to native CPython vectors at 1e-9. Where execution is unavailable, the portfolio shows a source link and a labelled reference result instead.",
    rationaleProvenance: "REPOSITORY_DOCUMENTED",
    consequences: [
      "Two capsules are executable; Sentinel and VyaparPulse remain SOURCE_ONLY with no run button.",
      "Cold start is measured in seconds; warm execution is tens of milliseconds.",
      "Conformance is verified for 13 approved fixtures, not for arbitrary input.",
    ],
    reconsiderationConditions: [
      "The runtime payload proves too costly on mid-range mobile devices.",
      "A capsule requires a third-party package such as NumPy.",
      "Subresource integrity can be added to the CDN runtime assets.",
    ],
    attributionStatus:
      "Rationale quoted from this portfolio's committed SourceCore documentation. Candidate approval of the personal framing is not on file.",
    candidateApproved: false,
    evidenceIds: ["pf-sourcecore-arch", "pf-sourcecore-report", "pf-sourcecore-tests"],
    publicationState: "PUBLISHED",
  },
  {
    id: "decision-handoff-withhold-claims",
    projectId: "portfolio",
    title: "Withhold ownership claims until the candidate writes and approves them",
    context:
      "Git history shows what changed and when. It cannot show who decided, who reviewed, or which parts were AI-assisted. A portfolio that infers authorship from commits would be inventing the very evidence it claims to provide.",
    constraints: [
      "The feature must ship without the candidate's participation package being complete.",
      "Recruiters still need something useful to inspect now.",
      "AI assistance, where disclosed, must be representable without penalty.",
    ],
    alternatives: [
      {
        id: "infer-from-git",
        title: "Infer contribution narratives from commit authorship and publish them",
        advantages: ["Produces a rich, immediate ownership story.", "Requires no candidate work."],
        disadvantages: [
          "Commit authorship is not a statement about design responsibility or review.",
          "Directly conflicts with the feature's own integrity rules.",
        ],
        risks: ["One challenged claim would invalidate every other claim on the page."],
        evidenceIds: ["pf-handoff-policy"],
      },
      {
        id: "withhold",
        title: "Publish verified source facts; withhold personal claims until approved",
        advantages: [
          "Every rendered statement is defensible under inspection.",
          "The withholding is itself visible, so absence is not mistaken for evidence.",
          "The candidate can add statements later without changing the architecture.",
        ],
        disadvantages: [
          "The ledger launches with zero published personal claims.",
          "The experience is less persuasive until the candidate participates.",
        ],
        risks: ["A visitor may read the empty ledger as a lack of contribution rather than a policy."],
        evidenceIds: ["pf-handoff-policy", "pf-handoff-tests"],
      },
    ],
    selectedAlternativeId: "withhold",
    rationale:
      "The publication policy and its tests enforce this mechanically: a record is renderable only when it is PUBLISHED, candidate-approved, carries a non-UNKNOWN attribution and has revision-pinned evidence. The ledger therefore shows an evidence inventory plus an explicit explanation of what is withheld and why.",
    rationaleProvenance: "REPOSITORY_DOCUMENTED",
    consequences: [
      "The ownership ledger reports zero published claims at launch.",
      "Recruiters can still inspect paths, commits and executable capsules.",
      "Candidate participation is a documented dependency, not a hidden one.",
    ],
    reconsiderationConditions: [
      "The candidate supplies and approves statements for a project.",
      "A collaborator consents to being named.",
      "A dispute process exists for challenged attributions.",
    ],
    attributionStatus:
      "This portfolio's own publication rule, documented in code and tests. It is a policy decision, not a claim about the candidate's past work.",
    candidateApproved: false,
    evidenceIds: ["pf-handoff-policy", "pf-handoff-tests"],
    publicationState: "PUBLISHED",
  },
];

export function getDecisionRecord(id: string): EngineeringDecisionRecord | null {
  return DECISION_RECORDS.find((record) => record.id === id) ?? null;
}

export function getDecisionsForProject(projectId: string): EngineeringDecisionRecord[] {
  return DECISION_RECORDS.filter((record) => record.projectId === projectId);
}

export function getSelectedAlternative(record: EngineeringDecisionRecord) {
  return record.alternatives.find((alternative) => alternative.id === record.selectedAlternativeId) ?? null;
}
