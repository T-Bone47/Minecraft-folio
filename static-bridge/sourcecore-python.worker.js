/**
 * FRONTIER SOURCECORE — MINIMAL PYODIDE WORKER BRIDGE (v0.28.3)
 *
 * Security boundary:
 *   - Only allowlisted capsule IDs (`racemind-undercut`, `livef1-dedup`) execute.
 *   - Any Python source supplied over `postMessage` is ignored; only pre-packaged
 *     audited bytes matching `crates/frontier-data/data/sourcecore/pinnedDigests.json` run.
 *   - Standard-library Python only: no REPL, no micropip, no filesystem, no network.
 *   - SHA-256 integrity, parameter coercion, and event validation are verified in Rust
 *     (`frontier_web::pages::sourcecore::preflight_worker_request`) before worker spawn.
 */

const PYODIDE_VERSION = "0.28.3";
const PYODIDE_BASE = `https://cdn.jsdelivr.net/pyodide/v${PYODIDE_VERSION}/full/`;
const PROTOCOL_VERSION = 1;
const MAX_MESSAGE_CHARS = 2_000_000;
const ALLOWLIST = ["racemind-undercut", "livef1-dedup"];

const PACKAGED_SOURCES = {
  "racemind-undercut": {
    moduleName: "racemind_undercut",
    repoPath: "backend/strategy/undercut.py",
    digest: "da418ddf5dad3a1dcb7d7aac6d477f3c305cd9675b2c23d4e46d79bd29317b34",
    source: "\"\"\"Undercut: pit before a rival to gain track position on fresher tyres.\n\nSimplified model - both cars pay roughly the same pit-lane time loss\neventually, so it mostly cancels out of the comparison. What decides an\nundercut is whether the fresh-tyre pace advantage, accumulated over the\nlaps before the rival also pits, is bigger than the gap you're\ncurrently behind by.\n\"\"\"\n\nfrom __future__ import annotations\n\nfrom dataclasses import dataclass\n\n\n@dataclass(frozen=True)\nclass UndercutInput:\n    gap_to_rival_s: float  # positive = rival is ahead by this many seconds\n    fresh_tyre_advantage_s_per_lap: float  # expected pace gain on new tyres vs rival's current tyres\n    assumed_laps_until_rival_pits: int\n\n\n@dataclass(frozen=True)\nclass UndercutAnalysis:\n    is_viable: bool\n    projected_gain_s: float\n    margin_s: float  # positive = comfortably viable, negative = falls short\n\n\ndef analyze(data: UndercutInput) -> UndercutAnalysis:\n    projected_gain = data.fresh_tyre_advantage_s_per_lap * max(data.assumed_laps_until_rival_pits, 0)\n    margin = projected_gain - data.gap_to_rival_s\n    return UndercutAnalysis(\n        is_viable=margin > 0,\n        projected_gain_s=round(projected_gain, 2),\n        margin_s=round(margin, 2),\n    )\n",
  },
  "livef1-dedup": {
    moduleName: "livef1_dedup",
    repoPath: "backend/app/analysis/common/dedup.py",
    digest: "68d5d5c6be345157689b72ff6cd0aa0c35b6efd22d793d51d8b998b9d5db9025",
    source: "\"\"\"Event identity + deduplication (Phase 2 contract).\n\nDeterministic event key format:\n\n    {session_id}|{event_type}|{identity}\n\nwhere `identity` is event-type-specific (documented in EVENT_DEFINITIONS.md).\nThe same real-world occurrence ALWAYS maps to the same key regardless of how\nmany polling cycles re-derive it; the deduper suppresses repeats while the\nkey stays in cache. Re-emission after eviction is possible for very long\nsessions - keys include lap/phase buckets so semantic repeats still differ.\n\"\"\"\n\nfrom __future__ import annotations\n\nfrom collections import OrderedDict\n\n\nclass EventDeduplicator:\n    def __init__(self, capacity: int = 50_000) -> None:\n        self._seen: OrderedDict[str, None] = OrderedDict()\n        self._capacity = capacity\n\n    @staticmethod\n    def build_key(session_id: str, event_type: str, identity: str) -> str:\n        return f\"{session_id}|{event_type}|{identity}\"\n\n    def is_duplicate(self, key: str) -> bool:\n        if key in self._seen:\n            self._seen.move_to_end(key)\n            return True\n        self._seen[key] = None\n        if len(self._seen) > self._capacity:\n            self._seen.popitem(last=False)\n        return False\n\n    def __len__(self) -> int:\n        return len(self._seen)\n",
  },
};

