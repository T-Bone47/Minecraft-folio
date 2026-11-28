# FRONTIER SOURCECORE — RUNTIME DESIGN

## Runtime choice

| Property | Value |
| --- | --- |
| Runtime | Pyodide `0.28.3` |
| Distribution URL | `https://cdn.jsdelivr.net/pyodide/v0.28.3/full/` |
| Python reported at runtime | `3.13.2` |
| Python used for native references | `3.15.1` (local interpreter) |
| Packages available | standard library only; nothing is installed |
| Loading | lazy — only when a visitor presses Execute |

The version constants live in `lib/sourcecore/capsuleRegistry.ts`
(`PYODIDE_VERSION`, `PYTHON_RUNTIME_VERSION`) and are surfaced in the UI, the worker, and
the proof report, so the environment a run used is always explicit.

**The two Python versions differ.** Native vectors were generated with CPython 3.15.1;
the browser executes CPython 3.13.2 compiled to WebAssembly. That is a real difference, so
it is stated rather than hidden, and the conformance table is the evidence that it does
not change any approved output: the modules round to two decimals, and both interpreters
agreed to `1e-9` on all 13 fixtures.

## Worker lifecycle

`workers/sourcecore-python.worker.ts` is an ES-module worker, created once per page by
`SourceCoreRuntimeClient` and only from the Execute path (`ensureRuntime()`), never on
mount. The `new Worker(...)` construction is what makes the 11 MB runtime a deliberate
cost rather than a page-load cost.

```
idle ──execute──► worker created ──importScripts(pyodide.js)──► loadPyodide()
     ──runPython(BOOTSTRAP)──► runtime ready ──runPython(call)──► result
```

Two details matter and both were found by running it rather than by reading it:

- **The worker boots on start, not on first `run`.** The original design waited for a
  `run` message before loading Pyodide while the main thread waited for a `ready`
  message. Each side was waiting for the other, and the first real browser run hung until
  the 180 s init timeout. The worker now starts `loadRuntime()` immediately (deferred by
  one macrotask so the main thread can attach `onmessage` first) and the run handler
  awaits the same promise.
- **Status messages are posted before the listener exists if booting is synchronous.**
  The `setTimeout(0)` in the boot chain is what guarantees the first
  `runtime-status: loading-runtime` message is delivered instead of dropped.

## Execution bootstrap

The worker never accepts Python text over the message channel. It compiles in three
pieces, all from the bundle:

```python
def __sourcecore_exec(capsule_id, module_source, module_name, module_path,
                      adapter_source, params_json, events_json):
    adapter_ns = {"json": json}
    exec(compile(adapter_source, "<sourcecore-adapter>", "exec"), adapter_ns)
    module = types.ModuleType(module_name)
    module.__file__ = module_path
    sys.modules[module_name] = module
    exec(compile(module_source, module_path, "exec"), module.__dict__)
    return adapter_ns["dispatch"](capsule_id, module, params_json, events_json)
```

- `module_path` is the real repository path, so a traceback in the console names
  `backend/strategy/undercut.py`, not `<string>`.
- Each run gets a fresh `types.ModuleType` and `sys.modules` entry, so no state leaks
  between fixtures.
- The adapter's `dispatch()` is the only callable the worker invokes; anything not in the
  adapter's allowlist raises `ValueError`.

## Result contract

The worker returns one `WorkerResponse` per run
(`lib/sourcecore/workerProtocol.ts`, `SOURCECORE_WORKER_PROTOCOL_VERSION = 1`):

- `runtime-status` — `loading-runtime` / `ready`, plus Python and Pyodide versions;
- `result` — `SUCCESS` | `ERROR`, parsed JSON output, `elapsedMs`, environment;
- `error` — `protocol` | `allowlist` | `input` | `runtime`, with a message.

A protocol-version mismatch, an unlisted capsule, a malformed parameter and a missing
fixture all produce distinct error kinds, so the console can say *why* a run did not
happen instead of showing a generic failure.

## Timeouts and cancellation

| Bound | Value | Location |
| --- | --- | --- |
| Runtime initialisation | 180 s | `INIT_TIMEOUT_MS` |
| Single execution | 15 s | `RUN_TIMEOUT_MS` |
| Approved events per run | 8 | `MAX_APPROVED_EVENTS` |
| Approved event string length | 96 chars | `MAX_EVENT_STRING_LENGTH` |
| Total payload characters | 2,000,000 | `MAX_MESSAGE_CHARS` |

Python calls are synchronous inside the worker, so the only authoritative cancellation is
`worker.terminate()`. Cancel therefore ends the worker and the HUD says so — the next run
cold-starts the runtime and pays the load again. There is no fake "cancelled" animation
over work that continues.

## Errors surface unchanged

A Python exception is serialised and shown in the console with the module's own message.
During browser verification the Live F1 capsule failed with
`Event identity must not contain the key separator "|"` — that message came from this
repository's fixture validator, not from the Python module, and the fix was in the
validator (`lib/sourcecore/fixtureRegistry.ts`), not in the vendor source. Upstream
identities are pipe-delimited (`1|S2|L5`) by design; see
`docs/SOURCECORE_CONFORMANCE_MATRIX.md` for the regression test added with the fix.
