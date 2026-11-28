"use client";

import React, { useState } from "react";
import Link from "next/link";
import { AlertTriangle, CheckCircle2, ExternalLink, RotateCcw, Scale } from "lucide-react";
import { DECISION_RECORDS, getSelectedAlternative } from "@/lib/handoff/decisionRegistry";
import { evidenceHref, getEvidenceRef } from "@/lib/handoff/evidenceAdapter";
import { executableCapsulesFor } from "@/lib/handoff/evidenceAdapter";
import { PROJECT_HANDOFFS } from "@/lib/handoff/projectHandoffRegistry";

const PROVENANCE_LABEL: Record<string, { label: string; tone: string }> = {
  REPOSITORY_DOCUMENTED: { label: "RATIONALE QUOTED FROM COMMITTED DOCUMENTATION", tone: "border-emerald-700/60 text-emerald-300" },
  RETROSPECTIVE_ANALYSIS: { label: "RETROSPECTIVE ANALYSIS — NOT A RECORDED DECISION", tone: "border-amber-700/60 text-amber-300" },
  CANDIDATE_STATEMENT: { label: "CANDIDATE STATEMENT", tone: "border-cyan-700/60 text-cyan-300" },
};

function projectName(projectId: string): string {
  return PROJECT_HANDOFFS.find((project) => project.projectId === projectId)?.displayName ?? "ASISH — Engineering Frontier";
}

