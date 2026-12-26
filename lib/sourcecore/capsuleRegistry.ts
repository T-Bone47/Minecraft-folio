/**
 * FRONTIER SOURCECORE — CANONICAL CAPSULE REGISTRY
 *
 * Two capsules are executable in the browser today. Two further reactors are
 * displayed as SOURCE_ONLY candidates: they are real repositories with real
 * code, but no approved browser execution path exists yet, so they carry no
 * run button and no fabricated results.
 *
 * Every source reference here is pinned to a full commit SHA and an audited
 * sha256 digest (lib/sourcecore/pinnedDigests.json). Updating either requires a
 * new audit, new reference vectors and passing conformance — see
 * docs/SOURCECORE_SOURCE_INTEGRITY.md.
 */

import pinnedDigests from "./pinnedDigests.json";
import { validateRegistry } from "./capsuleSchema";
import type { SourceCapsuleManifest } from "./types";

export const PYODIDE_VERSION = "0.28.3";
export const PYTHON_RUNTIME_VERSION = "3.13";

const DIGESTS = pinnedDigests as Record<string, string>;

function digestFor(key: string): string {
  const digest = DIGESTS[key];
  if (!digest || digest === "PENDING") {
    throw new Error(`SourceCore registry: no audited digest pinned for ${key}`);
  }
  return digest;
}

