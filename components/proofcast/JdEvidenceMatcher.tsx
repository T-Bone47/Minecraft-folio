"use client";

import React, { useState } from "react";
import Link from "next/link";
import { AlertTriangle, CheckCircle2, CircleDot, ScanSearch, X } from "lucide-react";
import {
  analyseJobDescription,
  projectLinkFor,
  type JdEvidenceReport,
} from "@/lib/roleforge/jdEvidenceReport";
import type { EvidenceMatchResult } from "@/lib/roleforge/types";

const MAX_JD_LENGTH = 20_000;

function ProjectLinks({ projectIds }: { projectIds: string[] }) {
  const links = projectIds
    .map((id) => ({ id, href: projectLinkFor(id) }))
    .filter((entry): entry is { id: string; href: string } => Boolean(entry.href));

  if (links.length === 0) return null;

  return (
    <span className="inline-flex flex-wrap gap-2">
      {links.map((link) => (
        <Link
          key={link.id}
          href={link.href}
          className="text-[10px] font-mono text-[#00d2be] hover:text-white underline decoration-dotted"
        >
          open case study →
        </Link>
      ))}
    </span>
  );
}

function MatchRow({ match, tone }: { match: EvidenceMatchResult; tone: "direct" | "adjacent" }) {
  return (
    <li className="border border-zinc-800 bg-black/40 p-3 space-y-1.5">
      <div className="flex flex-wrap items-center gap-2">
        <span
          className={
            tone === "direct"
              ? "text-[10px] font-mono px-1.5 py-0.5 bg-emerald-950/70 border border-emerald-700 text-emerald-300"
              : "text-[10px] font-mono px-1.5 py-0.5 bg-amber-950/60 border border-amber-700 text-amber-300"
          }
        >
          {match.strength}
        </span>
        <span className="text-xs font-mono font-bold text-white">{match.requirement.skillName}</span>
        <span className="text-[10px] font-mono text-zinc-500">{match.requirement.priority}</span>
        <ProjectLinks projectIds={match.supportingProjectIds} />
      </div>
      <p className="text-[11px] font-mono text-zinc-400 leading-relaxed">{match.reason}</p>
    </li>
  );
}

/**
 * Paste-a-JD matcher. Everything runs in this tab: the text is never uploaded,
 * and the result is counts plus reasons, never a fit percentage.
 */
