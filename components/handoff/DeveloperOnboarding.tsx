import React from "react";
import Link from "next/link";
import { ExternalLink, FlaskConical, Lock, PlayCircle } from "lucide-react";
import { evidenceHref, executableCapsulesFor, getEvidenceRef, sourceOnlyReactorsFor } from "@/lib/handoff/evidenceAdapter";
import { getEngineeringTask } from "@/lib/handoff/taskRegistry";
import type { ProjectHandoff } from "@/lib/handoff/types";

const STATUS_TONE: Record<string, string> = {
  REVIEWED: "text-emerald-300 border-emerald-600/50",
  UNVERIFIED: "text-amber-300 border-amber-600/50",
  BLOCKED: "text-red-300 border-red-700/50",
};

function Badge({ children, tone = "text-zinc-300 border-[#3d4450]" }: { children: React.ReactNode; tone?: string }) {
  return <span className={`inline-flex items-center gap-1 border bg-black/30 px-1.5 py-0.5 font-mono text-[9px] uppercase ${tone}`}>{children}</span>;
}

export function DeveloperOnboarding({ project }: { project: ProjectHandoff }) {
  const firstTask = getEngineeringTask(project.firstTaskId);
  const capsules = executableCapsulesFor(project.projectId);
  const sourceOnly = sourceOnlyReactorsFor(project.projectId);

  return (
    <div className="space-y-6">
      <section className="border-2 border-[#2d333d] bg-[#101115] p-4 space-y-3" aria-labelledby="purpose">
        <div className="flex flex-wrap items-center gap-2">
          <h2 id="purpose" className="font-pixel text-xs uppercase text-amber-300">PROJECT PURPOSE</h2>
          <Badge tone="text-cyan-300 border-cyan-700/50">{project.language}</Badge>
          <Badge>{project.license}</Badge>
        </div>
        <p className="font-mono text-xs leading-relaxed text-zinc-200">{project.purpose}</p>
        <p className="font-mono text-[11px] leading-relaxed text-zinc-400">{project.systemContext}</p>
        <div className="flex flex-wrap items-center gap-2 font-mono text-[10px]">
          <a href={`${project.repository}/commit/${project.auditedCommit}`} target="_blank" rel="noreferrer noopener" className="inline-flex items-center gap-1 border border-[#3d4450] px-1.5 py-0.5 text-cyan-300 hover:text-white">
            audited commit <code>{project.auditedCommit.slice(0, 12)}</code> <ExternalLink className="h-3 w-3" aria-hidden="true" />
          </a>
          <span className={`inline-flex items-center gap-1 border bg-black/30 px-1.5 py-0.5 uppercase ${project.onboardingStatus === "REQUIRES_EXTERNAL_SERVICE" ? "border-amber-600/50 text-amber-300" : "border-emerald-600/50 text-emerald-300"}`}>
            {project.onboardingStatus.replaceAll("_", " ")}
          </span>
        </div>
        <p className="border-l-2 border-amber-500 bg-black/40 p-2 font-mono text-[10px] leading-relaxed text-zinc-300">
          {project.onboardingStatusDetail}
        </p>
      </section>

      <section className="space-y-2" aria-labelledby="architecture">
        <h2 id="architecture" className="font-pixel text-xs uppercase text-amber-300">ARCHITECTURE MAP</h2>
        <div className="grid gap-2 md:grid-cols-2">
          {project.architecture.map((layer) => (
            <div key={layer.name} className="border border-[#2d333d] bg-[#121318] p-3">
              <div className="font-mono text-[11px] font-bold uppercase text-white">{layer.name}</div>
              <p className="mt-1 font-mono text-[10px] leading-relaxed text-zinc-400">{layer.description}</p>
            </div>
          ))}
        </div>
        <div className="overflow-x-auto border border-[#2d333d]">
          <table className="w-full min-w-[520px] border-collapse font-mono text-[11px]">
            <caption className="sr-only">Important directories in {project.displayName}</caption>
            <thead>
              <tr className="bg-[#16181e] text-left text-[10px] uppercase text-zinc-400">
                <th scope="col" className="p-2">Directory</th>
                <th scope="col" className="p-2">Responsibility</th>
              </tr>
            </thead>
            <tbody>
              {project.directories.map((directory) => (
                <tr key={directory.path} className="border-t border-[#23262d] align-top">
                  <td className="p-2 text-cyan-300"><code>{directory.path}</code></td>
                  <td className="p-2 text-zinc-300">{directory.purpose}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      <section className="space-y-2" aria-labelledby="entry-points">
        <h2 id="entry-points" className="font-pixel text-xs uppercase text-amber-300">SOURCE ENTRY POINTS</h2>
        <ul className="space-y-1.5">
          {project.entryPoints.map((entry) => {
            const evidence = getEvidenceRef(entry.evidenceId);
            const href = evidence ? evidenceHref(evidence) : null;
            return (
              <li key={entry.path} className="border border-[#2d333d] bg-[#121318] p-2.5">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <code className="font-mono text-[11px] text-cyan-300">{entry.path}</code>
                  {href ? (
                    <a href={href} target="_blank" rel="noreferrer noopener" className="inline-flex items-center gap-1 font-mono text-[10px] text-zinc-400 hover:text-amber-300">
                      pinned source <ExternalLink className="h-3 w-3" aria-hidden="true" />
                    </a>
                  ) : evidence ? (
                    <span className="font-mono text-[10px] text-zinc-500" title={evidence.note}>local commit, not pushed</span>
                  ) : null}
                </div>
                <p className="mt-1 font-mono text-[10px] leading-relaxed text-zinc-400">{entry.role}</p>
              </li>
            );
          })}
        </ul>
      </section>

      <div className="grid gap-4 lg:grid-cols-2">
        <section className="space-y-2" aria-labelledby="setup">
          <h2 id="setup" className="font-pixel text-xs uppercase text-amber-300">LOCAL DEVELOPMENT SETUP</h2>
          <ol className="space-y-1.5">
            {project.setup.map((step) => (
              <li key={step.command} className="border border-[#2d333d] bg-[#121318] p-2.5">
                <div className="flex flex-wrap items-center gap-2">
                  <Badge tone={STATUS_TONE[step.status]}>{step.status}</Badge>
                  <code className="font-mono text-[10px] text-zinc-200">{step.command}</code>
                </div>
                <p className="mt-1 font-mono text-[10px] text-zinc-400">{step.description}</p>
                {step.note ? <p className="mt-1 font-mono text-[10px] leading-relaxed text-amber-200/90">{step.note}</p> : null}
              </li>
            ))}
          </ol>
        </section>

        <section className="space-y-2" aria-labelledby="environment">
          <h2 id="environment" className="font-pixel text-xs uppercase text-amber-300">ENVIRONMENT CONFIGURATION</h2>
          <div className="overflow-x-auto border border-[#2d333d]">
            <table className="w-full min-w-[440px] border-collapse font-mono text-[10px]">
              <caption className="sr-only">Environment variables for {project.displayName}. Values are placeholders.</caption>
              <thead>
                <tr className="bg-[#16181e] text-left uppercase text-zinc-400">
                  <th scope="col" className="p-2">Variable</th>
                  <th scope="col" className="p-2">Example (placeholder)</th>
                  <th scope="col" className="p-2">Required</th>
                </tr>
              </thead>
              <tbody>
                {project.environment.map((variable) => (
                  <tr key={variable.name} className="border-t border-[#23262d] align-top">
                    <td className="p-2 text-cyan-300"><code>{variable.name}</code><div className="text-[9px] text-zinc-500">{variable.purpose}</div></td>
                    <td className="p-2 text-zinc-300"><code>{variable.exampleValue}</code></td>
                    <td className="p-2 text-zinc-400">{variable.required ? "yes" : "optional"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="font-mono text-[10px] text-zinc-500">No real credential is stored in this page or its source.</p>
        </section>
      </div>

      <section className="space-y-2" aria-labelledby="testing">
        <h2 id="testing" className="font-pixel text-xs uppercase text-amber-300">TESTING STRATEGY</h2>
        <div className="space-y-1.5">
          {project.testing.map((test) => (
            <div key={test.command} className="border border-[#2d333d] bg-[#121318] p-2.5">
              <div className="flex flex-wrap items-center gap-2">
                <Badge tone={STATUS_TONE[test.status]}>{test.status}</Badge>
                <code className="font-mono text-[10px] text-zinc-200">{test.command}</code>
              </div>
              <p className="mt-1 font-mono text-[10px] text-zinc-400">{test.scope}</p>
              {test.note ? <p className="mt-1 font-mono text-[10px] text-zinc-500">{test.note}</p> : null}
            </div>
          ))}
        </div>
      </section>

      <div className="grid gap-4 lg:grid-cols-2">
        <section className="space-y-2" aria-labelledby="limitations">
          <h2 id="limitations" className="font-pixel text-xs uppercase text-red-300">KNOWN LIMITATIONS</h2>
          <ul className="space-y-1.5">
            {project.limitations.map((limitation, index) => (
              <li key={`${project.projectId}-limit-${index}`} className="border-l-2 border-red-700 bg-[#150f0f] p-2 font-mono text-[10px] leading-relaxed text-zinc-300">
                {limitation}
              </li>
            ))}
          </ul>
        </section>

        <section className="space-y-2" aria-labelledby="execution">
          <h2 id="execution" className="font-pixel text-xs uppercase text-amber-300">EXECUTABLE EVIDENCE</h2>
          {capsules.length ? (
            capsules.map((capsule) => (
              <Link key={capsule.capsuleId} href={capsule.href} className="block border-2 border-emerald-700/60 bg-[#0d1a12] p-3 hover:border-emerald-400 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-emerald-400">
                <div className="flex items-center gap-2 font-pixel text-[10px] uppercase text-emerald-300">
                  <PlayCircle className="h-3.5 w-3.5" aria-hidden="true" /> EXECUTE THIS IMPLEMENTATION
                </div>
                <p className="mt-1 font-mono text-[10px] leading-relaxed text-zinc-300">{capsule.title}</p>
                <p className="mt-1 font-mono text-[9px] text-zinc-500">{capsule.paths.join(", ")}</p>
              </Link>
            ))
          ) : (
            <div className="border-2 border-[#2d333d] bg-[#101115] p-3 font-mono text-[10px] leading-relaxed text-zinc-400">
              <div className="flex items-center gap-2 text-zinc-300">
                <Lock className="h-3.5 w-3.5" aria-hidden="true" /> NO BROWSER EXECUTION PATH
              </div>
              <p className="mt-1.5">
                No approved SourceCore capsule exists for this project. Nothing here is presented as executable; use the
                pinned source links above.
              </p>
            </div>
          )}
          {sourceOnly.map((reactor) => (
            <div key={reactor.id} className="mt-1.5 border border-amber-700/50 bg-[#1a1608] p-2.5 font-mono text-[10px] leading-relaxed text-zinc-300">
              <div className="flex items-center gap-1.5 text-amber-300 uppercase"><FlaskConical className="h-3 w-3" aria-hidden="true" /> source only — not promoted</div>
              <p className="mt-1"><code>{reactor.candidatePath}</code></p>
              <p className="mt-1 text-zinc-400">{reactor.reason}</p>
            </div>
          ))}
        </section>
      </div>

      {firstTask ? (
        <section className="space-y-2 border-2 border-cyan-800/50 bg-[#0a171b] p-4" aria-labelledby="first-task">
          <h2 id="first-task" className="font-pixel text-xs uppercase text-cyan-300">YOUR FIRST ENGINEERING TASK</h2>
          <p className="font-mono text-[11px] font-bold text-white">{firstTask.title}</p>
          <p className="font-mono text-[10px] leading-relaxed text-zinc-300">{firstTask.problem}</p>
          <ul className="space-y-1">
            {firstTask.acceptanceCriteria.map((criterion) => (
              <li key={criterion} className="font-mono text-[10px] leading-relaxed text-zinc-400">— {criterion}</li>
            ))}
          </ul>
          <Link href="/handoff/tasks" className="inline-block font-mono text-[10px] uppercase text-cyan-300 underline decoration-dotted hover:text-white">
            Open the work order board
          </Link>
        </section>
      ) : null}

      <p className="font-mono text-[10px] leading-relaxed text-zinc-500">
        This page documents the repository. It does not claim that every file was written by the candidate; the{" "}
        <Link href="/handoff/ownership" className="text-amber-300 underline decoration-dotted hover:text-white">ownership ledger</Link>{" "}
        explains what is withheld and why.
      </p>
    </div>
  );
}
