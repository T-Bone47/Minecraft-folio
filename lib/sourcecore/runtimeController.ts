"use client";

import type { EventIdentity } from "./types";
import type { RuntimePhase, WorkerResponse } from "./workerProtocol";
import { SOURCECORE_WORKER_PROTOCOL_VERSION, executionId } from "./workerProtocol";

export interface RuntimeInfo {
  pythonVersion: string;
  runtimeVersion: string;
}

export type RunOutcome =
  | { kind: "result"; message: Extract<WorkerResponse, { type: "result" }> }
  | { kind: "error"; message: Extract<WorkerResponse, { type: "error" }> }
  | { kind: "cancelled" };

type ResultMessage = Extract<WorkerResponse, { type: "result" }>;
type ErrorMessage = Extract<WorkerResponse, { type: "error" }>;

/** Pyodide must download a multi-megabyte runtime before the first execution. */
const INIT_TIMEOUT_MS = 180_000;
/** Bounded execution window for the approved deterministic modules. */
const RUN_TIMEOUT_MS = 15_000;

export class SourceCoreRuntimeClient {
  private worker: Worker | null = null;
  private initPromise: Promise<RuntimeInfo> | null = null;
  private resolveReady: ((info: RuntimeInfo) => void) | null = null;
  private rejectReady: ((error: Error) => void) | null = null;
  private pending: {
    requestId: string;
    resolve: (message: ResultMessage) => void;
    reject: (error: Error) => void;
  } | null = null;
  private timeout: ReturnType<typeof setTimeout> | null = null;
  private info: RuntimeInfo | null = null;
  private listener: ((phase: RuntimePhase, detail: string) => void) | null = null;
  private cancelled = false;

  setStatusListener(listener: (phase: RuntimePhase, detail: string) => void): void {
    this.listener = listener;
  }

  get runtimeInfo(): RuntimeInfo | null {
    return this.info;
  }

  private emit(phase: RuntimePhase, detail: string): void {
    this.listener?.(phase, detail);
  }

  private spawn(): Worker {
    // The literal `new URL(...)` form is required so the bundler emits a worker chunk.
    const worker = new Worker(new URL("../../workers/sourcecore-python.worker.ts", import.meta.url));
    worker.onmessage = (event: MessageEvent) => this.handleMessage(event.data as WorkerResponse);
    worker.onerror = (event: ErrorEvent) => {
      const message = event.message || "The Python worker crashed";
      this.emit("error", message);
      this.failAll(new Error(message));
    };
    this.worker = worker;
    return worker;
  }

  private handleMessage(message: WorkerResponse): void {
    if (!message || typeof message !== "object") return;

    if (message.type === "runtime-status") {
      if (message.phase === "loading-runtime") {
        this.emit("loading-runtime", message.detail);
        return;
      }
      this.info = {
        pythonVersion: message.pythonVersion ?? "unknown",
        runtimeVersion: message.runtimeVersion ?? "unknown",
      };
      this.emit("ready", message.detail);
      this.resolveReady?.(this.info);
      this.resolveReady = null;
      this.rejectReady = null;
      if (this.timeout) {
        clearTimeout(this.timeout);
        this.timeout = null;
      }
      return;
    }

    if (message.type === "result") {
      this.clearRunTimeout();
      const pending = this.pending;
      this.pending = null;
      pending?.resolve(message);
      this.emit("ready", "Runtime ready");
      return;
    }

    if (message.type === "error") {
      if (this.pending && message.requestId === this.pending.requestId) {
        this.clearRunTimeout();
        const pending = this.pending;
        this.pending = null;
        pending?.reject(Object.assign(new Error(message.message), { response: message }));
        return;
      }
      this.failAll(new Error(message.message));
    }
  }

  private failAll(error: Error): void {
    this.clearRunTimeout();
    if (this.rejectReady) {
      this.rejectReady(error);
      this.rejectReady = null;
      this.resolveReady = null;
    }
    if (this.pending) {
      const pending = this.pending;
      this.pending = null;
      pending.reject(error);
    }
  }

  private clearRunTimeout(): void {
    if (this.timeout) {
      clearTimeout(this.timeout);
      this.timeout = null;
    }
  }

  async ensureReady(): Promise<RuntimeInfo> {
    if (this.info && this.worker) return this.info;
    if (this.initPromise) return this.initPromise;

    this.cancelled = false;
    this.spawn();
    this.initPromise = new Promise<RuntimeInfo>((resolve, reject) => {
      this.resolveReady = resolve;
      this.rejectReady = reject;
      this.timeout = setTimeout(() => {
        this.initPromise = null;
        reject(new Error("The WebAssembly Python runtime did not become ready in time."));
        this.terminate();
      }, INIT_TIMEOUT_MS);
    });
    return this.initPromise;
  }

  async run(args: {
    capsuleId: string;
    fixtureId: string;
    params: Record<string, number>;
    events: EventIdentity[];
  }): Promise<RunOutcome> {
    if (this.cancelled) return { kind: "cancelled" };

    let info: RuntimeInfo;
    try {
      info = await this.ensureReady();
    } catch (error) {
      return {
        kind: "error",
        message: {
          type: "error",
          kind: "runtime",
          message: error instanceof Error ? error.message : "Runtime initialization failed",
        },
      };
    }

    if (!this.worker) {
      return {
        kind: "error",
        message: { type: "error", kind: "runtime", message: "Worker is not available" },
      };
    }
    if (this.cancelled) return { kind: "cancelled" };

    const requestId = executionId();
    this.emit("executing", "Executing approved source");

    return await new Promise<RunOutcome>((resolve, reject) => {
      this.pending = {
        requestId,
        resolve: (message) => {
          if (this.cancelled) resolve({ kind: "cancelled" });
          else resolve({ kind: "result", message });
        },
        reject,
      };

      this.timeout = setTimeout(() => {
        this.pending = null;
        // A synchronous Python call cannot observe a message, so the only
        // reliable cancellation boundary is terminating the worker itself.
        this.terminate();
        resolve({
          kind: "error",
          message: {
            type: "error",
            requestId,
            kind: "runtime",
            message: `Execution exceeded the ${RUN_TIMEOUT_MS / 1000}s bound and the worker was terminated.`,
          },
        });
      }, RUN_TIMEOUT_MS);

      this.worker?.postMessage({
        type: "run",
        protocol: SOURCECORE_WORKER_PROTOCOL_VERSION,
        requestId,
        capsuleId: args.capsuleId,
        fixtureId: args.fixtureId,
        params: args.params,
        events: args.events,
      });
      void info;
    });
  }

  cancel(): void {
    this.cancelled = true;
    this.emit("cancelled", "Execution cancelled; worker terminated");
    const pending = this.pending;
    this.pending = null;
    this.terminate();
    pending?.reject(Object.assign(new Error("Execution cancelled"), { cancelled: true }));
  }

  reset(): void {
    this.terminate();
    this.cancelled = false;
  }

  private terminate(): void {
    this.clearRunTimeout();
    if (this.worker) {
      this.worker.terminate();
      this.worker = null;
    }
    this.info = null;
    this.initPromise = null;
    this.resolveReady = null;
    this.rejectReady = null;
  }
}
