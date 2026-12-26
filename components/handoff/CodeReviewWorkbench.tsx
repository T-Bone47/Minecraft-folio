"use client";

import React, { useState } from "react";
import { CircleAlert, FileCode2, GitCommitHorizontal, ShieldCheck } from "lucide-react";
import { REVIEW_CASES } from "@/lib/handoff/reviewCaseRegistry";
import { evidenceHref, getEvidenceRef } from "@/lib/handoff/evidenceAdapter";

export function CodeReviewWorkbench() {
  const [caseId, setCaseId] = useState(REVIEW_CASES[0].id);
  const record = REVIEW_CASES.find((item) => item.id === caseId) ?? REVIEW_CASES[0];

  return (
    <div className="space-y-5">
      <section aria-labelledby="case-list" className="space-y-2">
        <h2 id="case-list" className="font-pixel text-xs uppercase text-amber-300">SELECT A REVIEW CASE</h2>
        <div className="flex flex-wrap gap-1.5">
          {REVIEW_CASES.map((item) => (
            <button
              key={item.id}
              type="button"
              onClick={() => setCaseId(item.id)}
              aria-pressed={item.id === record.id}
              className={`max-w-full border-2 px-2.5 py-1.5 text-left font-mono text-[10px] leading-snug focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-400 ${
                item.id === record.id ? "border-amber-500 bg-[#2a2008] text-white" : "border-[#2d333d] bg-[#101115] text-zinc-300 hover:border-zinc-500"
              }`}
            >
              <span className="block text-[9px] uppercase text-zinc-500">{item.category.replaceAll("_", " ")}</span>
              {item.title}
            </button>
          ))}
        </div>
      </section>

      <section className="border-2 border-[#2d333d] bg-[#101115] p-4 space-y-3" aria-labelledby="case-title">
        <div className="flex flex-wrap items-start justify-between gap-2">
          <h2 id="case-title" className="font-pixel text-xs uppercase text-white">{record.title}</h2>
          <div className="flex flex-wrap gap-1">
            <span className="border border-amber-700/60 px-1.5 py-0.5 font-mono text-[9px] uppercase text-amber-300">
              {record.caseType.replaceAll("_", " ")}
            </span>
            <span className="border border-[#3d4450] px-1.5 py-0.5 font-mono text-[9px] uppercase text-zinc-300">
              {record.category.replaceAll("_", " ")}
            </span>
          </div>
        </div>

        <p className="border-l-2 border-cyan-600 bg-black/40 p-2 font-mono text-[10px] leading-relaxed text-zinc-200">
          <span className="uppercase text-cyan-300">Requirement: </span>
          {record.requirement}
        </p>

        <div>
          <h3 className="font-pixel text-[10px] uppercase text-zinc-400">FINDINGS</h3>
          <ul className="mt-1 space-y-1">
            {record.findings.map((finding) => (
              <li key={finding} className="flex items-start gap-1.5 font-mono text-[10px] leading-relaxed text-zinc-300">
                <CircleAlert className="mt-0.5 h-3 w-3 shrink-0 text-red-400" aria-hidden="true" />
                <span>{finding}</span>
              </li>
            ))}
          </ul>
        </div>

        <div>
          <h3 className="font-pixel text-[10px] uppercase text-zinc-400">REVIEW REASONING</h3>
          <ol className="mt-1 list-decimal space-y-1 pl-4">
            {record.reviewReasoning.map((step) => (
              <li key={step} className="font-mono text-[10px] leading-relaxed text-zinc-300">{step}</li>
            ))}
          </ol>
        </div>
      </section>

      <div className="grid gap-3 lg:grid-cols-2">
        {[
          { excerpt: record.before, heading: "BEFORE — DEFECT PRESENT", tone: "border-red-800/60", change: "DELETED / REPLACED CODE" },
          { excerpt: record.after, heading: "AFTER — CORRECTION", tone: "border-emerald-800/60", change: "ADDED CODE" },
        ].map(({ excerpt, heading, tone, change }) => {
          const evidence = getEvidenceRef(excerpt.evidenceId);
          const href = evidence ? evidenceHref(evidence) : null;
          return (
            <section key={heading} className={`border-2 ${tone} bg-[#0c0d11]`} aria-label={heading}>
              <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[#23262d] p-2">
                <h3 className="flex items-center gap-1.5 font-pixel text-[10px] uppercase text-white">
                  <FileCode2 className="h-3 w-3" aria-hidden="true" /> {heading}
                </h3>
                {href ? (
                  <a href={href} target="_blank" rel="noreferrer noopener" className="font-mono text-[9px] text-cyan-300 underline decoration-dotted hover:text-white">
                    {excerpt.sourcePath}
                  </a>
                ) : (
                  <span className="font-mono text-[9px] text-zinc-500">{excerpt.sourcePath}</span>
                )}
              </div>
              <p className="flex flex-wrap items-center gap-2 px-2 pt-2 font-mono text-[9px] uppercase text-zinc-500">
                <span className="border border-[#3d4450] px-1 py-0.5 text-zinc-300">{change}</span>
                <span>{excerpt.label}</span>
              </p>
              <pre className="overflow-x-auto p-2 font-mono text-[10px] leading-relaxed text-zinc-200" tabIndex={0}>
                <code>{excerpt.code}</code>
              </pre>
            </section>
          );
        })}
      </div>

      <section className="grid gap-3 md:grid-cols-2" aria-label="Correction and evidence">
        <div className="border border-[#2d333d] bg-[#101115] p-3">
          <h3 className="flex items-center gap-1.5 font-pixel text-[10px] uppercase text-emerald-300">
            <ShieldCheck className="h-3 w-3" aria-hidden="true" /> CORRECTIVE APPROACH
          </h3>
          <p className="mt-1.5 font-mono text-[10px] leading-relaxed text-zinc-300">{record.correctiveApproach}</p>
          <h4 className="mt-3 font-pixel text-[9px] uppercase text-zinc-400">TEST EVIDENCE</h4>
          <ul className="mt-1 space-y-1">
            {record.testEvidenceIds.map((id) => {
              const evidence = getEvidenceRef(id);
              const href = evidence ? evidenceHref(evidence) : null;
              return (
                <li key={id}>
                  {href && evidence ? (
                    <a href={href} target="_blank" rel="noreferrer noopener" className="font-mono text-[10px] text-cyan-300 underline decoration-dotted hover:text-white">
                      {evidence.path ?? evidence.label}
                    </a>
                  ) : evidence ? (
                    <span className="font-mono text-[10px] text-zinc-500" title={evidence.note}>
                      {evidence.path ?? evidence.label} (local commit, not pushed)
                    </span>
                  ) : (
                    <span className="font-mono text-[10px] text-red-300">{id} (missing)</span>
                  )}
                </li>
              );
            })}
          </ul>
        </div>
        <div className="border border-[#2d333d] bg-[#101115] p-3">
          <h3 className="flex items-center gap-1.5 font-pixel text-[10px] uppercase text-amber-300">
            <GitCommitHorizontal className="h-3 w-3" aria-hidden="true" /> PROVENANCE
          </h3>
          <p className="mt-1.5 font-mono text-[10px] leading-relaxed text-zinc-300">{record.provenanceNote}</p>
          <dl className="mt-2 grid grid-cols-2 gap-1 font-mono text-[9px] uppercase text-zinc-500">
            <div><dt>before commit</dt><dd className="text-zinc-300">{record.beforeCommit ?? "not pinned"}</dd></div>
            <div><dt>after commit</dt><dd className="text-zinc-300">{record.afterCommit ?? "not pinned"}</dd></div>
          </dl>
          <h4 className="mt-3 font-pixel text-[9px] uppercase text-zinc-400">REMAINING LIMITATIONS</h4>
          <ul className="mt-1 space-y-1">
            {record.limitations.map((item) => <li key={item} className="font-mono text-[10px] leading-relaxed text-zinc-400">— {item}</li>)}
          </ul>
        </div>
      </section>

      <p className="font-mono text-[10px] leading-relaxed text-zinc-500">
        Candidate-authored review reasoning has not been supplied. The reasoning above belongs to the audit, and there
        is no first-person claim on this page. The authoring questions are in{" "}
        <code>docs/HANDOFF_CODE_REVIEW_LAB.md</code>.
      </p>
    </div>
  );
}
