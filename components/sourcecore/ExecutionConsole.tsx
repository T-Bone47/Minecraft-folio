"use client";

import React from "react";
import { Play, Square, RotateCcw, Loader2, AlertTriangle, Cpu } from "lucide-react";
import type { CapsuleExecutionResult } from "@/lib/sourcecore/types";
import type { RuntimePhase } from "@/lib/sourcecore/workerProtocol";

const STATUS_TONE: Record<string, string> = {
  SUCCESS: "text-emerald-300 border-emerald-500/60",
  ERROR: "text-red-300 border-red-500/60",
  CANCELLED: "text-amber-300 border-amber-500/60",
};

interface ExecutionConsoleProps {
  phase: RuntimePhase;
  detail: string;
  running: boolean;
  result: CapsuleExecutionResult | null;
  error: string | null;
  canRun: boolean;
  onRun: () => void;
  onCancel: () => void;
  onReset: () => void;
}

export function ExecutionConsole({
  phase,
  detail,
  running,
  result,
  error,
  canRun,
  onRun,
  onCancel,
  onReset,
}: ExecutionConsoleProps) {
  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center gap-2">
        <button
          type="button"
          onClick={onRun}
          disabled={!canRun || running}
          className="voxel-btn voxel-btn-red inline-flex items-center gap-2 px-4 py-2 font-pixel text-[10px] uppercase text-white disabled:cursor-not-allowed disabled:opacity-50 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-cyan-300"
        >
          {running ? (
            <Loader2 className="h-3.5 w-3.5 animate-spin" aria-hidden="true" />
          ) : (
            <Play className="h-3.5 w-3.5" aria-hidden="true" />
          )}
          {running ? "Executing…" : "Execute original engine"}
        </button>

        <button
          type="button"
          onClick={onCancel}
          disabled={!running}
          className="voxel-btn inline-flex items-center gap-2 border-2 border-amber-500/60 bg-[#231a08] px-3 py-2 font-pixel text-[10px] uppercase text-amber-200 disabled:opacity-40 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-cyan-300"
        >
          <Square className="h-3.5 w-3.5" aria-hidden="true" />
          Cancel
        </button>

        <button
          type="button"
          onClick={onReset}
          className="voxel-btn inline-flex items-center gap-2 border-2 border-[#3d4450] bg-[#16181e] px-3 py-2 font-pixel text-[10px] uppercase text-zinc-300 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-cyan-300"
        >
          <RotateCcw className="h-3.5 w-3.5" aria-hidden="true" />
          Reset
        </button>
      </div>

      <p className="font-mono text-[11px] text-zinc-400" role="status" aria-live="polite">
        <span className="uppercase text-zinc-500">REACTOR:</span> {phase} — {detail}
      </p>

      {error && (
        <div
          role="alert"
          className="flex items-start gap-2 border-2 border-red-500/70 bg-[#1d0a0d] p-3 font-mono text-[11px] leading-relaxed text-red-200"
        >
          <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0 text-red-400" aria-hidden="true" />
          <div>
            <div className="font-pixel text-[9px] uppercase text-red-300">Execution failed</div>
            <p className="mt-1 whitespace-pre-wrap break-words">{error}</p>
            <p className="mt-1 text-red-300/80">
              SourceCore never substitutes a JavaScript re-implementation. Inspect the source, fix the
              input, or retry.
            </p>
          </div>
        </div>
      )}

      {result && (
        <div className="space-y-2">
          <div className="flex flex-wrap items-center gap-3 font-mono text-[10px] uppercase">
            <span className={`border-2 px-2 py-0.5 ${STATUS_TONE[result.status] ?? "text-zinc-300 border-zinc-600"}`}>
              {result.status}
            </span>
            <span className="text-zinc-500">execution</span>
            <span className="text-zinc-300">{result.executionId}</span>
            <span className="text-zinc-500">
              {result.elapsedMs !== undefined ? `${result.elapsedMs} ms` : "—"}
            </span>
            {result.environment && (
              <span className="inline-flex items-center gap-1 text-cyan-300">
                <Cpu className="h-3 w-3" aria-hidden="true" />
                Python {result.environment.pythonVersion} · Pyodide {result.environment.runtimeVersion}
              </span>
            )}
          </div>

          {result.actualOutput !== undefined && (
            <div>
              <div className="font-pixel text-[9px] uppercase text-zinc-400">ACTUAL OUTPUT</div>
              <pre
                data-testid="sourcecore-output"
                className="mt-1 max-h-72 overflow-auto border-2 border-[#2d333d] bg-black p-3 font-mono text-[11px] leading-relaxed text-emerald-200"
              >
                {JSON.stringify(result.actualOutput, null, 2)}
              </pre>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
