import vectorsJson from "./generated/referenceVectors.json";
import type { ReferenceVector } from "./types";

interface ReferenceDocument {
  pythonVersion: string;
  generatedAt: string;
  vectors: ReferenceVector[];
}

const document = vectorsJson as unknown as ReferenceDocument;

export const referenceVectors: readonly ReferenceVector[] = document.vectors;
export const referencePythonVersion: string = document.pythonVersion;
export const referenceGeneratedAt: string = document.generatedAt;

export function referenceForFixture(fixtureId: string): ReferenceVector | null {
  return document.vectors.find((vector) => vector.fixtureId === fixtureId) ?? null;
}

export function referenceCountFor(capsuleId: string): number {
  return document.vectors.filter((vector) => vector.capsuleId === capsuleId).length;
}
