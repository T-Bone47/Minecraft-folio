/**
 * FRONTIER SOURCECORE — TYPES
 *
 * Execution capsules wrap a *pinned, allowlisted* source module from an
 * independent repository. The types below deliberately separate the execution
 * mode from the verification state so the UI can never conflate
 * "executed original source" with "recorded replay" or "verified port".
 */

export type CapsuleExecutionMode =
  | "ORIGINAL_BROWSER"
  | "ORIGINAL_CI_REPLAY"
  | "VERIFIED_PORT"
  | "EDUCATIONAL_RECONSTRUCTION"
  | "SOURCE_ONLY";

export type CapsuleVerificationState =
  | "VERIFIED"
  | "PARTIAL"
  | "STALE"
  | "FAILED"
  | "UNAVAILABLE";

export type CapsuleDomain =
  | "motorsport"
  | "telemetry"
  | "security"
  | "ml"
  | "data";

export type CapsuleId = string;

export type PythonRuntimeId = "python-pyodide";

export interface CapsuleRuntimeSpec {
  /** Language actually executed by the capsule. */
  language: "python";
  /** Python version provided by the audited WebAssembly runtime. */
  version: string;
  /** Pinned runtime distribution (see docs/SOURCECORE_RUNTIME_DESIGN.md). */
  runtime: PythonRuntimeId;
  runtimeVersion: string;
  /** Only standard-library imports are permitted for ORIGINAL_BROWSER capsules. */
  dependencies: string[];
}

export interface NumberParameterSpec {
  kind: "number";
  name: string;
  label: string;
  description: string;
  unit?: string;
  min: number;
  max: number;
  step: number;
  integer: boolean;
  defaultValue: number;
}

export type CapsuleParameterSpec = NumberParameterSpec;

export interface SourceCapsuleManifest {
  id: CapsuleId;
  projectId: "racemind" | "live-f1" | "sentinel" | "vyaparpulse";
  title: string;
  shortTitle: string;
  domain: CapsuleDomain;
  summary: string;
  /** Why this module matters to a hiring engineer. */
  significance: string;
  repository: string;
  /** Full 40-character commit SHA. Never a short SHA. */
  sourceCommit: string;
  /** Module paths relative to the repository root. */
  sourcePaths: string[];
  /** path -> sha256 of the exact packaged bytes. */
  sourceDigests: Record<string, string>;
  executionMode: CapsuleExecutionMode;
  verificationState: CapsuleVerificationState;
  runtime: CapsuleRuntimeSpec;
  /** The symbol a visitor is executing (documentation only). */
  entryPoint: string;
  /** Python callable invoked by the approved adapter. */
  adapterEntry: string;
  fixtureIds: string[];
  parameters: CapsuleParameterSpec[];
  limitations: string[];
  /** Engineering assumptions the module makes, stated plainly. */
  assumptions: string[];
  /** Upstream tests that cover this module, or an explanation that none exist. */
  upstreamTestEvidence: {
    path: string | null;
    summary: string;
  };
  license: {
    spdx: string;
    note: string;
  };
  reactor: {
    /** Accent used by the voxel reactor housing. */
    accent: "racing-red" | "telemetry-cyan" | "warning-amber" | "engineering-green";
    bay: number;
  };
}

export interface EventIdentity {
  sessionId: string;
  eventType: string;
  identity: string;
}

export interface CapsuleFixture {
  id: string;
  capsuleId: CapsuleId;
  label: string;
  description: string;
  params: Record<string, number>;
  events?: EventIdentity[];
  /** Reference to the upstream test this fixture is derived from, if any. */
  derivedFrom?: string;
}

export interface ReferenceVector {
  fixtureId: string;
  capsuleId: CapsuleId;
  sourceCommit: string;
  sourceDigest: string;
  pythonVersion: string;
  generatedAt: string;
  output: unknown;
}

export type ConformanceStatus = "PASS" | "FAIL" | "NOT_VERIFIED";

export interface ConformanceCheck {
  path: string;
  expected: number | string | boolean | null;
  actual: number | string | boolean | null;
  passed: boolean;
  comparator: "exact" | "numeric-tolerance" | "presence";
  tolerance?: number;
}

export interface ConformanceReport {
  status: ConformanceStatus;
  checks: ConformanceCheck[];
  tolerance: number;
  referenceFixtureId: string;
  referenceSourceCommit: string | null;
  note: string;
}

export interface CapsuleExecutionResult {
  capsuleId: CapsuleId;
  fixtureId: string;
  executionId: string;
  status: "SUCCESS" | "ERROR" | "CANCELLED";
  actualOutput: unknown;
  expectedOutput?: unknown;
  conformance: ConformanceStatus;
  elapsedMs?: number;
  errors: string[];
  conformanceReport?: ConformanceReport;
  environment?: {
    runtime: string;
    runtimeVersion: string;
    pythonVersion: string;
  };
}

export interface ProofReport {
  capsuleId: string;
  executionId: string;
  generatedAt: string;
  sourceIdentity: {
    project: string;
    repository: string;
    commit: string;
    paths: string[];
    digests: Record<string, string>;
    permalinks: string[];
  };
  executionMode: CapsuleExecutionMode;
  executionModeLabel: string;
  input: {
    fixtureId: string;
    fixtureLabel: string;
    params: Record<string, number>;
    eventCount?: number;
  };
  output: unknown;
  reference: {
    available: boolean;
    commit: string | null;
    output: unknown;
    generatedAt: string | null;
  };
  comparison: ConformanceReport;
  environment: {
    runtime: string;
    runtimeVersion: string;
    pythonVersion: string;
  };
  limitations: string[];
  sourceLinks: { label: string; href: string }[];
}
