import React from "react";
import Link from "next/link";
import { ClipboardList, ExternalLink, Info } from "lucide-react";
import { ENGINEERING_TASKS } from "@/lib/handoff/taskRegistry";
import { PROJECT_HANDOFFS } from "@/lib/handoff/projectHandoffRegistry";

const TONE: Record<string, string> = {
  PROPOSED: "border-amber-700/60 text-amber-300",
  OPEN: "border-emerald-700/60 text-emerald-300",
  COMPLETED: "border-cyan-700/60 text-cyan-300",
};

export function EngineeringTaskBoard() {
  return (
    <div className="space-y-4">
      <div className="border-2 border-amber-700/50 bg-[#1a1607] p-3.5" role="note">
        <div className="flex items-center gap-2 font-pixel text-[10px] uppercase text-amber-300">
          <Info className="h-3.5 w-3.5" aria-hidden="true" /> PROPOSED EXERCISES, NOT FILED ISSUES
        </div>
        <p className="mt-1.5 font-mono text-[10px] leading-relaxed text-zinc-200">
          Every task below is marked PROPOSED and has no issue URL. The open pull requests in these repositories at audit
          time were unrelated dataset imports, so citing them as engineering work would have been false. Filing these is
          the candidate&apos;s decision.
        </p>
      </div>

      <div className="space-y-3">
        {ENGINEERING_TASKS.map((task) => {
          const project = PROJECT_HANDOFFS.find((item) => item.projectId === task.projectId);
          const tone = TONE[task.status] ?? "border-[#3d4450] text-zinc-300";
          return (
            <article key={task.id} className="border-2 border-[#2d333d] bg-[#101115] p-4" aria-labelledby={`${task.id}-title`}>
              <header className="flex flex-wrap items-start justify-between gap-2">
                <div>
                  <div className="font-mono text-[9px] uppercase text-zinc-500">{project?.displayName ?? task.projectId} · verified {task.lastVerifiedOn}</div>
                  <h2 id={`${task.id}-title`} className="mt-0.5 flex items-center gap-1.5 font-pixel text-[11px] uppercase text-white">
                    <ClipboardList className="h-3.5 w-3.5 text-amber-400" aria-hidden="true" /> {task.title}
                  </h2>
                </div>
                <span className={`border px-1.5 py-0.5 font-mono text-[9px] uppercase ${tone}`}>{task.status.replaceAll("_", " ")}</span>
              </header>

              <div className="mt-3 grid gap-3 lg:grid-cols-2">
                <div className="space-y-2">
                  <div>
                    <h3 className="font-pixel text-[9px] uppercase text-zinc-400">PROBLEM</h3>
                    <p className="mt-0.5 font-mono text-[10px] leading-relaxed text-zinc-300">{task.problem}</p>
                  </div>
                  <div>
                    <h3 className="font-pixel text-[9px] uppercase text-zinc-400">CONTEXT</h3>
                    <p className="mt-0.5 font-mono text-[10px] leading-relaxed text-zinc-400">{task.context}</p>
                  </div>
                  <div>
                    <h3 className="font-pixel text-[9px] uppercase text-zinc-400">EXPECTED OUTCOME</h3>
                    <p className="mt-0.5 font-mono text-[10px] leading-relaxed text-zinc-300">{task.expectedOutcome}</p>
                  </div>
                  <div>
                    <h3 className="font-pixel text-[9px] uppercase text-zinc-400">RELEVANT SOURCE</h3>
                    <ul className="mt-0.5 space-y-0.5">
                      {task.sourcePaths.map((path) => <li key={path} className="font-mono text-[9px] text-cyan-300"><code>{path}</code></li>)}
                    </ul>
                  </div>
                </div>

                <div className="space-y-2">
                  <div>
                    <h3 className="font-pixel text-[9px] uppercase text-zinc-400">ACCEPTANCE CRITERIA</h3>
                    <ul className="mt-0.5 space-y-1">
                      {task.acceptanceCriteria.map((criterion) => (
                        <li key={criterion} className="font-mono text-[10px] leading-relaxed text-zinc-300">[ ] {criterion}</li>
                      ))}
                    </ul>
                  </div>
                  <div>
                    <h3 className="font-pixel text-[9px] uppercase text-zinc-400">SCOPE BOUNDARIES</h3>
                    <ul className="mt-0.5 space-y-0.5">
                      {task.scopeBoundaries.map((boundary) => <li key={boundary} className="font-mono text-[10px] leading-relaxed text-zinc-400">— {boundary}</li>)}
                    </ul>
                  </div>
                  <div>
                    <h3 className="font-pixel text-[9px] uppercase text-zinc-400">TESTING APPROACH</h3>
                    <p className="mt-0.5 font-mono text-[10px] leading-relaxed text-zinc-300">{task.testingApproach}</p>
                  </div>
                  <div className="flex flex-wrap gap-2 pt-1 font-mono text-[9px]">
                    {task.dependencies.map((dependency) => (
                      <span key={dependency} className="border border-[#3d4450] px-1.5 py-0.5 text-zinc-400">{dependency}</span>
                    ))}
                  </div>
                  {task.issueUrl ? (
                    <a href={task.issueUrl} target="_blank" rel="noreferrer noopener" className="inline-flex items-center gap-1 font-mono text-[10px] text-cyan-300 hover:text-white">
                      Public issue <ExternalLink className="h-3 w-3" aria-hidden="true" />
                    </a>
                  ) : (
                    <p className="font-mono text-[9px] uppercase text-zinc-500">No public issue exists</p>
                  )}
                </div>
              </div>
            </article>
          );
        })}
      </div>

      <p className="font-mono text-[10px] text-zinc-500">
        Opening a task on GitHub is an ordinary public action taken by the visitor, never by this page. See{" "}
        <Link href="/handoff/ownership" className="text-amber-300 underline decoration-dotted hover:text-white">the ownership ledger</Link>{" "}
        for who is claiming what.
      </p>
    </div>
  );
}
