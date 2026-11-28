import type { ConformanceCheck, ConformanceReport, ReferenceVector } from "./types";

/**
 * Numeric tolerance for cross-runtime comparison.
 *
 * Both runtimes are CPython builds of the same version, so values should agree
 * exactly. The tolerance exists only to absorb any future change in the
 * WebAssembly float formatting path and is deliberately far below the 1e-2
 * rounding the modules themselves apply. It is not a device for hiding drift.
 */
export const NUMERIC_TOLERANCE = 1e-9;

type Primitive = number | string | boolean | null;

function pushCheck(
  checks: ConformanceCheck[],
  path: string,
  expected: unknown,
  actual: unknown,
): void {
  if (typeof expected === "number") {
    const actualNumber = typeof actual === "number" ? actual : Number.NaN;
    const delta = Math.abs(actualNumber - expected);
    checks.push({
      path,
      expected,
      actual: typeof actual === "number" ? actual : null,
      passed: Number.isFinite(actualNumber) && delta <= NUMERIC_TOLERANCE,
      comparator: "numeric-tolerance",
      tolerance: NUMERIC_TOLERANCE,
    });
    return;
  }
  if (typeof expected === "boolean" || typeof expected === "string") {
    checks.push({
      path,
      expected: expected as Primitive,
      actual: (typeof actual === typeof expected ? actual : null) as Primitive,
      passed: actual === expected,
      comparator: "exact",
    });
    return;
  }
  if (expected === null) {
    checks.push({ path, expected: null, actual: null, passed: actual === null, comparator: "presence" });
    return;
  }
  if (Array.isArray(expected)) {
    if (!Array.isArray(actual)) {
      checks.push({
        path,
        expected: `array(${expected.length})`,
        actual: actual === undefined ? "missing" : typeof actual,
        passed: false,
        comparator: "exact",
      });
      return;
    }
    checks.push({
      path: `${path}.length`,
      expected: expected.length,
      actual: actual.length,
      passed: actual.length === expected.length,
      comparator: "exact",
    });
    const length = Math.min(expected.length, actual.length);
    for (let index = 0; index < length; index += 1) {
      pushCheck(checks, `${path}[${index}]`, expected[index], actual[index]);
    }
    return;
  }
  if (typeof expected === "object") {
    if (typeof actual !== "object" || actual === null || Array.isArray(actual)) {
      checks.push({
        path,
        expected: "object",
        actual: actual === undefined ? "missing" : typeof actual,
        passed: false,
        comparator: "exact",
      });
      return;
    }
    const expectedRecord = expected as Record<string, unknown>;
    const actualRecord = actual as Record<string, unknown>;
    for (const key of Object.keys(expectedRecord)) {
      pushCheck(checks, path ? `${path}.${key}` : key, expectedRecord[key], actualRecord[key]);
    }
    for (const key of Object.keys(actualRecord)) {
      if (!(key in expectedRecord)) {
        checks.push({
          path: path ? `${path}.${key}` : key,
          expected: "absent",
          actual: "unexpected field",
          passed: false,
          comparator: "exact",
        });
      }
    }
    return;
  }
  checks.push({
    path,
    expected: "unsupported reference type",
    actual: String(actual),
    passed: false,
    comparator: "exact",
  });
}

export function compareOutputs(
  actual: unknown,
  expected: unknown,
  meta: { fixtureId: string; referenceSourceCommit: string | null },
): ConformanceReport {
  if (expected === undefined) {
    return {
      status: "NOT_VERIFIED",
      checks: [],
      tolerance: NUMERIC_TOLERANCE,
      referenceFixtureId: meta.fixtureId,
      referenceSourceCommit: meta.referenceSourceCommit,
      note: "No native reference vector exists for this fixture, so conformance cannot be asserted.",
    };
  }

  const checks: ConformanceCheck[] = [];
  pushCheck(checks, "", expected, actual);
  const passed = checks.length > 0 && checks.every((check) => check.passed);

  return {
    status: passed ? "PASS" : "FAIL",
    checks,
    tolerance: NUMERIC_TOLERANCE,
    referenceFixtureId: meta.fixtureId,
    referenceSourceCommit: meta.referenceSourceCommit,
    note: passed
      ? `Browser output matches the native Python reference for ${meta.fixtureId} (numeric tolerance ${NUMERIC_TOLERANCE}).`
      : "Browser output diverges from the native Python reference. The difference is reported, not suppressed.",
  };
}

export function referenceFor(
  vectors: readonly ReferenceVector[],
  fixtureId: string,
): ReferenceVector | null {
  return vectors.find((vector) => vector.fixtureId === fixtureId) ?? null;
}
