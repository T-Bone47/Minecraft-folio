import React from "react";
import Link from "next/link";
import { ArrowRight, BookOpen, FileSearch, GitPullRequest, Hammer, ShieldQuestion } from "lucide-react";
import { DECISION_RECORDS } from "@/lib/handoff/decisionRegistry";
import { PROJECT_HANDOFFS } from "@/lib/handoff/projectHandoffRegistry";
import { OWNERSHIP_RECORDS } from "@/lib/handoff/ownershipRegistry";
import { REVIEW_CASES } from "@/lib/handoff/reviewCaseRegistry";
import { ENGINEERING_TASKS } from "@/lib/handoff/taskRegistry";
import { WALKTHROUGHS } from "@/lib/handoff/walkthroughRegistry";
import { FEEDBACK_STATUS } from "@/lib/handoff/feedbackRegistry";
import { getHandoffRegistryHealth } from "@/lib/handoff/validation";

const MODULES = [
  { href: "/handoff/ownership", label: "OWNERSHIP LEDGER", detail: "What can and cannot be attributed, with the withheld inventory.", icon: ShieldQuestion },
  { href: "/handoff/decisions", label: "DECISION COURT", detail: "Alternatives, trade-offs and the conditions that would reopen each call.", icon: GitPullRequest },
  { href: "/handoff/reviews", label: "CODE REVIEW LAB", detail: "Defects found in this codebase, with the correction and its evidence.", icon: FileSearch },
  { href: "/handoff/walkthroughs", label: "WALKTHROUGHS", detail: "Planned technical recordings and the questions they must answer.", icon: BookOpen },
  { href: "/handoff/tasks", label: "WORK ORDERS", detail: "Bounded engineering tasks with acceptance criteria.", icon: Hammer },
  { href: "/handoff/feedback", label: "FEEDBACK AND IMPACT", detail: "External feedback, or an explicit statement that none exists.", icon: ShieldQuestion },
];

