import React from "react";
import type { Metadata } from "next";
import Link from "next/link";
import { PortfolioFooter } from "@/components/navigation/PortfolioFooter";
import { PortfolioNav } from "@/components/navigation/PortfolioNav";
import { RedstoneStatusBar } from "@/components/navigation/RedstoneStatusBar";
import { SourceReactorVault } from "@/components/sourcecore/SourceReactorVault";
import { VoxelBadge } from "@/components/ui/voxel";
import { canonicalUrl } from "@/lib/siteMetadata";
import { Cpu, ExternalLink, FlaskConical, ShieldCheck } from "lucide-react";

export const metadata: Metadata = {
  alternates: canonicalUrl("/sourcecore") ? { canonical: canonicalUrl("/sourcecore") } : undefined,
  title: "Frontier SourceCore — Execute Original Engineering",
  description:
    "Execute pinned original source modules from RaceMind AI and Live F1 Intelligence in a WebAssembly Python runtime, then compare the result against native reference vectors.",
};

export default function SourceCorePage() {
  return (
    <div className="technical-grid-bg min-h-screen text-zinc-100 flex flex-col font-sans selection:bg-red-500 selection:text-white">
      <PortfolioNav />
      <RedstoneStatusBar />

      <main id="main-content" className="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 sm:py-12 space-y-8">
        <section className="space-y-3">
          <VoxelBadge tone="redstone" size="md">
            <span className="flex items-center gap-1.5">
              <Cpu className="h-3.5 w-3.5" />
              SOURCECORE — EXECUTABLE ENGINEERING PROOF VAULT
            </span>
          </VoxelBadge>

          <h1 className="text-2xl sm:text-3xl lg:text-4xl font-pixel tracking-tight text-white uppercase mc-text-shadow">
            THE SOURCE REACTOR VAULT
          </h1>
          <p className="font-mono text-sm text-[#00d2be] font-bold">
            Don&apos;t just trust the demonstration. Execute the original engineering.
          </p>
          <p className="max-w-3xl font-mono text-xs sm:text-sm leading-relaxed text-zinc-300 bg-black/40 p-3.5 border-l-2 border-red-500">
            Each reactor runs a pinned, audited Python module from an independent project inside a
            WebAssembly Python runtime in your browser. The output is compared field by field against a
            native Python reference generated from the same commit. Nothing is re-implemented in
            JavaScript, and nothing is claimed as executed unless it executed.
          </p>

          <div className="flex flex-wrap gap-2 font-mono text-[10px] uppercase">
            <span className="inline-flex items-center gap-1.5 border border-emerald-500/50 bg-[#0d2818] px-2 py-1 text-emerald-300">
              <ShieldCheck className="h-3 w-3" aria-hidden="true" /> source-locked capsules
            </span>
            <span className="inline-flex items-center gap-1.5 border border-cyan-500/50 bg-[#082830] px-2 py-1 text-cyan-300">
              <FlaskConical className="h-3 w-3" aria-hidden="true" /> native reference conformance
            </span>
            <Link
              href="/multiverse"
              className="inline-flex items-center gap-1.5 border border-[#3d4450] bg-[#16181e] px-2 py-1 text-zinc-300 hover:text-white"
            >
              <ExternalLink className="h-3 w-3" aria-hidden="true" /> project portals
            </Link>
          </div>
        </section>

        <SourceReactorVault />

        <section className="grid gap-4 md:grid-cols-3" aria-label="Scope of the claim">
          <div className="border-2 border-[#2d333d] bg-[#101115] p-4">
            <div className="font-pixel text-[9px] uppercase text-emerald-300">WHAT IS PROVEN</div>
            <p className="mt-1.5 font-mono text-[11px] leading-relaxed text-zinc-300">
              The exact packaged bytes match the audited digest, the function executes in a real Python
              runtime, and its output matches a native run of the same commit.
            </p>
          </div>
          <div className="border-2 border-[#2d333d] bg-[#101115] p-4">
            <div className="font-pixel text-[9px] uppercase text-amber-300">WHAT IS NOT PROVEN</div>
            <p className="mt-1.5 font-mono text-[11px] leading-relaxed text-zinc-300">
              A digest in the same bundle is not independent proof of origin, and one module does not
              demonstrate the whole parent repository.
            </p>
          </div>
          <div className="border-2 border-[#2d333d] bg-[#101115] p-4">
            <div className="font-pixel text-[9px] uppercase text-red-300">WHAT IS NEVER DONE</div>
            <p className="mt-1.5 font-mono text-[11px] leading-relaxed text-zinc-300">
              No arbitrary Python input, no repository URL fetch, no package installation, no fake
              success animation and no silent fallback to a JavaScript re-implementation.
            </p>
          </div>
        </section>
      </main>

      <PortfolioFooter />
    </div>
  );
}