const ADAPTER_SOURCE = "\"\"\"FRONTIER SOURCECORE — APPROVED ADAPTER (single source of truth).\n\nThis file is compiled into the browser worker by\n``scripts/sourcecore/build-capsules.mjs`` and imported directly by\n``scripts/sourcecore/run-native-reference.mjs``. Both runtimes therefore use\nbyte-identical adapter code, which removes a whole class of harness drift.\n\nThe adapter ONLY:\n  * constructs the original input dataclass / class,\n  * invokes the original approved entry point,\n  * serialises the result.\n\nIt never re-implements, shortcuts or approximates the algorithm. Any change\nhere is a manifest change and requires new reference vectors.\n\"\"\"\n\nfrom __future__ import annotations\n\nimport json\n\n\ndef _round_trip(value):\n    \"\"\"Force a JSON-safe representation so browser and native agree exactly.\"\"\"\n    return json.loads(json.dumps(value))\n\n\ndef run_undercut(mod, params):\n    data = mod.UndercutInput(\n        gap_to_rival_s=float(params[\"gap_to_rival_s\"]),\n        fresh_tyre_advantage_s_per_lap=float(params[\"fresh_tyre_advantage_s_per_lap\"]),\n        assumed_laps_until_rival_pits=int(params[\"assumed_laps_until_rival_pits\"]),\n    )\n    analysis = mod.analyze(data)\n    return {\n        \"is_viable\": bool(analysis.is_viable),\n        \"projected_gain_s\": float(analysis.projected_gain_s),\n        \"margin_s\": float(analysis.margin_s),\n    }\n\n\ndef run_dedup(mod, params, events):\n    capacity = int(params[\"capacity\"])\n    deduper = mod.EventDeduplicator(capacity=capacity)\n\n    trace = []\n    duplicates = 0\n    unique = 0\n    evicted_and_reobserved = []\n\n    for index, event in enumerate(events):\n        key = mod.EventDeduplicator.build_key(\n            event[\"sessionId\"], event[\"eventType\"], event[\"identity\"]\n        )\n        was_duplicate = deduper.is_duplicate(key)\n        if was_duplicate:\n            duplicates += 1\n        else:\n            unique += 1\n            if index > 0 and any(entry[\"key\"] == key for entry in trace):\n                # The key was observed before, yet is_duplicate() returned False:\n                # the real implementation evicted it from the bounded cache.\n                evicted_and_reobserved.append(key)\n        trace.append(\n            {\n                \"index\": index,\n                \"key\": key,\n                \"is_duplicate\": bool(was_duplicate),\n                \"cache_size\": len(deduper),\n            }\n        )\n\n    return {\n        \"incoming\": len(events),\n        \"unique\": unique,\n        \"duplicates\": duplicates,\n        \"duplicate_rate\": (duplicates / len(events)) if events else 0.0,\n        \"final_cache_size\": len(deduper),\n        \"capacity\": capacity,\n        \"capacity_respected\": len(deduper) <= capacity,\n        \"evicted_and_reobserved\": evicted_and_reobserved,\n        \"events\": trace,\n    }\n\n\ndef dispatch(capsule_id, mod, params_json, events_json):\n    \"\"\"Invoke the allowlisted capsule. Returns a JSON string.\"\"\"\n    params = json.loads(params_json)\n    if capsule_id == \"racemind-undercut\":\n        return json.dumps(_round_trip(run_undercut(mod, params)), sort_keys=True)\n    if capsule_id == \"livef1-dedup\":\n        events = json.loads(events_json) if events_json else []\n        return json.dumps(_round_trip(run_dedup(mod, params, events)), sort_keys=True)\n    raise ValueError(\"capsule is not in the approved adapter allowlist: \" + str(capsule_id))\n";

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

const EXPECTED_ADAPTER_DIGEST = "1c60030232fbd560d64c41dcadfbbc2ec4b50deeae53dcef0ddf37b5e1e7d2d0";

let runtime = null;
let runtimePromise = null;

async function sha256Hex(text) {
  if (!globalThis.crypto || !globalThis.crypto.subtle) {
    throw new Error("WebCrypto SHA-256 unavailable; refusing unverified SourceCore execution.");
  }
  const bytes = new TextEncoder().encode(text);
  const buf = await globalThis.crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(buf))
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
}

