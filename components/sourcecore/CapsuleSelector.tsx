import React from "react";
import { ShieldCheck, ShieldAlert, Radio, Lock } from "lucide-react";
import type { CandidateReactor } from "@/lib/sourcecore/capsuleRegistry";
import type { SourceCapsuleManifest } from "@/lib/sourcecore/types";

interface CapsuleSelectorProps {
  capsules: readonly SourceCapsuleManifest[];
  candidates: readonly CandidateReactor[];
  selectedId: string;
  onSelect: (id: string) => void;
}

function accentClasses(accent: string): { border: string; text: string; glow: string } {
  switch (accent) {
    case "telemetry-cyan":
      return { border: "border-cyan-500/70", text: "text-cyan-300", glow: "shadow-[0_0_18px_rgba(34,211,238,0.25)]" };
    case "racing-red":
      return { border: "border-red-500/70", text: "text-red-300", glow: "shadow-[0_0_18px_rgba(215,29,53,0.25)]" };
    case "warning-amber":
      return { border: "border-amber-500/60", text: "text-amber-300", glow: "" };
    default:
      return { border: "border-emerald-500/60", text: "text-emerald-300", glow: "" };
  }
}

export function CapsuleSelector({ capsules, candidates, selectedId, onSelect }: CapsuleSelectorProps) {
  return (
    <section aria-labelledby="reactor-bays" className="space-y-3">
      <div className="flex items-center justify-between border-b-2 border-zinc-800 pb-2">
        <h2 id="reactor-bays" className="font-pixel text-[11px] uppercase tracking-wider text-white mc-text-shadow">
          SOURCE REACTOR BAYS
        </h2>
        <span className="font-mono text-[10px] uppercase text-zinc-500">04 BAYS · 02 EXECUTABLE</span>
      </div>

      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        {capsules.map((capsule) => {
          const accent = accentClasses(capsule.reactor.accent);
          const selected = capsule.id === selectedId;
          return (
            <button
              key={capsule.id}
              type="button"
              onClick={() => onSelect(capsule.id)}
              aria-pressed={selected}
              className={`group relative text-left border-2 bg-[#101115]/95 p-3.5 transition-colors focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-cyan-300 ${
                selected ? `${accent.border} ${accent.glow}` : "border-[#2d333d] hover:border-zinc-600"
              }`}
            >
              <div className="flex items-center justify-between">
                <span className="font-mono text-[9px] uppercase tracking-widest text-zinc-500">
                  BAY {String(capsule.reactor.bay).padStart(2, "0")}
                </span>
                <span className={`inline-flex items-center gap-1 font-mono text-[9px] uppercase ${accent.text}`}>
                  <ShieldCheck className="h-3 w-3" aria-hidden="true" />
                  ORIGINAL SOURCE
                </span>
              </div>
              <div className="mt-2 font-pixel text-[10px] uppercase leading-relaxed text-white">
                {capsule.shortTitle}
              </div>
              <div className="mt-1 font-mono text-[10px] uppercase text-zinc-400">{capsule.projectId}</div>
              <div className="mt-2.5 font-mono text-[10px] leading-relaxed text-zinc-500 line-clamp-2">
                {capsule.sourcePaths[0]}
              </div>
              <div className="mt-3 flex items-center justify-between font-mono text-[9px] uppercase">
                <span className="text-emerald-300 flex items-center gap-1">
                  <Radio className="h-3 w-3" aria-hidden="true" />
                  BROWSER EXECUTABLE
                </span>
                <span className="text-zinc-500">{capsule.sourceCommit.slice(0, 7)}</span>
              </div>
            </button>
          );
        })}

        {candidates.map((candidate) => {
          const accent = accentClasses(candidate.accent);
          return (
            <div
              key={candidate.id}
              className="relative border-2 border-[#2d333d] bg-[#0c0d11]/95 p-3.5 opacity-90"
              aria-label={`${candidate.shortTitle} — source inspection only, not executable`}
            >
              <div className="flex items-center justify-between">
                <span className="font-mono text-[9px] uppercase tracking-widest text-zinc-600">
                  BAY {String(candidate.bay).padStart(2, "0")}
                </span>
                <span className={`inline-flex items-center gap-1 font-mono text-[9px] uppercase ${accent.text}`}>
                  <ShieldAlert className="h-3 w-3" aria-hidden="true" />
                  SOURCE ONLY
                </span>
              </div>
              <div className="mt-2 font-pixel text-[10px] uppercase leading-relaxed text-zinc-300">
                {candidate.shortTitle}
              </div>
              <div className="mt-1 font-mono text-[10px] uppercase text-zinc-500">{candidate.projectId}</div>
              <div className="mt-2.5 font-mono text-[10px] leading-relaxed text-zinc-600 line-clamp-2">
                {candidate.candidatePath}
              </div>
              <div className="mt-3 flex items-center justify-between font-mono text-[9px] uppercase">
                <span className="text-amber-400/80 flex items-center gap-1">
                  <Lock className="h-3 w-3" aria-hidden="true" />
                  NOT PROMOTED
                </span>
                <span className="text-zinc-600">{candidate.sourceCommit.slice(0, 7)}</span>
              </div>
            </div>
          );
        })}
      </div>
    </section>
  );
}