const manifests: SourceCapsuleManifest[] = [
  {
    id: "racemind-undercut",
    projectId: "racemind",
    title: "RaceMind AI — Original Python Undercut Engine",
    shortTitle: "Undercut Engine",
    domain: "motorsport",
    summary:
      "Executes RaceMind AI's real `backend/strategy/undercut.py` in a WebAssembly Python runtime: gap to rival, fresh-tyre pace delta and laps until the rival stops.",
    significance:
      "Pit-wall strategy is a numerical decision under uncertainty. This module is the smallest honest proof that the strategy reasoning is real code with defined inputs, outputs and rounding — not a dashboard mock-up.",
    repository: "https://github.com/T-Bone47/RaceMind-AI",
    sourceCommit: "850d3c97e4fdf4aa37112efdde2e1eb7bfbd992d",
    sourcePaths: ["backend/strategy/undercut.py"],
    sourceDigests: {
      "backend/strategy/undercut.py": digestFor("racemind/backend/strategy/undercut.py"),
    },
    executionMode: "ORIGINAL_BROWSER",
    verificationState: "VERIFIED",
    runtime: {
      language: "python",
      version: PYTHON_RUNTIME_VERSION,
      runtime: "python-pyodide",
      runtimeVersion: PYODIDE_VERSION,
      dependencies: ["stdlib: dataclasses", "stdlib: __future__"],
    },
    entryPoint: "analyze()",
    adapterEntry: "run_undercut",
    fixtureIds: [
      "rm-baseline",
      "rm-tight-margin",
      "rm-not-viable",
      "rm-zero-gap",
      "rm-zero-advantage",
      "rm-zero-laps",
      "rm-large-bounded",
      "rm-precision",
    ],
    parameters: [
      {
        kind: "number",
        name: "gap_to_rival_s",
        label: "Gap to rival",
        description:
          "Current time deficit to the car ahead. Positive means the rival is ahead by this many seconds.",
        unit: "s",
        min: 0,
        max: 12,
        step: 0.1,
        integer: false,
        defaultValue: 2.4,
      },
      {
        kind: "number",
        name: "fresh_tyre_advantage_s_per_lap",
        label: "Fresh-tyre advantage",
        description:
          "Expected pace gain per lap on new tyres versus the rival's current rubber.",
        unit: "s/lap",
        min: 0,
        max: 1.75,
        step: 0.01,
        integer: false,
        defaultValue: 0.6,
      },
      {
        kind: "number",
        name: "assumed_laps_until_rival_pits",
        label: "Laps until rival pits",
        description:
          "How many laps the fresh-tyre advantage accumulates before the rival also stops.",
        unit: "laps",
        min: 0,
        max: 20,
        step: 1,
        integer: true,
        defaultValue: 5,
      },
    ],
    limitations: [
      "The module assumes both cars eventually pay near-identical pit-lane loss, so pit loss cancels out of the comparison rather than being modelled per circuit.",
      "It does not model out-lap tyre warm-up lag, traffic, DRS trains, safety cars or dirty-air sensitivity.",
      "`analyze()` rounds to two decimals, so margins below 0.005 s are not distinguishable in the returned value.",
      "Executing this one function demonstrates source-level numerical strategy logic. It does not demonstrate the whole RaceMind telemetry backend.",
    ],
    assumptions: [
      "Fresh-tyre pace advantage is constant across the accumulator window.",
      "The rival pits after exactly `assumed_laps_until_rival_pits` laps.",
      "Both cars are on comparable fuel loads across the comparison window.",
    ],
    upstreamTestEvidence: {
      path: null,
      summary:
        "No upstream unit test imports `backend/strategy/undercut.py` at commit 850d3c9 (verified with GitHub code search). The capsule therefore builds its own native reference vectors from the original implementation and states that gap explicitly.",
    },
    license: {
      spdx: "MIT",
      note: "Repository LICENSE at the pinned commit is MIT.",
    },
    reactor: { accent: "racing-red", bay: 1 },
  },
  {
    id: "livef1-dedup",
    projectId: "live-f1",
    title: "Live F1 Intelligence — Original Event Deduplicator",
    shortTitle: "Event Deduplicator",
    domain: "telemetry",
    summary:
      "Executes the real `EventDeduplicator` from Live F1 Intelligence: deterministic `session|type|identity` keys, an LRU-ordered cache and bounded eviction.",
    significance:
      "Streaming correctness is about identity, not volume. This class is the idempotency boundary that stops one real-world occurrence from being re-emitted by every polling cycle.",
    repository: "https://github.com/T-Bone47/live-f1-intelligence",
    sourceCommit: "975836a2df0e50f9d8be25005ad010168241f985",
    sourcePaths: ["backend/app/analysis/common/dedup.py"],
    sourceDigests: {
      "backend/app/analysis/common/dedup.py": digestFor("livef1/backend/app/analysis/common/dedup.py"),
    },
    executionMode: "ORIGINAL_BROWSER",
    verificationState: "VERIFIED",
    runtime: {
      language: "python",
      version: PYTHON_RUNTIME_VERSION,
      runtime: "python-pyodide",
      runtimeVersion: PYODIDE_VERSION,
      dependencies: ["stdlib: collections.OrderedDict", "stdlib: __future__"],
    },
    entryPoint: "EventDeduplicator.is_duplicate()",
    adapterEntry: "run_dedup",
    fixtureIds: [
      "lfd-basic",
      "lfd-eviction",
      "lfd-capacity-one",
      "lfd-ordering",
      "lfd-full-cache",
    ],
    parameters: [
      {
        kind: "number",
        name: "capacity",
        label: "Deduplication cache capacity",
        description:
          "Maximum number of event keys retained. The real implementation evicts the least-recently-used key once the cache exceeds this bound.",
        unit: "keys",
        min: 1,
        max: 8,
        step: 1,
        integer: true,
        defaultValue: 3,
      },
    ],
    limitations: [
      "Only the deduplicator is executed; the surrounding ingestion pipeline, providers, database persistence and API layer are not part of this capsule.",
      "Approved event sequences are synthetic and bounded (maximum 8 events). The upstream test exercises 150 keys; this capsule mirrors its eviction semantics at UI scale.",
      "Capacity is clamped to 1–8 so the cache behaviour stays inspectable; the production default is 50,000.",
      "The upstream repository has no LICENSE file at the pinned commit, so redistribution rests on authorship of the repository rather than an explicit licence grant.",
    ],
    assumptions: [
      "Event identity strings are canonicalised upstream before `build_key()` is called; this capsule supplies already-canonical identities.",
      "A single deduplicator instance processes the whole approved sequence in order.",
    ],
    upstreamTestEvidence: {
      path: "backend/tests/test_events_engine.py",
      summary:
        "Upstream test asserts build_key format, repeat suppression, and that an evicted key (k0, capacity 100, 150 keys) is accepted again while a recent key (k149) stays suppressed.",
    },
    license: {
      spdx: "NOASSERTION",
      note: "No LICENSE file at the pinned commit; quoted module is authored by the repository owner.",
    },
    reactor: { accent: "telemetry-cyan", bay: 2 },
  },
];

