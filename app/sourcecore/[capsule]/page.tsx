import React from "react";
import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { PortfolioFooter } from "@/components/navigation/PortfolioFooter";
import { PortfolioNav } from "@/components/navigation/PortfolioNav";
import { RedstoneStatusBar } from "@/components/navigation/RedstoneStatusBar";
import { SourceReactorVault } from "@/components/sourcecore/SourceReactorVault";
import { getCapsule, sourceCapsules } from "@/lib/sourcecore/capsuleRegistry";
import { canonicalUrl } from "@/lib/siteMetadata";
import { ArrowLeft } from "lucide-react";

export function generateStaticParams(): Array<{ capsule: string }> {
  return sourceCapsules.map((capsule) => ({ capsule: capsule.id }));
}

export async function generateMetadata({
  params,
}: {
  params: Promise<{ capsule: string }>;
}): Promise<Metadata> {
  const { capsule: capsuleId } = await params;
  const capsule = getCapsule(capsuleId);
  if (!capsule) return { title: "SourceCore capsule not found" };
  const path = `/sourcecore/${capsule.id}`;
  return {
    alternates: canonicalUrl(path) ? { canonical: canonicalUrl(path) } : undefined,
    title: `${capsule.title} — Frontier SourceCore`,
    description: capsule.summary,
  };
}

export default async function SourceCoreCapsulePage({
  params,
}: {
  params: Promise<{ capsule: string }>;
}) {
  const { capsule: capsuleId } = await params;
  const capsule = getCapsule(capsuleId);
  if (!capsule) notFound();

  return (
    <div className="technical-grid-bg min-h-screen text-zinc-100 flex flex-col font-sans selection:bg-red-500 selection:text-white">
      <PortfolioNav />
      <RedstoneStatusBar />

      <main id="main-content" className="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 sm:py-12 space-y-6">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <Link
            href="/sourcecore"
            className="inline-flex items-center gap-1.5 font-mono text-[10px] uppercase text-zinc-400 hover:text-zinc-100"
          >
            <ArrowLeft className="h-3.5 w-3.5" aria-hidden="true" />
            All reactor bays
          </Link>
          <span className="font-mono text-[10px] uppercase text-zinc-500">
            {capsule.repository.replace("https://github.com/", "github.com/")} @ {capsule.sourceCommit.slice(0, 7)}
          </span>
        </div>

        <h1 className="font-pixel text-xl sm:text-2xl uppercase text-white mc-text-shadow">{capsule.shortTitle}</h1>

        <SourceReactorVault initialCapsuleId={capsule.id} />
      </main>

      <PortfolioFooter />
    </div>
  );
}
