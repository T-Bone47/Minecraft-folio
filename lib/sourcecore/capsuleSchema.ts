/**
 * FRONTIER SOURCECORE — RUNTIME SCHEMA VALIDATION
 *
 * Manifests cross a trust boundary (they describe executable content), so they
 * are validated at runtime with hand-rolled structural checks rather than being
 * trusted because TypeScript compiled. No arbitrary manifest is ever executed:
 * the worker only accepts capsule IDs present in the compiled allowlist.
 */

import type {
  CapsuleExecutionMode,
  CapsuleId,
  CapsuleParameterSpec,
  CapsuleVerificationState,
  SourceCapsuleManifest,
} from "./types";

export class CapsuleSchemaError extends Error {
  readonly issues: string[];
  constructor(issues: string[]) {
    super(`Invalid capsule manifest: ${issues.join("; ")}`);
    this.name = "CapsuleSchemaError";
    this.issues = issues;
  }
}

const EXECUTION_MODES: readonly CapsuleExecutionMode[] = [
  "ORIGINAL_BROWSER",
  "ORIGINAL_CI_REPLAY",
  "VERIFIED_PORT",
  "EDUCATIONAL_RECONSTRUCTION",
  "SOURCE_ONLY",
];

const VERIFICATION_STATES: readonly CapsuleVerificationState[] = [
  "VERIFIED",
  "PARTIAL",
  "STALE",
  "FAILED",
  "UNAVAILABLE",
];

const PROJECT_IDS = ["racemind", "live-f1", "sentinel", "vyaparpulse"] as const;

const FULL_SHA = /^[0-9a-f]{40}$/;
const SHA256 = /^[0-9a-f]{64}$/;
const CAPSULE_ID = /^[a-z0-9][a-z0-9-]{2,63}$/;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isNonEmptyString(value: unknown): value is string {
  return typeof value === "string" && value.trim().length > 0;
}

function isStringArray(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((entry) => typeof entry === "string");
}

function validateParameter(value: unknown, path: string, issues: string[]): void {
  if (!isRecord(value)) {
    issues.push(`${path} must be an object`);
    return;
  }
  if (value.kind !== "number") issues.push(`${path}.kind must be "number"`);
  for (const key of ["name", "label", "description"] as const) {
    if (!isNonEmptyString(value[key])) issues.push(`${path}.${key} must be a non-empty string`);
  }
  for (const key of ["min", "max", "step", "defaultValue"] as const) {
    if (typeof value[key] !== "number" || !Number.isFinite(value[key] as number)) {
      issues.push(`${path}.${key} must be a finite number`);
    }
  }
  if (typeof value.integer !== "boolean") issues.push(`${path}.integer must be a boolean`);
  if (
    typeof value.min === "number" &&
    typeof value.max === "number" &&
    typeof value.defaultValue === "number" &&
    (value.min > value.max || value.defaultValue < value.min || value.defaultValue > value.max)
  ) {
    issues.push(`${path} has inconsistent bounds or default`);
  }
}