async function verifyPackagedIntegrity(req, packaged) {
  const actualSource = await sha256Hex(packaged.source);
  if (actualSource !== packaged.digest) {
    throw new Error("Packaged Python source SHA-256 mismatch inside worker.");
  }
  if (typeof req.expectedDigest === "string" && req.expectedDigest !== actualSource) {
    throw new Error("Worker source SHA-256 does not match manifest expectedDigest.");
  }
  const actualAdapter = await sha256Hex(ADAPTER_SOURCE);
  if (actualAdapter !== EXPECTED_ADAPTER_DIGEST) {
    throw new Error("Packaged adapter SHA-256 mismatch inside worker.");
  }
  if (
    typeof req.expectedAdapterDigest === "string" &&
    req.expectedAdapterDigest !== actualAdapter
  ) {
    throw new Error("Worker adapter SHA-256 does not match manifest expectedAdapterDigest.");
  }
}

function post(message) {
  globalThis.postMessage(message);
}

function serializeError(error) {
  if (error instanceof Error) return String(error.message).slice(0, 2000);
  return String(error).slice(0, 2000);
}

async function loadRuntime() {
  if (runtime) return runtime;
  post({
    type: "runtime-status",
    phase: "loading-runtime",
    detail: `Loading WebAssembly Python runtime (Pyodide ${PYODIDE_VERSION})`,
  });
  if (typeof globalThis.importScripts !== "function") {
    throw new Error("Classic worker importScripts() unavailable.");
  }
  globalThis.importScripts(`${PYODIDE_BASE}pyodide.js`);
  if (typeof globalThis.loadPyodide !== "function") {
    throw new Error("Pyodide loader missing after script import.");
  }
  const instance = await globalThis.loadPyodide({ indexURL: PYODIDE_BASE });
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
  return instance;
}

async function handleRun(req) {
  const startedAt = performance.now();
  if (req.protocol !== PROTOCOL_VERSION) {
    post({ type: "error", requestId: req.requestId, kind: "protocol", message: "Worker protocol mismatch." });
    return;
  }
  if (!ALLOWLIST.includes(req.capsuleId)) {
    post({ type: "error", requestId: req.requestId, kind: "allowlist", message: `Capsule ${String(req.capsuleId)} is not allowlisted.` });
    return;
  }
  const packaged = PACKAGED_SOURCES[req.capsuleId];
  if (!packaged) {
    post({ type: "error", requestId: req.requestId, kind: "allowlist", message: "Packaged source missing." });
    return;
  }
  const paramsJson = JSON.stringify(req.params ?? {});
  const eventsJson = JSON.stringify(Array.isArray(req.events) ? req.events : []);
  if (paramsJson.length + eventsJson.length + packaged.source.length > MAX_MESSAGE_CHARS) {
    post({ type: "error", requestId: req.requestId, kind: "input", message: "Execution payload exceeds size cap." });
    return;
  }
  try {
    await verifyPackagedIntegrity(req, packaged);
  } catch (error) {
    post({ type: "error", requestId: req.requestId, kind: "integrity", message: serializeError(error) });
    return;
  }
  if (!runtimePromise) {
    runtimePromise = loadRuntime().catch((err) => {
      runtimePromise = null;
      throw err;
    });
  }
  await runtimePromise;
  if (!runtime) {
    post({ type: "error", requestId: req.requestId, kind: "runtime", message: "Pyodide runtime not initialized." });
    return;
  }
  try {
    const call =
      `__sourcecore_exec(${JSON.stringify(req.capsuleId)},` +
      `${JSON.stringify(packaged.source)},` +
      `${JSON.stringify(packaged.moduleName)},` +
      `${JSON.stringify(packaged.repoPath)},` +
      `${JSON.stringify(ADAPTER_SOURCE)},` +
      `${JSON.stringify(paramsJson)},` +
      `${JSON.stringify(eventsJson)})`;
    const raw = runtime.runPython(call);
    const output = JSON.parse(String(raw));
    const elapsedMs = Math.round((performance.now() - startedAt) * 100) / 100;
    const pythonVersion = String(runtime.runPython("import sys; sys.version.split()[0]"));
    post({
      type: "result",
      requestId: req.requestId,
      status: "SUCCESS",
      output,
      elapsedMs,
      pythonVersion,
      runtimeVersion: PYODIDE_VERSION,
      errors: [],
    });
  } catch (error) {
    const elapsedMs = Math.round((performance.now() - startedAt) * 100) / 100;
    post({
      type: "result",
      requestId: req.requestId,
      status: "ERROR",
      elapsedMs,
      pythonVersion: "unknown",
      runtimeVersion: PYODIDE_VERSION,
      errors: [serializeError(error)],
    });
  }
}

globalThis.addEventListener("message", (event) => {
  const req = event.data;
  if (!req || typeof req !== "object") return;
  if (req.type === "cancel") return;
  if (req.type !== "run") return;

  handleRun(req).catch((err) => {
    post({
      type: "error",
      requestId: req.requestId,
      kind: "runtime",
      message: serializeError(err),
    });
  });
});
