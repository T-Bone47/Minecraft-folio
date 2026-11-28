import React from "react";
import { Lock, ShieldAlert } from "lucide-react";
import { ATTRIBUTION_MEANINGS, OWNERSHIP_AUTHORING_QUESTIONS, OWNERSHIP_VERIFICATION_MEANINGS } from "@/lib/handoff/publicationPolicy";
import { evidenceHref, getEvidenceRef } from "@/lib/handoff/evidenceAdapter";
import { getPublishedOwnershipRecords, getWithheldOwnershipRecords, summariseOwnership } from "@/lib/handoff/ownershipRegistry";
import { PROJECT_HANDOFFS } from "@/lib/handoff/projectHandoffRegistry";

function projectName(projectId: string): string {
  return PROJECT_HANDOFFS.find((project) => project.projectId === projectId)?.displayName ?? "ASISH — The Engineering Frontier";
}

export function OwnershipLedger() {
  const summary = summariseOwnership();
  const published = getPublishedOwnershipRecords();
  const withheld = getWithheldOwnershipRecords();

  return (
    <div className="space-y-6">
      <section className="grid gap-3 sm:grid-cols-3" aria-label="Ownership summary">
        <div className="border-2 border-[#2d333d] bg-[#101115] p-3.5">
          <div className="font-pixel text-[9px] uppercase text-zinc-400">PUBLISHED CLAIMS</div>
          <div className="mt-1 font-mono text-2xl font-bold text-white">{summary.published}</div>
          <p className="mt-1 font-mono text-[10px] text-zinc-400">Records that passed every publication gate.</p>
        </div>
        <div className="border-2 border-amber-800/50 bg-[#191407] p-3.5">
          <div className="font-pixel text-[9px] uppercase text-amber-300">WITHHELD</div>
          <div className="mt-1 font-mono text-2xl font-bold text-amber-200">{summary.withheld}</div>
          <p className="mt-1 font-mono text-[10px] text-zinc-300">Listed as inventory. No authorship is asserted.</p>
        </div>
        <div className="border-2 border-[#2d333d] bg-[#101115] p-3.5">
          <div className="font-pixel text-[9px] uppercase text-zinc-400">AWAITING A CANDIDATE STATEMENT</div>
          <div className="mt-1 font-mono text-2xl font-bold text-white">{summary.awaitingCandidateStatement}</div>
          <p className="mt-1 font-mono text-[10px] text-zinc-400">Records with an empty responsibility field.</p>
        </div>
      </section>

      <section className="border-2 border-amber-700/60 bg-[#1a1608] p-4" aria-labelledby="ledger-policy">
        <h2 id="ledger-policy" className="flex items-center gap-2 font-pixel text-xs uppercase text-amber-300">
          <ShieldAlert className="h-4 w-4" aria-hidden="true" /> WHY THE LEDGER IS EMPTY
        </h2>
        <p className="mt-2 font-mono text-[11px] leading-relaxed text-zinc-200">
          A commit proves that a change exists. It does not prove who decided it, who wrote it, who reviewed it, or how
          much of it was AI-assisted. Those are personal statements, and this ledger publishes them only when the
          candidate has written and approved them. Until then, the evidence inventory below is the honest maximum.
        </p>
        <p className="mt-2 font-mono text-[10px] leading-relaxed text-zinc-400">
          Published records: {published.length === 0 ? "none." : `${published.length}.`} The candidate participation
          package needed to change that is documented in <code>docs/HANDOFF_CANDIDATE_PARTICIPATION.md</code>.
        </p>
      </section>

      <section className="space-y-2" aria-labelledby="withheld-records">
        <h2 id="withheld-records" className="font-pixel text-xs uppercase text-amber-300">WITHHELD EVIDENCE INVENTORY</h2>
        <div className="overflow-x-auto border border-[#2d333d]">
          <table className="w-full min-w-[760px] border-collapse font-mono text-[10px]">
            <caption className="sr-only">Ownership records that are withheld from publication, and the evidence that exists for each</caption>
            <thead>
              <tr className="bg-[#16181e] text-left uppercase text-zinc-400">
                <th scope="col" className="p-2">Project</th>
                <th scope="col" className="p-2">Area</th>
                <th scope="col" className="p-2">Evidence</th>
                <th scope="col" className="p-2">Verification</th>
                <th scope="col" className="p-2">Why withheld</th>
              </tr>
            </thead>
            <tbody>
              {withheld.map(({ record, reasons }) => (
                <tr key={record.id} className="border-t border-[#23262d] align-top">
                  <td className="p-2 text-zinc-300">{projectName(record.projectId)}</td>
                  <td className="p-2">
                    <div className="text-white">{record.title}</div>
                    <div className="mt-1 flex flex-wrap gap-1">
                      {record.attribution.map((kind) => (
                        <span key={kind} className="border border-[#3d4450] px-1 py-0.5 text-[9px] uppercase text-zinc-400" title={ATTRIBUTION_MEANINGS[kind]}>
                          {kind.replaceAll("_", " ")}
                        </span>
                      ))}
                    </div>
                  </td>
                  <td className="p-2">
                    <ul className="space-y-0.5">
                      {record.sourceEvidenceIds.map((id) => {
                        const evidence = getEvidenceRef(id);
                        if (!evidence) return <li key={id} className="text-red-300">{id} (missing)</li>;
                        const href = evidenceHref(evidence);
                        return (
                          <li key={id}>
                            {href ? (
                              <a href={href} target="_blank" rel="noreferrer noopener" className="text-cyan-300 hover:text-white underline decoration-dotted">
                                {evidence.path ?? evidence.id}
                              </a>
                            ) : (
                              <span className="text-zinc-500" title={evidence.note}>
                                {evidence.path ?? evidence.id} (local commit, not pushed)
                              </span>
                            )}
                          </li>
                        );
                      })}
                    </ul>
                  </td>
                  <td className="p-2 text-zinc-300">
                    {record.verificationState.replaceAll("_", " ")}
                    <div className="mt-0.5 text-[9px] leading-snug text-zinc-500">{OWNERSHIP_VERIFICATION_MEANINGS[record.verificationState]}</div>
                  </td>
                  <td className="p-2">
                    <div className="flex items-start gap-1 text-amber-200">
                      <Lock className="mt-0.5 h-3 w-3 shrink-0" aria-hidden="true" />
                      <span>{record.withholdingReason}</span>
                    </div>
                    <ul className="mt-1 space-y-0.5 text-[9px] text-zinc-500">
                      {reasons.map((reason) => <li key={reason}>— {reason}</li>)}
                    </ul>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      <div className="grid gap-4 lg:grid-cols-2">
        <section className="border border-[#2d333d] bg-[#101115] p-3.5" aria-labelledby="attribution-meanings">
          <h2 id="attribution-meanings" className="font-pixel text-[10px] uppercase text-amber-300">ATTRIBUTION CLASSIFICATIONS</h2>
          <dl className="mt-2 space-y-1.5">
            {Object.entries(ATTRIBUTION_MEANINGS).map(([kind, meaning]) => (
              <div key={kind}>
                <dt className="font-mono text-[10px] text-white">{kind.replaceAll("_", " ")}</dt>
                <dd className="font-mono text-[9px] leading-snug text-zinc-400">{meaning}</dd>
              </div>
            ))}
          </dl>
        </section>
        <section className="border border-[#2d333d] bg-[#101115] p-3.5" aria-labelledby="authoring-questions">
          <h2 id="authoring-questions" className="font-pixel text-[10px] uppercase text-amber-300">THE CANDIDATE MUST ANSWER THESE</h2>
          <ol className="mt-2 list-decimal space-y-1 pl-4">
            {OWNERSHIP_AUTHORING_QUESTIONS.map((question) => (
              <li key={question} className="font-mono text-[10px] leading-relaxed text-zinc-300">{question}</li>
            ))}
          </ol>
        </section>
      </div>
    </div>
  );
}