export function JdEvidenceMatcher() {
  const [text, setText] = useState("");
  const [report, setReport] = useState<JdEvidenceReport | null>(null);

  function run(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setReport(analyseJobDescription(text));
  }

  function reset() {
    setText("");
    setReport(null);
  }

  return (
    <div className="space-y-4">
      <div className="flex flex-col sm:flex-row sm:items-end justify-between gap-2 border-b-2 border-zinc-800/80 pb-3">
        <h2 className="text-sm sm:text-base font-pixel uppercase text-white flex items-center gap-2 mc-text-shadow">
          <ScanSearch className="w-4 h-4 text-red-400" />
          <span>Paste a job description</span>
        </h2>
        <span className="text-[10px] font-mono text-zinc-500 uppercase">
          runs in this tab · nothing is uploaded
        </span>
      </div>

      <form onSubmit={run} className="space-y-3">
        <label className="block space-y-1">
          <span className="sr-only">Job description text</span>
          <textarea
            value={text}
            onChange={(event) => setText(event.target.value.slice(0, MAX_JD_LENGTH))}
            rows={7}
            spellCheck={false}
            className="w-full bg-black/60 border-2 border-zinc-800 focus:border-red-500 outline-none p-3 font-mono text-[11px] text-zinc-200 resize-y"
            placeholder={"Paste the requirements section from a job posting.\n\nExample: Strong Python and FastAPI experience required. Real-time telemetry pipelines (UDP) a plus. Kubernetes and Terraform preferred."}
          />
        </label>

        <div className="flex flex-wrap items-center gap-3">
          <button
            type="submit"
            className="voxel-btn voxel-btn-redstone px-4 py-2 font-pixel text-xs text-white flex items-center gap-2"
          >
            <ScanSearch className="w-3.5 h-3.5" />
            <span>MATCH REQUIREMENTS</span>
          </button>
          {(text.length > 0 || report) && (
            <button
              type="button"
              onClick={reset}
              className="font-mono text-[11px] text-zinc-400 hover:text-white flex items-center gap-1"
            >
              <X className="w-3 h-3" />
              clear
            </button>
          )}
          <span className="ml-auto font-mono text-[10px] text-zinc-600">
            {text.length}/{MAX_JD_LENGTH}
          </span>
        </div>
      </form>

      {report && (
        <div className="space-y-4">
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-2 font-mono text-[11px]">
            <div className="border border-zinc-800 bg-black/40 p-2.5">
              <span className="block text-[9px] uppercase text-zinc-500">Recognised</span>
              <strong className="text-white">{report.recognisedRequirements}</strong>
            </div>
            <div className="border border-emerald-900 bg-emerald-950/30 p-2.5">
              <span className="block text-[9px] uppercase text-emerald-600">Direct evidence</span>
              <strong className="text-emerald-300">{report.direct.length}</strong>
            </div>
            <div className="border border-amber-900 bg-amber-950/20 p-2.5">
              <span className="block text-[9px] uppercase text-amber-600">Adjacent only</span>
              <strong className="text-amber-300">{report.adjacent.length}</strong>
            </div>
            <div className="border border-red-900 bg-red-950/20 p-2.5">
              <span className="block text-[9px] uppercase text-red-600">Disclosed gaps</span>
              <strong className="text-red-300">{report.gaps.length}</strong>
            </div>
          </div>

          <p className="text-[10px] font-mono text-zinc-500 leading-relaxed border-l-2 border-zinc-700 pl-3">
            {report.limitation}
          </p>

          {report.recognisedRequirements === 0 ? (
            <p className="font-mono text-xs text-zinc-400 border border-zinc-800 bg-black/40 p-3">
              Nothing in that text mapped to the verification vocabulary. That means this page cannot
              speak to it — not that the requirement is unmatched.
            </p>
          ) : (
            <>
              {report.direct.length > 0 && (
                <section className="space-y-2">
                  <h3 className="font-pixel text-[11px] uppercase text-emerald-300 flex items-center gap-2">
                    <CheckCircle2 className="w-3.5 h-3.5" />
                    Direct evidence
                  </h3>
                  <ul className="space-y-2">
                    {report.direct.map((match) => (
                      <MatchRow key={match.requirement.id} match={match} tone="direct" />
                    ))}
                  </ul>
                </section>
              )}

              {report.requiredAdjacent.length > 0 && (
                <section className="space-y-2">
                  <h3 className="font-pixel text-[11px] uppercase text-red-300 flex items-center gap-2">
                    <AlertTriangle className="w-3.5 h-3.5" />
                    Required by the posting, adjacent evidence only
                  </h3>
                  <p className="text-[10px] font-mono text-zinc-500">
                    These are the lines to interrogate in an interview: the posting asks for them by
                    name, and nothing here implements them specifically.
                  </p>
                  <ul className="space-y-2">
                    {report.requiredAdjacent.map((match) => (
                      <MatchRow key={`required-${match.requirement.id}`} match={match} tone="adjacent" />
                    ))}
                  </ul>
                </section>
              )}

              {report.adjacent.length > 0 && (
                <section className="space-y-2">
                  <h3 className="font-pixel text-[11px] uppercase text-amber-300 flex items-center gap-2">
                    <CircleDot className="w-3.5 h-3.5" />
                    Adjacent, not direct
                  </h3>
                  <ul className="space-y-2">
                    {report.adjacent.map((match) => (
                      <MatchRow key={match.requirement.id} match={match} tone="adjacent" />
                    ))}
                  </ul>
                </section>
              )}

              {report.gaps.length > 0 && (
                <section className="space-y-2">
                  <h3 className="font-pixel text-[11px] uppercase text-red-300 flex items-center gap-2">
                    <AlertTriangle className="w-3.5 h-3.5" />
                    Disclosed gaps — no public evidence
                  </h3>
                  <ul className="space-y-1.5">
                    {report.gaps.map((gap) => (
                      <li
                        key={`${gap.skillName}-${gap.priority}`}
                        className="border border-red-900/60 bg-red-950/10 p-2.5 font-mono text-[11px]"
                      >
                        <span className="text-red-300 font-bold">{gap.skillName}</span>
                        <span className="text-zinc-500"> · {gap.priority}</span>
                        <p className="text-zinc-400 mt-1 leading-relaxed">{gap.reason}</p>
                      </li>
                    ))}
                  </ul>
                </section>
              )}
            </>
          )}

          {report.unparsedLines.length > 0 && (
            <section className="space-y-2">
              <h3 className="font-pixel text-[11px] uppercase text-zinc-400 flex items-center gap-2">
                <AlertTriangle className="w-3.5 h-3.5" />
                Lines with no entry in my vocabulary
              </h3>
              <p className="text-[10px] font-mono text-zinc-500">
                Not claimed and not scored. If one of these matters for the role, ask me directly.
              </p>
              <ul className="space-y-1">
                {report.unparsedLines.map((line, index) => (
                  <li
                    key={`${index}-${line.slice(0, 12)}`}
                    className="font-mono text-[10px] text-zinc-500 border-l-2 border-zinc-800 pl-2"
                  >
                    {line}
                  </li>
                ))}
              </ul>
            </section>
          )}
        </div>
      )}
    </div>
  );
}