export function DecisionCourt() {
  const [recordId, setRecordId] = useState(DECISION_RECORDS[0].id);
  const record = DECISION_RECORDS.find((item) => item.id === recordId) ?? DECISION_RECORDS[0];
  const selected = getSelectedAlternative(record);
  const [alternativeId, setAlternativeId] = useState(selected?.id ?? record.alternatives[0].id);
  const inspected = record.alternatives.find((item) => item.id === alternativeId) ?? record.alternatives[0];
  const provenance = PROVENANCE_LABEL[record.rationaleProvenance];
  const capsules = record.projectId === "portfolio" ? [] : executableCapsulesFor(record.projectId);

  function chooseRecord(id: string) {
    setRecordId(id);
    const next = DECISION_RECORDS.find((item) => item.id === id);
    const nextSelected = next ? getSelectedAlternative(next) : null;
    setAlternativeId(nextSelected?.id ?? next?.alternatives[0].id ?? "");
  }

  return (
    <div className="space-y-5">
      <section aria-labelledby="decision-list" className="space-y-2">
        <h2 id="decision-list" className="font-pixel text-xs uppercase text-amber-300">SELECT A DECISION</h2>
        <div className="flex flex-wrap gap-1.5">
          {DECISION_RECORDS.map((item) => (
            <button
              key={item.id}
              type="button"
              onClick={() => chooseRecord(item.id)}
              aria-pressed={item.id === record.id}
              className={`border-2 px-2.5 py-1.5 text-left font-mono text-[10px] leading-snug transition-colors focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-400 ${
                item.id === record.id
                  ? "border-amber-500 bg-[#2a2008] text-white"
                  : "border-[#2d333d] bg-[#101115] text-zinc-300 hover:border-zinc-500"
              }`}
            >
              <span className="block text-[9px] uppercase text-zinc-500">{projectName(item.projectId)}</span>
              {item.title}
            </button>
          ))}
        </div>
      </section>

      <section className="border-2 border-[#2d333d] bg-[#101115] p-4 space-y-3" aria-labelledby="decision-context">
        <div className="flex flex-wrap items-start justify-between gap-2">
          <h2 id="decision-context" className="font-pixel text-xs uppercase text-white">{record.title}</h2>
          <span className={`border px-1.5 py-0.5 font-mono text-[9px] uppercase ${provenance.tone}`}>{provenance.label}</span>
        </div>
        <p className="font-mono text-[11px] leading-relaxed text-zinc-300">{record.context}</p>

        <div className="grid gap-3 md:grid-cols-2">
          <div>
            <h3 className="font-pixel text-[10px] uppercase text-zinc-400">CONSTRAINTS</h3>
            <ul className="mt-1 space-y-1">
              {record.constraints.map((constraint) => (
                <li key={constraint} className="font-mono text-[10px] leading-relaxed text-zinc-300">— {constraint}</li>
              ))}
            </ul>
          </div>
          <div>
            <h3 className="font-pixel text-[10px] uppercase text-zinc-400">EVIDENCE IN THE COURT</h3>
            <ul className="mt-1 space-y-1">
              {record.evidenceIds.map((id) => {
                const evidence = getEvidenceRef(id);
                if (!evidence) return <li key={id} className="font-mono text-[10px] text-red-300">{id} (missing)</li>;
                const href = evidenceHref(evidence);
                return (
                  <li key={id}>
                    {href ? (
                      <a href={href} target="_blank" rel="noreferrer noopener" className="inline-flex items-center gap-1 font-mono text-[10px] text-cyan-300 hover:text-white">
                        {evidence.path ?? evidence.label} <ExternalLink className="h-3 w-3" aria-hidden="true" />
                      </a>
                    ) : (
                      <span className="font-mono text-[10px] text-zinc-500" title={evidence.note}>
                        {evidence.path ?? evidence.label} (local commit, not pushed)
                      </span>
                    )}
                  </li>
                );
              })}
            </ul>
          </div>
        </div>
      </section>

      <section aria-labelledby="alternatives" className="space-y-2">
        <h2 id="alternatives" className="flex items-center gap-2 font-pixel text-xs uppercase text-amber-300">
          <Scale className="h-4 w-4" aria-hidden="true" /> COMPARE THE ALTERNATIVES
        </h2>
        <fieldset>
          <legend className="sr-only">Choose an alternative to inspect</legend>
          <div className="grid gap-2 md:grid-cols-2">
            {record.alternatives.map((alternative) => {
              const isChosen = record.selectedAlternativeId === alternative.id;
              return (
                <label
                  key={alternative.id}
                  className={`block cursor-pointer border-2 p-3 focus-within:outline focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-amber-400 ${
                    alternative.id === inspected.id ? "border-cyan-500 bg-[#0c1a1d]" : "border-[#2d333d] bg-[#101115]"
                  }`}
                >
                  <span className="flex items-start gap-2">
                    <input
                      type="radio"
                      name="decision-alternative"
                      value={alternative.id}
                      checked={alternative.id === inspected.id}
                      onChange={() => setAlternativeId(alternative.id)}
                      className="mt-0.5 accent-cyan-400"
                    />
                    <span>
                      <span className="block font-mono text-[11px] text-white">{alternative.title}</span>
                      <span className={`mt-1 inline-block font-mono text-[9px] uppercase ${isChosen ? "text-emerald-300" : "text-zinc-500"}`}>
                        {isChosen ? "selected in the repository" : "not selected"}
                      </span>
                    </span>
                  </span>
                </label>
              );
            })}
          </div>
        </fieldset>
      </section>

      <div className="grid gap-3 md:grid-cols-3">
        <div className="border border-emerald-800/40 bg-[#0d1a12] p-3">
          <h3 className="font-pixel text-[10px] uppercase text-emerald-300">ADVANTAGES</h3>
          <ul className="mt-1 space-y-1">
            {inspected.advantages.map((item) => <li key={item} className="font-mono text-[10px] leading-relaxed text-zinc-200">+ {item}</li>)}
          </ul>
        </div>
        <div className="border border-amber-800/40 bg-[#191407] p-3">
          <h3 className="font-pixel text-[10px] uppercase text-amber-300">DISADVANTAGES</h3>
          <ul className="mt-1 space-y-1">
            {inspected.disadvantages.map((item) => <li key={item} className="font-mono text-[10px] leading-relaxed text-zinc-200">− {item}</li>)}
          </ul>
        </div>
        <div className="border border-red-800/40 bg-[#190d0d] p-3">
          <h3 className="flex items-center gap-1 font-pixel text-[10px] uppercase text-red-300">
            <AlertTriangle className="h-3 w-3" aria-hidden="true" /> RISKS
          </h3>
          <ul className="mt-1 space-y-1">
            {inspected.risks.map((item) => <li key={item} className="font-mono text-[10px] leading-relaxed text-zinc-200">! {item}</li>)}
          </ul>
        </div>
      </div>

      <section className="grid gap-3 md:grid-cols-2" aria-label="Outcome of the decision">
        <div className="border-2 border-[#2d333d] bg-[#101115] p-3.5">
          <h3 className="flex items-center gap-1.5 font-pixel text-[10px] uppercase text-emerald-300">
            <CheckCircle2 className="h-3 w-3" aria-hidden="true" /> SELECTED: {selected?.title ?? "unknown"}
          </h3>
          <p className="mt-1.5 font-mono text-[10px] leading-relaxed text-zinc-300">{record.rationale}</p>
          <h4 className="mt-3 font-pixel text-[9px] uppercase text-zinc-400">OBSERVED CONSEQUENCES</h4>
          <ul className="mt-1 space-y-1">
            {record.consequences.map((item) => <li key={item} className="font-mono text-[10px] leading-relaxed text-zinc-300">— {item}</li>)}
          </ul>
        </div>
        <div className="border-2 border-[#2d333d] bg-[#101115] p-3.5">
          <h3 className="flex items-center gap-1.5 font-pixel text-[10px] uppercase text-amber-300">
            <RotateCcw className="h-3 w-3" aria-hidden="true" /> WHAT WOULD REOPEN IT
          </h3>
          <ul className="mt-1.5 space-y-1">
            {record.reconsiderationConditions.map((item) => <li key={item} className="font-mono text-[10px] leading-relaxed text-zinc-300">— {item}</li>)}
          </ul>
          <p className="mt-3 border-l-2 border-zinc-600 pl-2 font-mono text-[9px] leading-relaxed text-zinc-400">{record.attributionStatus}</p>
        </div>
      </section>

      {capsules.length ? (
        <div className="border-2 border-emerald-800/50 bg-[#0d1a12] p-3">
          <h3 className="font-pixel text-[10px] uppercase text-emerald-300">TEST THE DECISION AGAINST REAL EXECUTION</h3>
          {capsules.map((capsule) => (
            <Link key={capsule.capsuleId} href={capsule.href} className="mt-1 block font-mono text-[10px] text-emerald-200 underline decoration-dotted hover:text-white">
              Execute the pinned module for this project ({capsule.paths[0]})
            </Link>
          ))}
        </div>
      ) : (
        <p className="font-mono text-[10px] text-zinc-500">
          No executable capsule exists for this project, so this decision is supported by source and tests only.
        </p>
      )}
    </div>
  );
}
