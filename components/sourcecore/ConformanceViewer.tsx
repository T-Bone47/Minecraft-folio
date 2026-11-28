import React from "react";
import { CheckCircle2, XCircle, MinusCircle, GitCompare } from "lucide-react";
import type { ConformanceReport } from "@/lib/sourcecore/types";

const MAX_ROWS = 60;

function formatValue(value: unknown): string {
  if (value === null) return "null";
  if (typeof value === "string") return value;
  return String(value);
}

export function ConformanceViewer({ report }: { report: ConformanceReport | null }) {
  if (!report) {
    return (
      <div className="border-2 border-dashed border-[#2d333d] p-4 font-mono text-[11px] text-zinc-500">
        No comparison yet. Execute the capsule and the browser output will be compared against the
        native Python reference vector for the same fixture.
      </div>
    );
  }

  const tone =
    report.status === "PASS"
      ? "border-emerald-500/60 text-emerald-300"
      : report.status === "FAIL"
        ? "border-red-500/60 text-red-300"
        : "border-amber-500/60 text-amber-300";
  const Icon = report.status === "PASS" ? CheckCircle2 : report.status === "FAIL" ? XCircle : MinusCircle;
  const rows = report.checks.slice(0, MAX_ROWS);

  return (
    <div className="space-y-3">
      <div className={`flex flex-wrap items-center gap-2 border-2 px-3 py-2 font-mono text-[10px] uppercase ${tone}`}>
        <Icon className="h-4 w-4" aria-hidden="true" />
        <span className="font-pixel text-[9px]">CONFORMANCE {report.status}</span>
        <span className="text-zinc-400">
          fixture {report.referenceFixtureId} · tolerance {report.tolerance}
        </span>
      </div>
      <p className="font-mono text-[11px] leading-relaxed text-zinc-400">{report.note}</p>

      {rows.length > 0 && (
        <div className="overflow-x-auto border-2 border-[#2d333d]">
          <table className="w-full border-collapse font-mono text-[11px]">
            <caption className="sr-only">
              Field-by-field comparison between browser execution and the native Python reference
            </caption>
            <thead>
              <tr className="bg-[#16181e] text-left uppercase text-[9px] tracking-wider text-zinc-400">
                <th scope="col" className="px-2.5 py-2">Field</th>
                <th scope="col" className="px-2.5 py-2">Native reference</th>
                <th scope="col" className="px-2.5 py-2">Browser actual</th>
                <th scope="col" className="px-2.5 py-2">Result</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((check) => (
                <tr key={check.path} className="border-t border-[#23262d]">
                  <th scope="row" className="px-2.5 py-1.5 text-left font-normal text-zinc-300">
                    {check.path || "(root)"}
                  </th>
                  <td className="px-2.5 py-1.5 text-zinc-400">{formatValue(check.expected)}</td>
                  <td className="px-2.5 py-1.5 text-cyan-300">{formatValue(check.actual)}</td>
                  <td className={`px-2.5 py-1.5 ${check.passed ? "text-emerald-300" : "text-red-300"}`}>
                    {check.passed ? "match" : "diverge"}
                    <span className="ml-1 text-[9px] uppercase text-zinc-600">{check.comparator}</span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {report.checks.length > MAX_ROWS && (
        <p className="font-mono text-[10px] text-zinc-500">
          Showing {MAX_ROWS} of {report.checks.length} checks. The full set is included in the proof
          report JSON.
        </p>
      )}

      <p className="flex items-center gap-1.5 font-mono text-[10px] text-zinc-500">
        <GitCompare className="h-3 w-3" aria-hidden="true" />
        Reference commit: {report.referenceSourceCommit ?? "not recorded"}
      </p>
    </div>
  );
}
