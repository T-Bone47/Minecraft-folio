import React from "react";
import type { Metadata } from "next";
import { PortfolioFooter } from "@/components/navigation/PortfolioFooter";
import { PortfolioNav } from "@/components/navigation/PortfolioNav";
import { RedstoneStatusBar } from "@/components/navigation/RedstoneStatusBar";
import { VoxelBadge } from "@/components/ui/voxel";
import { HandoffNav } from "@/components/handoff/HandoffNav";
import { canonicalUrl } from "@/lib/siteMetadata";
import { Users } from "lucide-react";

export function handoffMetadata(title: string, description: string, path: string): Metadata {
  const canonical = canonicalUrl(path);
  return { title, description, alternates: canonical ? { canonical } : undefined };
}

export function HandoffPage({
  path,
  badge,
  title,
  tagline,
  description,
  children,
}: {
  path: string;
  badge: string;
  title: string;
  tagline: string;
  description: string;
  children: React.ReactNode;
}) {
  const canonical = canonicalUrl(path);
  return (
    <div className="technical-grid-bg min-h-screen text-zinc-100 flex flex-col font-sans selection:bg-amber-500 selection:text-black">
      <PortfolioNav />
      <RedstoneStatusBar />
      <HandoffNav />

      <main id="main-content" className="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 sm:py-10 space-y-6">
        <section className="space-y-3">
          <VoxelBadge tone="redstone" size="md">
            <span className="flex items-center gap-1.5">
              <Users className="h-3.5 w-3.5" aria-hidden="true" />
              {badge}
            </span>
          </VoxelBadge>
          <h1 className="text-2xl sm:text-3xl lg:text-4xl font-pixel tracking-tight text-white uppercase mc-text-shadow">{title}</h1>
          <p className="font-mono text-sm text-amber-300 font-bold">{tagline}</p>
          <p className="max-w-3xl font-mono text-xs sm:text-sm leading-relaxed text-zinc-300 bg-black/40 p-3.5 border-l-2 border-amber-500">
            {description}
          </p>
          {canonical ? null : (
            <p className="font-mono text-[10px] text-zinc-500">Preview origin: canonical links are suppressed outside production.</p>
          )}
        </section>

        {children}
      </main>

      <PortfolioFooter />
    </div>
  );
}
