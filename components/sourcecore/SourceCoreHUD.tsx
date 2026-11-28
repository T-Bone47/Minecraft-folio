import React from "react";
import type { RuntimePhase } from "@/lib/sourcecore/workerProtocol";

const PHASE_STYLE: Record<RuntimePhase, { label: string; dot: string; text: string }> = {
  idle: { label: "RUNTIME IDLE", dot: "bg-zinc-500", text: "text-zinc-300" },
  "loading-runtime": { label: "LOADING RUNTIME", dot: "bg-cyan-400 animate-pulse", text: "text-cyan-300" },
  ready: { label: "RUNTIME READY", dot: "bg-emerald-400", text: "text-emerald-300" },
  executing: { label: "EXECUTING", dot: "bg-cyan-400 animate-pulse", text: "text-cyan-300" },
  cancelled: { label: "CANCELLED", dot: "bg-amber-400", text: "text-amber-300" },
  error: { label: "RUNTIME ERROR", dot: "bg-red-500", text: "text-red-300" },
};

interface SourceCoreHUDProps {
  phase: RuntimePhase;
  detail: string;
  pythonVersion: string | null;
  verifiedCapsules: number;
  totalCapsules: number;
}

export function SourceCoreHUD({
  phase,
  detail,
  pythonVersion,
  verifiedCapsules,
  totalCapsules,
}: SourceCoreHUDProps) {
  const style = PHASE_STYLE[phase];
  return (
    <div className="voxel-panel-deepslate border-2 border-[#2d333d] p-3 sm:p-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-2" role="status" aria-live="polite">
          <span className={`inline-block h-2.5 w-2.5 ${style.dot}`} aria-hidden="true" />
          <span className={`font-pixel text-[10px] uppercase tracking-wider ${style.text}`}>{style.label}</span>
          <span className="font-mono text-[11px] text-zinc-400 hidden sm:inline">{detail}</span>
        </div>
        <div className="flex flex-wrap items-center gap-4 font-mono text-[10px] uppercase text-zinc-400">
          <span>
            CAPSULES <span className="text-emerald-300">{verifiedCapsules}</span>/{totalCapsules} EXECUTABLE
          </span>
          <span>
            PYTHON{" "}
            <span className="text-cyan-300">{pythonVersion ? pythonVersion : "NOT LOADED"}</span>
          </span>
          <span className="text-amber-300/80">PYODIDE IS LAZY-LOADED</span>
        </div>
      </div>
      <p className="mt-2 font-mono text-[11px] text-zinc-500 sm:hidden">{detail}</p>
    </div>
  );
}
