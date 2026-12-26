"use client";

import React, { useState } from "react";
import { ExternalLink, FileCode2, Fingerprint, FlaskConical } from "lucide-react";
import { sourcePermalink, testPermalink } from "@/lib/sourcecore/capsuleRegistry";
import { PACKAGED_SOURCES, ADAPTER_SOURCE } from "@/lib/sourcecore/generated/sources";
import type { SourceCapsuleManifest } from "@/lib/sourcecore/types";

type Tab = "module" | "adapter" | "tests";

interface OriginalSourceViewerProps {
  capsule: SourceCapsuleManifest;
}

export function OriginalSourceViewer({ capsule }: OriginalSourceViewerProps) {
  const [tab, setTab] = useState<Tab>("module");
  const packaged = PACKAGED_SOURCES.find((entry) => entry.capsuleId === capsule.id);
  const sourceLines = (packaged?.source ?? "// packaged source unavailable").split("\n");
  const adapterLines = ADAPTER_SOURCE.split("\n");
  const testsLink = testPermalink(capsule);

  const tabs: Array<{ id: Tab; label: string }> = [
    { id: "module", label: "ORIGINAL MODULE" },
    { id: "adapter", label: "APPROVED ADAPTER" },
    { id: "tests", label: "TEST EVIDENCE" },
  ];

  return (
    <div className="space-y-3">
      <div role="tablist" aria-label="Source evidence" className="flex flex-wrap gap-1">
        {tabs.map((entry) => (
          <button
            key={entry.id}
            type="button"
            role="tab"
            id={`tab-${entry.id}`}
            aria-selected={tab === entry.id}
            aria-controls={`panel-${entry.id}`}
            onClick={() => setTab(entry.id)}
            className={`border-2 px-3 py-1.5 font-pixel text-[9px] uppercase focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-cyan-300 ${
              tab === entry.id
                ? "border-cyan-400 bg-[#082830] text-cyan-200"
                : "border-[#2d333d] bg-[#101115] text-zinc-400 hover:text-zinc-200"
            }`}
          >
            {entry.label}
          </button>
        ))}
      </div>

      {tab === "module" && (
        <div role="tabpanel" id="panel-module" aria-labelledby="tab-module" className="space-y-2">
          <div className="flex flex-wrap items-center justify-between gap-2 font-mono text-[10px] uppercase text-zinc-400">
            <span className="inline-flex items-center gap-1.5">
              <FileCode2 className="h-3.5 w-3.5 text-cyan-300" aria-hidden="true" />
              {capsule.sourcePaths[0]}
            </span>
            <a
              href={sourcePermalink(capsule, capsule.sourcePaths[0])}
              target="_blank"
              rel="noreferrer noopener"
              className="inline-flex items-center gap-1 text-cyan-300 underline decoration-cyan-500/40 hover:text-cyan-200"
            >
              View original source at commit {capsule.sourceCommit.slice(0, 7)}
              <ExternalLink className="h-3 w-3" aria-hidden="true" />
            </a>
          </div>

          <div className="overflow-auto border-2 border-[#2d333d] bg-black">
            <pre className="min-w-full font-mono text-[11px] leading-[1.6]">
              <code>
                {sourceLines.map((line, index) => (
                  <span key={index} className="flex">
                    <span
                      aria-hidden="true"
                      className="w-10 shrink-0 select-none border-r border-[#1e2229] pr-2 text-right text-zinc-600"
                    >
                      {index + 1}
                    </span>
                    <span className="whitespace-pre px-3 text-zinc-200">{line}</span>
                  </span>
                ))}
              </code>
            </pre>
          </div>

          <div className="flex flex-wrap items-start gap-2 border-l-2 border-emerald-500/50 bg-black/40 p-2.5 font-mono text-[10px] text-zinc-400">
            <Fingerprint className="mt-0.5 h-3.5 w-3.5 shrink-0 text-emerald-300" aria-hidden="true" />
            <div>
              <div className="uppercase text-emerald-300">SHA-256 of packaged bytes</div>
              <code className="break-all text-zinc-300">{capsule.sourceDigests[capsule.sourcePaths[0]]}</code>
              <p className="mt-1 text-zinc-500">
                This digest proves the bundled artifact matches the manifest. Origin is evidenced by the
                pinned public commit, not by the digest alone.
              </p>
            </div>
          </div>
        </div>
      )}

      {tab === "adapter" && (
        <div role="tabpanel" id="panel-adapter" aria-labelledby="tab-adapter" className="space-y-2">
          <p className="font-mono text-[10px] leading-relaxed text-amber-300/90">
            The adapter constructs the original input object, calls the original entry point and
            serialises the result. It contains no strategy or deduplication logic of its own.
          </p>
          <div className="overflow-auto border-2 border-[#2d333d] bg-black">
            <pre className="min-w-full font-mono text-[11px] leading-[1.6]">
              <code>
                {adapterLines.slice(0, 400).map((line, index) => (
                  <span key={index} className="flex">
                    <span
                      aria-hidden="true"
                      className="w-10 shrink-0 select-none border-r border-[#1e2229] pr-2 text-right text-zinc-600"
                    >
                      {index + 1}
                    </span>
                    <span className="whitespace-pre px-3 text-zinc-200">{line}</span>
                  </span>
                ))}
              </code>
            </pre>
          </div>
        </div>
      )}

      {tab === "tests" && (
        <div role="tabpanel" id="panel-tests" aria-labelledby="tab-tests" className="space-y-2">
          <div className="flex items-start gap-2 border-2 border-[#2d333d] bg-black/40 p-3">
            <FlaskConical className="mt-0.5 h-4 w-4 shrink-0 text-cyan-300" aria-hidden="true" />
            <div className="space-y-1.5 font-mono text-[11px] leading-relaxed text-zinc-300">
              <div className="font-pixel text-[9px] uppercase text-zinc-400">UPSTREAM TEST EVIDENCE</div>
              <p>{capsule.upstreamTestEvidence.summary}</p>
              {testsLink ? (
                <a
                  href={testsLink}
                  target="_blank"
                  rel="noreferrer noopener"
                  className="inline-flex items-center gap-1 text-cyan-300 underline decoration-cyan-500/40"
                >
                  {capsule.upstreamTestEvidence.path}
                  <ExternalLink className="h-3 w-3" aria-hidden="true" />
                </a>
              ) : (
                <p className="text-amber-300/90">
                  No upstream test file covers this module. Conformance therefore rests on the native
                  reference vectors generated from the original implementation at the pinned commit.
                </p>
              )}
              <p className="text-zinc-500">
                Fixtures: {capsule.fixtureIds.length} approved · native reference vectors are bundled in
                lib/sourcecore/generated/referenceVectors.json.
              </p>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