export function HandoffHub() {
  const health = getHandoffRegistryHealth();
  const publishedClaims = OWNERSHIP_RECORDS.filter((record) => record.publicationState === "PUBLISHED").length;

  return (
    <div className="space-y-8">
      <section className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4" aria-label="Handoff status">
        {[
          { label: "PROJECTS HANDED OVER", value: String(health.projects), note: "RaceMind, Sentinel, EA FC" },
          { label: "PUBLISHED OWNERSHIP CLAIMS", value: String(health.ownershipPublished), note: `${publishedClaims} marked published; ${health.ownershipWithheld} withheld` },
          { label: "REVIEW CASES", value: String(health.reviewCases), note: "All labelled educational exercises" },
          { label: "RECORDED WALKTHROUGHS", value: String(health.recordedWalkthroughs), note: `${WALKTHROUGHS.length} planned, none recorded` },
        ].map((stat) => (
          <div key={stat.label} className="border-2 border-[#2d333d] bg-[#101115] p-3.5">
            <div className="font-pixel text-[9px] uppercase tracking-wide text-zinc-400">{stat.label}</div>
            <div className="mt-1 font-mono text-2xl font-bold text-white">{stat.value}</div>
            <div className="mt-1 font-mono text-[10px] leading-snug text-zinc-400">{stat.note}</div>
          </div>
        ))}
      </section>

      <section className="space-y-3" aria-labelledby="handoff-projects">
        <h2 id="handoff-projects" className="font-pixel text-xs uppercase tracking-wider text-amber-300">
          JOIN A PROJECT AS AN ENGINEER
        </h2>
        <div className="grid gap-4 lg:grid-cols-3">
          {PROJECT_HANDOFFS.map((project) => {
            const decisions = DECISION_RECORDS.filter((record) => record.projectId === project.projectId).length;
            const tasks = ENGINEERING_TASKS.filter((task) => task.projectId === project.projectId).length;
            return (
              <Link
                key={project.projectId}
                href={`/handoff/${project.projectId}`}
                className="group flex flex-col justify-between border-2 border-[#2d333d] bg-[#101115] p-4 hover:border-amber-500/70 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-400"
              >
                <div className="space-y-2">
                  <div className="flex items-center justify-between gap-2">
                    <h3 className="font-pixel text-sm text-white uppercase">{project.displayName}</h3>
                    <span className="border border-emerald-500/40 bg-[#0d2818] px-1.5 py-0.5 font-mono text-[9px] uppercase text-emerald-300">
                      {project.onboardingStatus.replaceAll("_", " ")}
                    </span>
                  </div>
                  <p className="font-mono text-[11px] leading-relaxed text-zinc-300 line-clamp-4">{project.purpose}</p>
                  <dl className="grid grid-cols-3 gap-1 font-mono text-[9px] uppercase text-zinc-400">
                    <div>
                      <dt>entry points</dt>
                      <dd className="text-white">{project.entryPoints.length}</dd>
                    </div>
                    <div>
                      <dt>decisions</dt>
                      <dd className="text-white">{decisions}</dd>
                    </div>
                    <div>
                      <dt>work orders</dt>
                      <dd className="text-white">{tasks}</dd>
                    </div>
                  </dl>
                </div>
                <div className="mt-4 flex items-center gap-1.5 font-mono text-[10px] uppercase text-amber-300">
                  Open handover <ArrowRight className="h-3 w-3 transition-transform group-hover:translate-x-0.5" aria-hidden="true" />
                </div>
              </Link>
            );
          })}
        </div>
      </section>

      <section className="space-y-3" aria-labelledby="handoff-modules">
        <h2 id="handoff-modules" className="font-pixel text-xs uppercase tracking-wider text-amber-300">
          HANDOFF MODULES
        </h2>
        <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
          {MODULES.map((module) => {
            const Icon = module.icon;
            return (
              <Link
                key={module.href}
                href={module.href}
                className="border-2 border-[#2d333d] bg-[#101115] p-3.5 hover:border-zinc-500 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-400"
              >
                <div className="flex items-center gap-2 font-pixel text-[10px] uppercase text-white">
                  <Icon className="h-3.5 w-3.5 text-amber-400" aria-hidden="true" />
                  {module.label}
                </div>
                <p className="mt-1.5 font-mono text-[10px] leading-relaxed text-zinc-400">{module.detail}</p>
              </Link>
            );
          })}
        </div>
      </section>

      <section className="grid gap-3 md:grid-cols-3" aria-label="Scope of the handover">
        <div className="border-2 border-emerald-700/50 bg-[#0d1a12] p-4">
          <div className="font-pixel text-[9px] uppercase text-emerald-300">WHAT IS VERIFIED</div>
          <p className="mt-1.5 font-mono text-[11px] leading-relaxed text-zinc-200">
            Repository URLs, full commit SHAs and file paths below were opened at the audited revision. Commands are
            marked reviewed, unverified or blocked — never &quot;tested&quot; without a run.
          </p>
        </div>
        <div className="border-2 border-amber-700/50 bg-[#1a1608] p-4">
          <div className="font-pixel text-[9px] uppercase text-amber-300">WHAT IS WITHHELD</div>
          <p className="mt-1.5 font-mono text-[11px] leading-relaxed text-zinc-200">
            {health.ownershipWithheld} ownership records await a candidate statement and approval. They are listed as
            evidence inventory only. No authorship is claimed for any of them.
          </p>
        </div>
        <div className="border-2 border-red-800/50 bg-[#1a0d0d] p-4">
          <div className="font-pixel text-[9px] uppercase text-red-300">WHAT DOES NOT EXIST</div>
          <p className="mt-1.5 font-mono text-[11px] leading-relaxed text-zinc-200">
            {FEEDBACK_STATUS.externalTesters} external testers, {health.recordedWalkthroughs} recordings and{" "}
            {FEEDBACK_STATUS.publishedRecords} feedback records. Those numbers are zero, so the pages say zero.
          </p>
        </div>
      </section>
    </div>
  );
}
