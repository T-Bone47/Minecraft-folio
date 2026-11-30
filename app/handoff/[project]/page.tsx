import React from "react";
import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { AskTheEngineer } from "@/components/handoff/AskTheEngineer";
import { DeveloperOnboarding } from "@/components/handoff/DeveloperOnboarding";
import { HandoffPage, handoffMetadata } from "@/components/handoff/HandoffPage";
import { DECISION_RECORDS } from "@/lib/handoff/decisionRegistry";
import { PROJECT_HANDOFFS, getProjectHandoff } from "@/lib/handoff/projectHandoffRegistry";
import { ENGINEERING_TASKS } from "@/lib/handoff/taskRegistry";

export function generateStaticParams() {
  return PROJECT_HANDOFFS.map((project) => ({ project: project.projectId }));
}

export async function generateMetadata({ params }: { params: Promise<{ project: string }> }): Promise<Metadata> {
  const { project } = await params;
  const handoff = getProjectHandoff(project);
  if (!handoff) return handoffMetadata("Handover not found", "No handover exists for this project.", `/handoff/${project}`);
  return handoffMetadata(
    `${handoff.displayName} — Developer Handover`,
    `Join ${handoff.displayName} as an engineer: architecture, entry points, setup, tests, limitations and a first bounded task at commit ${handoff.auditedCommit.slice(0, 12)}.`,
    `/handoff/${project}`
  );
}

export default async function ProjectHandoffPage({ params }: { params: Promise<{ project: string }> }) {
  const { project: projectId } = await params;
  const project = getProjectHandoff(projectId);
  if (!project) notFound();

  const decisions = DECISION_RECORDS.filter((record) => record.projectId === project.projectId);
  const tasks = ENGINEERING_TASKS.filter((task) => task.projectId === project.projectId);

  return (
    <HandoffPage
      path={`/handoff/${project.projectId}`}
      badge={`PROJECT HANDOVER — ${project.displayName.toUpperCase()}`}
      title={`JOIN ${project.displayName.toUpperCase()} AS AN ENGINEER`}
      tagline="Purpose, entry points, setup, tests, limitations, then a real first task."
      description={`Everything below is pinned to commit ${project.auditedCommit}. Setup commands are classified honestly: this audit reviewed them but did not execute them, and it marks the ones that cannot work.`}
    >
      <DeveloperOnboarding project={project} />

      <section className="grid gap-4 lg:grid-cols-2" aria-label="Related handoff modules">
        <div className="border-2 border-[#2d333d] bg-[#101115] p-4">
          <h2 className="font-pixel text-[10px] uppercase text-amber-300">DECISIONS IN THIS PROJECT</h2>
          {decisions.length ? (
            <ul className="mt-2 space-y-1.5">
              {decisions.map((decision) => (
                <li key={decision.id}>
                  <Link href="/handoff/decisions" className="font-mono text-[10px] text-cyan-300 underline decoration-dotted hover:text-white">
                    {decision.title}
                  </Link>
                </li>
              ))}
            </ul>
          ) : (
            <p className="mt-2 font-mono text-[10px] text-zinc-400">No decision record is published for this project yet.</p>
          )}
          <h2 className="mt-4 font-pixel text-[10px] uppercase text-amber-300">WORK ORDERS</h2>
          <ul className="mt-2 space-y-1.5">
            {tasks.map((task) => (
              <li key={task.id} className="font-mono text-[10px] text-zinc-300">
                <Link href="/handoff/tasks" className="text-cyan-300 underline decoration-dotted hover:text-white">{task.title}</Link>
                <span className="ml-1 text-zinc-500">({task.status})</span>
              </li>
            ))}
          </ul>
        </div>

        <div className="border-2 border-[#2d333d] bg-[#101115] p-4">
          <AskTheEngineer initialProjectId={project.projectId} />
        </div>
      </section>
    </HandoffPage>
  );
}
