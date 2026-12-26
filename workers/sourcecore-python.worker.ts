/**
 * FRONTIER SOURCECORE — PYTHON EXECUTION WORKER
 *
 * Security model (stated, not implied):
 *   • Only capsule IDs present in the compiled bundle can execute. The worker
 *     ignores any source text supplied over the message channel, so a hostile
 *     page script cannot import code into it.
 *   • Only the approved adapter is compiled. There is no REPL, no dynamic
 *     package installation, no network access from Python and no filesystem.
 *   • The Python modules are standard-library only.
 *
 * A Web Worker is a scheduling and lifecycle boundary, not a sandbox for
 * hostile code. SourceCore executes audited, allowlisted source only.
 */

import { ADAPTER_SOURCE, PACKAGED_SOURCES, packagedSourceFor } from "../lib/sourcecore/generated/sources";
import { capsuleIds, getCapsule } from "../lib/sourcecore/capsuleRegistry";
import { coerceParameters } from "../lib/sourcecore/capsuleSchema";
import { fixtureById, validateEvents } from "../lib/sourcecore/fixtureRegistry";
import { PYODIDE_VERSION } from "../lib/sourcecore/capsuleRegistry";
import {
  SOURCECORE_WORKER_PROTOCOL_VERSION,
  type WorkerRequest,
  type WorkerResponse,
} from "../lib/sourcecore/workerProtocol";

const PYODIDE_BASE = `https://cdn.jsdelivr.net/pyodide/v${PYODIDE_VERSION}/full/`;
const MAX_MESSAGE_CHARS = 2_000_000;

interface PyodideLike {
  runPython(code: string): unknown;
  runPythonAsync(code: string): Promise<unknown>;
  globals: { set(name: string, value: unknown): void; delete(name: string): void };
  version: string;
}

type LoadPyodide = (options: { indexURL: string }) => Promise<PyodideLike>;

type WorkerScope = {
  postMessage(message: WorkerResponse): void;
  addEventListener(type: "message", listener: (event: MessageEvent) => void): void;
  importScripts?: (...urls: string[]) => void;
  loadPyodide?: LoadPyodide;
};

const scope = globalThis as unknown as WorkerScope;

const BOOTSTRAP = `
import json, sys, types


def __sourcecore_exec(capsule_id, module_source, module_name, module_path, adapter_source, params_json, events_json):
    adapter_ns = {"json": json}
    exec(compile(adapter_source, "<sourcecore-adapter>", "exec"), adapter_ns)
    module = types.ModuleType(module_name)
    module.__file__ = module_path
    sys.modules[module_name] = module
    exec(compile(module_source, module_path, "exec"), module.__dict__)
    return adapter_ns["dispatch"](capsule_id, module, params_json, events_json)
`;

let runtime: PyodideLike | null = null;
let runtimePromise: Promise<{ pythonVersion: string; runtimeVersion: string }> | null = null;

function post(message: WorkerResponse): void {
  scope.postMessage(message);
}

function serialiseError(error: unknown): string {
  if (error instanceof Error) return `${error.message}`.slice(0, 2000);
  return String(error).slice(0, 2000);
}

async function loadRuntime(): Promise<{ pythonVersion: string; runtimeVersion: string }> {
  post({
    type: "runtime-status",
    phase: "loading-runtime",
    detail: `Downloading WebAssembly Python ${PYODIDE_VERSION} runtime`,
  });

  if (!scope.importScripts) {
    throw new Error(
      "This worker was built as an ES module; importScripts is unavailable, so the WebAssembly Python runtime cannot be loaded.",
    );
  }

  scope.importScripts(`${PYODIDE_BASE}pyodide.js`);
  const load = scope.loadPyodide;
  if (!load) throw new Error("Pyodide loader was not published by the runtime script");

  const instance = await load({ indexURL: PYODIDE_BASE });
  instance.runPython(BOOTSTRAP);
  runtime = instance;

  const pythonVersion = String(instance.runPython("import sys; sys.version.split()[0]"));
  post({
    type: "runtime-status",
    phase: "ready",
    detail: `Python ${pythonVersion} ready (Pyodide ${PYODIDE_VERSION})`,
    pythonVersion,
    runtimeVersion: PYODIDE_VERSION,
  });

  return { pythonVersion, runtimeVersion: PYODIDE_VERSION };
}

