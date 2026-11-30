# FRONTIER SOURCECORE — PERFORMANCE

Measurements taken on 2026-11-28 against the local production build
(`npm run build` + `npx next start -H 127.0.0.1 -p 3119`) in the packaged Chromium browser
on the development machine. These are single-machine numbers, not field data.

## Payload

| Asset | Bytes | Notes |
| --- | ---: | --- |
| `pyodide.js` loader | 17,331 | fetched by `importScripts` inside the worker |
| `pyodide.asm.wasm` | 8,645,967 | the CPython 3.13 interpreter |
| `python_stdlib.zip` | 2,416,866 | standard library bundle |
| **Runtime total** | **11,080,164 (≈10.6 MiB)** | nothing is downloaded until Execute |
| `/sourcecore` route first load JS | 136 kB | from the Next build summary |
| `/sourcecore/[capsule]` page JS | 195 B + shared 136 kB | capsule selection comes from the registry, not a per-page bundle |
| Python module bytes executed | ≈1.5 kB each | compiled into the main bundle, not fetched |

The page itself is statically prerendered; the 11 MB is deferred entirely behind the
button. That is the whole point of lazy loading it, and the HUD says so before you press
anything.

## Timings

| Measurement | Result |
| --- | --- |
| Click → first result, cold runtime (no warm worker) | **8,339 ms** wall, of which **187.1 ms** was Python execution |
| Warm execution, RaceMind (8 fixtures) | 15.4 – 36.5 ms |
| Warm execution, Live F1 (5 fixtures) | 12.3 – 38.6 ms |
| Median warm execution (13 runs) | ≈21 ms |
| Worker ready message after `loadPyodide` | reported via `runtime-status: ready`; no separate number claimed |

Interpretation: the runtime download and WebAssembly instantiation dominate the first run
by two orders of magnitude; the actual numeric work is tens of milliseconds. The 8.3 s
figure was measured with the browser's HTTP cache warm from earlier loads, so a genuinely
cold network visit will be slower than that, bounded by the 180 s init timeout.

## Cost controls

- The worker is created inside `ensureRuntime()`, which only the Execute path calls; the
  module is imported lazily and Pyodide is fetched inside the worker.
- One worker per page, reused across fixtures and capsules until Cancel or Reset, both of
  which terminate it. Re-running a fixture does not re-download anything.
- `Reset` is the explicit way to release the runtime's memory.
- Payload size is bounded before compilation (2,000,000 characters), and approved event
  sequences are capped at 8 entries.

## What was not measured

- No Lighthouse or Web Vitals run for `/sourcecore`.
- No low-end device, throttled-CPU or mobile measurement; the 8.3 s figure is a desktop
  number with a warm cache.
- No memory profiling of the Pyodide heap after repeated runs; the design relies on
  terminating the worker rather than on measuring a leak.
- No comparison against a server-side execution path, because there is no server-side
  execution path.