export const sourceCapsules: SourceCapsuleManifest[] = validateRegistry(manifests);

/** Display-only reactors. No execution path exists, and none is implied. */
export interface CandidateReactor {
  id: string;
  projectId: "sentinel" | "vyaparpulse";
  title: string;
  shortTitle: string;
  repository: string;
  sourceCommit: string;
  candidatePath: string;
  executionMode: "SOURCE_ONLY";
  verificationState: "UNAVAILABLE";
  reason: string;
  nextStep: string;
  accent: "warning-amber" | "engineering-green";
  bay: number;
}

export const candidateReactors: CandidateReactor[] = [
  {
    id: "sentinel-rules",
    projectId: "sentinel",
    title: "Sentinel AI — Detection Rule (Not Promoted)",
    shortTitle: "Detection Rule",
    repository: "https://github.com/T-Bone47/Sentinel-AI",
    sourceCommit: "da9583bf6c731903a77b44c84c7868c701bdccea",
    candidatePath: "sentinel-ai-backend/app/detections/rules.py",
    executionMode: "SOURCE_ONLY",
    verificationState: "UNAVAILABLE",
    reason:
      "The module is deterministic but its rule contracts, event model and redistribution rights have not been audited to the SourceCore standard. No capsule, reference vectors or run control is offered.",
    nextStep:
      "Select one self-contained rule, audit its event contract and tests, then build a capsule with synthetic fixtures.",
    accent: "warning-amber",
    bay: 3,
  },
  {
    id: "vyaparpulse-metrics",
    projectId: "vyaparpulse",
    title: "VyaparPulse — Forecast Metrics (Not Promoted)",
    shortTitle: "Forecast Metrics",
    repository: "https://github.com/T-Bone47/vyaparpulse-ai",
    sourceCommit: "6500f738bf0f7fe6c535118bd8c8801a54e2a218",
    candidatePath: "ml2/evaluation/metrics.py",
    executionMode: "SOURCE_ONLY",
    verificationState: "UNAVAILABLE",
    reason:
      "`ml2/evaluation/metrics.py` imports NumPy. The SourceCore runtime is pinned to a standard-library-only Python build, so the module cannot execute without adding and auditing the NumPy package layer.",
    nextStep:
      "Verify NumPy version compatibility with the pinned Pyodide release, then add the package to the capsule's declared dependency manifest.",
    accent: "engineering-green",
    bay: 4,
  },
];

export function getCapsule(id: string): SourceCapsuleManifest | null {
  return sourceCapsules.find((capsule) => capsule.id === id) ?? null;
}

export function getCandidate(id: string): CandidateReactor | null {
  return candidateReactors.find((reactor) => reactor.id === id) ?? null;
}

export const capsuleIds: string[] = sourceCapsules.map((capsule) => capsule.id);

export function sourcePermalink(capsule: SourceCapsuleManifest, path: string): string {
  return `${capsule.repository}/blob/${capsule.sourceCommit}/${path}`;
}

export function testPermalink(capsule: SourceCapsuleManifest): string | null {
  if (!capsule.upstreamTestEvidence.path) return null;
  return `${capsule.repository}/blob/${capsule.sourceCommit}/${capsule.upstreamTestEvidence.path}`;
}