export function validateCapsuleManifest(input: unknown): SourceCapsuleManifest {
  const issues: string[] = [];

  if (!isRecord(input)) {
    throw new CapsuleSchemaError(["manifest must be an object"]);
  }

  if (!isNonEmptyString(input.id) || !CAPSULE_ID.test(input.id)) {
    issues.push("id must be a lowercase kebab-case identifier");
  }
  if (!PROJECT_IDS.includes(input.projectId as (typeof PROJECT_IDS)[number])) {
    issues.push(`projectId must be one of ${PROJECT_IDS.join(", ")}`);
  }
  for (const key of ["title", "shortTitle", "summary", "significance", "entryPoint", "adapterEntry"] as const) {
    if (!isNonEmptyString(input[key])) issues.push(`${key} must be a non-empty string`);
  }
  if (!EXECUTION_MODES.includes(input.executionMode as CapsuleExecutionMode)) {
    issues.push("executionMode is not a recognised execution mode");
  }
  if (!VERIFICATION_STATES.includes(input.verificationState as CapsuleVerificationState)) {
    issues.push("verificationState is not a recognised verification state");
  }
  if (!isNonEmptyString(input.repository) || !input.repository.startsWith("https://github.com/")) {
    issues.push("repository must be an https://github.com/ URL");
  }
  if (!isNonEmptyString(input.sourceCommit) || !FULL_SHA.test(input.sourceCommit)) {
    issues.push("sourceCommit must be a full 40-character SHA");
  }
  if (!isStringArray(input.sourcePaths) || input.sourcePaths.length === 0) {
    issues.push("sourcePaths must contain at least one path");
  }
  if (!isRecord(input.sourceDigests)) {
    issues.push("sourceDigests must be an object");
  } else {
    for (const [path, digest] of Object.entries(input.sourceDigests)) {
      if (typeof digest !== "string" || !SHA256.test(digest)) {
        issues.push(`sourceDigests["${path}"] must be a sha256 hex digest`);
      }
    }
    if (isStringArray(input.sourcePaths)) {
      for (const path of input.sourcePaths) {
        if (!(path in input.sourceDigests)) {
          issues.push(`sourceDigests is missing an entry for ${path}`);
        }
      }
    }
  }
  if (!isRecord(input.runtime)) {
    issues.push("runtime must be an object");
  } else {
    if (input.runtime.language !== "python") issues.push("runtime.language must be python");
    for (const key of ["version", "runtime", "runtimeVersion"] as const) {
      if (!isNonEmptyString(input.runtime[key])) issues.push(`runtime.${key} must be a string`);
    }
    if (!isStringArray(input.runtime.dependencies)) {
      issues.push("runtime.dependencies must be a string array");
    }
  }
  if (!isStringArray(input.fixtureIds) || input.fixtureIds.length === 0) {
    issues.push("fixtureIds must contain at least one fixture");
  }
  if (!Array.isArray(input.parameters) || input.parameters.length === 0) {
    issues.push("parameters must contain at least one parameter");
  } else {
    input.parameters.forEach((parameter, index) =>
      validateParameter(parameter, `parameters[${index}]`, issues),
    );
  }
  if (!isStringArray(input.limitations) || input.limitations.length === 0) {
    issues.push("limitations must state at least one limitation");
  }
  if (!isStringArray(input.assumptions)) {
    issues.push("assumptions must be a string array");
  }
  if (!isRecord(input.upstreamTestEvidence)) {
    issues.push("upstreamTestEvidence must be an object");
  }
  if (!isRecord(input.license) || !isNonEmptyString(input.license.spdx)) {
    issues.push("license.spdx must be a string");
  }
  if (!isRecord(input.reactor) || typeof input.reactor.bay !== "number") {
    issues.push("reactor metadata is required");
  }

  if (issues.length > 0) throw new CapsuleSchemaError(issues);
  return input as unknown as SourceCapsuleManifest;
}

export function validateRegistry(manifests: readonly unknown[]): SourceCapsuleManifest[] {
  const validated = manifests.map(validateCapsuleManifest);
  const ids = new Set<string>();
  const issues: string[] = [];
  for (const manifest of validated) {
    if (ids.has(manifest.id)) issues.push(`duplicate capsule id ${manifest.id}`);
    ids.add(manifest.id);
  }
  if (issues.length > 0) throw new CapsuleSchemaError(issues);
  return validated;
}

/**
 * Coerces visitor input against the manifest bounds. This is the only place a
 * visitor-supplied number becomes an execution parameter, and it never widens
 * the approved domain.
 */
export function coerceParameters(
  manifest: SourceCapsuleManifest,
  raw: Record<string, unknown>,
): { ok: true; params: Record<string, number> } | { ok: false; error: string } {
  const params: Record<string, number> = {};
  for (const spec of manifest.parameters) {
    const value = raw[spec.name];
    if (typeof value !== "number" || !Number.isFinite(value)) {
      return { ok: false, error: `${spec.label} must be a finite number` };
    }
    if (spec.integer && !Number.isInteger(value)) {
      return { ok: false, error: `${spec.label} must be a whole number` };
    }
    if (value < spec.min || value > spec.max) {
      return {
        ok: false,
        error: `${spec.label} must be between ${spec.min} and ${spec.max}${spec.unit ? ` ${spec.unit}` : ""}`,
      };
    }
    params[spec.name] = value;
  }
  return { ok: true, params };
}

export function parameterDefaults(manifest: SourceCapsuleManifest): Record<string, number> {
  const params: Record<string, number> = {};
  for (const spec of manifest.parameters as CapsuleParameterSpec[]) {
    params[spec.name] = spec.defaultValue;
  }
  return params;
}

export function isKnownCapsuleId(id: string, allowlist: readonly CapsuleId[]): boolean {
  return allowlist.includes(id);
}
