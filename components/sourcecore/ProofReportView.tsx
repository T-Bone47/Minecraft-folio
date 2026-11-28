"use client";

import React, { useState } from "react";
import { ClipboardCheck, Copy, FileJson } from "lucide-react";
import type { ProofReport } from "@/lib/sourcecore/types";

export function ProofReportView({ report }: { report: ProofReport | null }) {
  const [copied, setCopied] = useState(false);

  if (!report) {
    return (
      <div className="border-2 border-dashed border-[#2d333d] p-4 font-mono text-[11px] text-zinc-500">
        The proof report is generated after a successful execution: source identity, execution mode,
        validated input, actual output, native reference, comparison, environment and limitations.
      </div>
    );
  }

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(JSON.stringify(report, null, 2));
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      setCopied(false);
    }
  };

  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="inline-flex items-center gap-2 font-pixel text-[9px] uppercase text-zinc-300">
          <ClipboardCheck className="h-3.5 w-3.5 text-emerald-300" aria-hidden="true" />
          EXECUTABLE PROOF REPORT
        </div>
        <button
          type="button"
          onClick={copy}
          className="inline-flex items-center gap-1.5 border-2 border-[#3d4450] bg-[#16181e] px-2.5 py-1 font-mono text-[10px] uppercase text-zinc-300 hover:text-white focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-cyan-300"
        >
          <Copy className="h-3 w-3" aria-hidden="true" />
          {copied ? "Copied" : "Copy JSON"}
        </button>
      </div>

      <dl className="grid gap-x-4 gap-y-2 border-2 border-[#2d333d] bg-black/50 p-3 font-mono text-[11px] sm:grid-cols-2">
        <div>
          <dt className="uppercase text-[9px] tracking-wider text-zinc-500">Project</dt>
          <dd className="text-zinc-200">{report.sourceIdentity.project}</dd>
        </div>
        <div>
          <dt className="uppercase text-[9px] tracking-wider text-zinc-500">Execution mode</dt>
          <dd className="text-emerald-300">{report.executionModeLabel}</dd>
        </div>
        <div className="sm:col-span-2">
          <dt className="uppercase text-[9px] tracking-wider text-zinc-500">Repository @ commit</dt>
          <dd className="break-all text-cyan-300">
            {report.sourceIdentity.repository}
            <span className="text-zinc-500"> @ </span>
            {report.sourceIdentity.commit}
          </dd>
        </div>
        <div>
          <dt className="uppercase text-[9px] tracking-wider text-zinc-500">Fixture</dt>
          <dd className="text-zinc-200">
            {report.input.fixtureId} — {report.input.fixtureLabel}
          </dd>
        </div>
        <div>
          <dt className="uppercase text-[9px] tracking-wider text-zinc-500">Environment</dt>
          <dd className="text-zinc-200">
            Python {report.environment.pythonVersion} · Pyodide {report.environment.runtimeVersion}
          </dd>
        </div>
        <div>
          <dt className="uppercase text-[9px] tracking-wider text-zinc-500">Conformance</dt>
          <dd
            className={
              report.comparison.status === "PASS"
                ? "text-emerald-300"
                : report.comparison.status === "FAIL"
                  ? "text-red-300"
                  : "text-amber-300"
            }
          >
            {report.comparison.status} · {report.comparison.checks.length} checks · tolerance{" "}
            {report.comparison.tolerance}
          </dd>
        </div>
        <div>
          <dt className="uppercase text-[9px] tracking-wider text-zinc-500">Native reference</dt>
          <dd className="text-zinc-200">
            {report.reference.available
              ? `available · generated ${report.reference.generatedAt}`
              : "not available for this fixture"}
          </dd>
        </div>
      </dl>

      <details className="border-2 border-[#2d333d] bg-black/50 p-3">
        <summary className="flex items-center gap-2 font-mono text-[10px] uppercase text-zinc-300">
          <FileJson className="h-3.5 w-3.5 text-cyan-300" aria-hidden="true" />
          Full report JSON
        </summary>
        <pre className="mt-2 max-h-64 overflow-auto font-mono text-[10px] leading-relaxed text-zinc-300">
          {JSON.stringify(report, null, 2)}
        </pre>
      </details>

      <div>
        <div className="font-mono text-[9px] uppercase tracking-wider text-zinc-500">Known limitations</div>
        <ul className="mt-1 list-disc space-y-1 pl-4 font-mono text-[11px] leading-relaxed text-zinc-400">
          {report.limitations.map((limitation) => (
            <li key={limitation}>{limitation}</li>
          ))}
        </ul>
      </div>

      <div className="flex flex-wrap gap-3 font-mono text-[10px] uppercase">
        {report.sourceLinks.map((link) => (
          <a
            key={link.href}
            href={link.href}
            target="_blank"
            rel="noreferrer noopener"
            className="text-cyan-300 underline decoration-cyan-500/40 hover:text-cyan-200"
          >
            {link.label}
          </a>
        ))}
      </div>
    </div>
  );
}