function handleRun(request: Extract<WorkerRequest, { type: "run" }>): void {
  const startedAt = performance.now();

  if (request.protocol !== SOURCECORE_WORKER_PROTOCOL_VERSION) {
    post({
      type: "error",
      requestId: request.requestId,
      kind: "protocol",
      message: "Worker protocol version mismatch. Reload the page to continue.",
    });
    return;
  }

  if (!capsuleIds.includes(request.capsuleId)) {
    post({
      type: "error",
      requestId: request.requestId,
      kind: "allowlist",
      message: `Capsule ${request.capsuleId} is not in the compiled execution allowlist.`,
    });
    return;
  }

  const capsule = getCapsule(request.capsuleId);
  const packaged = packagedSourceFor(request.capsuleId);
  if (!capsule || !packaged) {
    post({
      type: "error",
      requestId: request.requestId,
      kind: "allowlist",
      message: "Capsule manifest or packaged source is missing from the build.",
    });
    return;
  }

  const coercion = coerceParameters(capsule, request.params);
  if (!coercion.ok) {
    post({ type: "error", requestId: request.requestId, kind: "input", message: coercion.error });
    return;
  }

  const fixture = fixtureById(capsule.id, request.fixtureId);
  if (!fixture) {
    post({
      type: "error",
      requestId: request.requestId,
      kind: "input",
      message: "The selected fixture is not an approved fixture for this capsule.",
    });
    return;
  }

  const events = request.events.length > 0 ? request.events : (fixture.events ?? []);
  const eventError = validateEvents(fixture.events ? events : undefined);
  if (fixture.events && eventError) {
    post({ type: "error", requestId: request.requestId, kind: "input", message: eventError });
    return;
  }

  const paramsJson = JSON.stringify(coercion.params);
  const eventsJson = JSON.stringify(fixture.events ? events : []);
  if (paramsJson.length + eventsJson.length + packaged.source.length > MAX_MESSAGE_CHARS) {
    post({
      type: "error",
      requestId: request.requestId,
      kind: "input",
      message: "Execution payload exceeds the approved size bound.",
    });
    return;
  }

  if (!runtime) {
    post({
      type: "error",
      requestId: request.requestId,
      kind: "runtime",
      message: "The Python runtime is still initialising. Retry once it reports ready.",
    });
    return;
  }

  try {
    const call =
      `__sourcecore_exec(${JSON.stringify(capsule.id)},` +
      `${JSON.stringify(packaged.source)},` +
      `${JSON.stringify(packaged.moduleName)},` +
      `${JSON.stringify(capsule.sourcePaths[0])},` +
      `${JSON.stringify(ADAPTER_SOURCE)},` +
      `${JSON.stringify(paramsJson)},` +
      `${JSON.stringify(eventsJson)})`;

    const raw = runtime.runPython(call);
    const output = JSON.parse(String(raw)) as unknown;
    const elapsedMs = Math.round((performance.now() - startedAt) * 100) / 100;

    post({
      type: "result",
      requestId: request.requestId,
      status: "SUCCESS",
      output,
      elapsedMs,
      pythonVersion: String(runtime.runPython("import sys; sys.version.split()[0]")),
      runtimeVersion: PYODIDE_VERSION,
      errors: [],
    });
  } catch (error) {
    const elapsedMs = Math.round((performance.now() - startedAt) * 100) / 100;
    post({
      type: "result",
      requestId: request.requestId,
      status: "ERROR",
      elapsedMs,
      pythonVersion: runtime ? String(runtime.runPython("import sys; sys.version.split()[0]")) : "unknown",
      runtimeVersion: PYODIDE_VERSION,
      errors: [serialiseError(error)],
    });
  }
}

scope.addEventListener("message", (event: MessageEvent) => {
  const request = event.data as WorkerRequest;
  if (!request || typeof request !== "object") return;

  if (request.type === "cancel") {
    // Python calls are synchronous inside the worker, so the authoritative
    // cancellation path is terminate() on the main thread. Acknowledge only.
    return;
  }

  if (request.type !== "run") return;

  void bootPromise
    .then(() => handleRun(request))
    .catch((error: unknown) => {
      post({
        type: "error",
        requestId: request.requestId,
        kind: "runtime",
        message: serialiseError(error),
      });
    });
});

/**
 * Boot the runtime as soon as the worker starts.
 *
 * The worker is only constructed when a visitor explicitly executes a capsule,
 * so this preserves lazy loading. Deferring by a macrotask guarantees the main
 * thread has attached `onmessage` before the first status message is posted.
 */
const bootPromise: Promise<{ pythonVersion: string; runtimeVersion: string }> = new Promise<void>(
  (resolve) => setTimeout(resolve, 0),
)
  .then(() => {
    runtimePromise = loadRuntime();
    return runtimePromise;
  })
  .catch((error: unknown) => {
    runtimePromise = null;
    post({ type: "error", kind: "runtime", message: serialiseError(error) });
    throw error;
  });

// Keeps the packaged allowlist referenced so tree-shaking cannot drop it.
export const SOURCECORE_ALLOWLIST = PACKAGED_SOURCES.map((entry) => entry.capsuleId);
