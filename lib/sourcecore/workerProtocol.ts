import type { EventIdentity } from "./types";

export const SOURCECORE_WORKER_PROTOCOL_VERSION = 1;

export type RuntimePhase =
  | "idle"
  | "loading-runtime"
  | "ready"
  | "executing"
  | "cancelled"
  | "error";

export interface RunRequest {
  type: "run";
  protocol: number;
  requestId: string;
  capsuleId: string;
  fixtureId: string;
  params: Record<string, number>;
  events: EventIdentity[];
}

export interface CancelRequest {
  type: "cancel";
  requestId: string;
}

export type WorkerRequest = RunRequest | CancelRequest;

export type WorkerResponse =
  | {
      type: "runtime-status";
      phase: "loading-runtime" | "ready";
      detail: string;
      pythonVersion?: string;
      runtimeVersion?: string;
    }
  | {
      type: "result";
      requestId: string;
      status: "SUCCESS" | "ERROR";
      output?: unknown;
      elapsedMs: number;
      pythonVersion: string;
      runtimeVersion: string;
      errors: string[];
    }
  | {
      type: "error";
      requestId?: string;
      kind: "protocol" | "allowlist" | "input" | "runtime";
      message: string;
    };

export function isWorkerResponse(value: unknown): value is WorkerResponse {
  return typeof value === "object" && value !== null && typeof (value as { type?: unknown }).type === "string";
}

export function executionId(): string {
  const random = Math.random().toString(36).slice(2, 10);
  return `sc-${Date.now().toString(36)}-${random}`;
}
