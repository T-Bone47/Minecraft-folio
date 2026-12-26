import React from "react";
import { MessageSquareOff, ShieldCheck } from "lucide-react";
import { FEEDBACK_CONSENT_REQUIREMENTS, FEEDBACK_RECORDS, FEEDBACK_STATUS } from "@/lib/handoff/feedbackRegistry";

export function FeedbackAndImpact() {
  return (
    <div className="space-y-5">
      <section className="grid gap-3 sm:grid-cols-3" aria-label="Feedback status">
        {[
          { label: "EXTERNAL TESTERS", value: FEEDBACK_STATUS.externalTesters },
          { label: "PUBLISHED FEEDBACK RECORDS", value: FEEDBACK_STATUS.publishedRecords },
          { label: "ONBOARDING STUDIES", value: FEEDBACK_STATUS.onboardingStudies },
        ].map((stat) => (
          <div key={stat.label} className="border-2 border-[#2d333d] bg-[#101115] p-3.5">
            <div className="font-pixel text-[9px] uppercase text-zinc-400">{stat.label}</div>
            <div className="mt-1 font-mono text-2xl font-bold text-white">{stat.value}</div>
          </div>
        ))}
      </section>

      <section className="border-2 border-red-800/50 bg-[#180d0d] p-4" aria-labelledby="no-feedback">
        <h2 id="no-feedback" className="flex items-center gap-2 font-pixel text-xs uppercase text-red-300">
          <MessageSquareOff className="h-4 w-4" aria-hidden="true" /> NOTHING IS RECORDED
        </h2>
        <p className="mt-2 font-mono text-[11px] leading-relaxed text-zinc-200">{FEEDBACK_STATUS.detail}</p>
        <p className="mt-2 font-mono text-[10px] leading-relaxed text-zinc-400">
          No adoption numbers, no client logos and no testimonial quotes appear anywhere in this feature, because none
          exist. An empty section is the accurate representation; a fabricated one would be the end of this
          portfolio&apos;s credibility.
        </p>
      </section>

      <section className="border border-[#2d333d] bg-[#101115] p-4" aria-labelledby="feedback-process">
        <h2 id="feedback-process" className="flex items-center gap-2 font-pixel text-[10px] uppercase text-emerald-300">
          <ShieldCheck className="h-3.5 w-3.5" aria-hidden="true" /> WHAT A PUBLISHED RECORD WOULD REQUIRE
        </h2>
        <ul className="mt-2 space-y-1.5">
          {FEEDBACK_CONSENT_REQUIREMENTS.map((requirement) => (
            <li key={requirement} className="font-mono text-[10px] leading-relaxed text-zinc-300">— {requirement}</li>
          ))}
        </ul>
        <dl className="mt-3 grid gap-2 sm:grid-cols-2 font-mono text-[10px]">
          {[
            ["Project", "Which project the feedback concerns"],
            ["Category", "Installation, incorrect behaviour, usability, documentation, performance, feature request or accessibility"],
            ["Anonymised context", "Role and environment only — never an employer or personal contact detail without consent"],
            ["Reported issue", "The tester's own words, quoted with permission"],
            ["Candidate response", "What was actually done, or an explicit decision not to act"],
            ["Related change", "A commit or an honest statement that no change was made"],
            ["Verification", "How the fix was checked, or that it was not"],
            ["Outcome", "What the tester confirmed afterwards"],
          ].map(([term, description]) => (
            <div key={term}>
              <dt className="text-white">{term}</dt>
              <dd className="text-zinc-400">{description}</dd>
            </div>
          ))}
        </dl>
        <p className="mt-3 font-mono text-[9px] text-zinc-500">
          Records on file: {FEEDBACK_RECORDS.length}. The registry is empty and the page renders it as empty.
        </p>
      </section>
    </div>
  );
}
