import React from "react";
import { BookOpen, CircleSlash, MicOff } from "lucide-react";
import { RECORDED_WALKTHROUGH_COUNT, WALKTHROUGHS } from "@/lib/handoff/walkthroughRegistry";
import { PROJECT_HANDOFFS } from "@/lib/handoff/projectHandoffRegistry";

function projectName(projectId: string): string {
  return PROJECT_HANDOFFS.find((project) => project.projectId === projectId)?.displayName ?? "Engineering Frontier";
}

export function TechnicalWalkthrough() {
  return (
    <div className="space-y-5">
      <section className="border-2 border-red-800/50 bg-[#180d0d] p-4" aria-labelledby="recordings-status">
        <h2 id="recordings-status" className="flex items-center gap-2 font-pixel text-xs uppercase text-red-300">
          <MicOff className="h-4 w-4" aria-hidden="true" /> NO RECORDING EXISTS YET
        </h2>
        <p className="mt-2 font-mono text-[11px] leading-relaxed text-zinc-200">
          {RECORDED_WALKTHROUGH_COUNT} of {WALKTHROUGHS.length} planned walkthroughs have been recorded. This page will not
          autoplay a synthetic presenter, clone a voice or invent a debugging story. What follows is the recording plan:
          the chapters and the questions each recording must answer.
        </p>
        <p className="mt-2 font-mono text-[10px] leading-relaxed text-zinc-400">
          A recording becomes publishable only when the candidate supplies the video, captions, transcript, recording date
          and the audited revision it explains. Until then the status stays <strong className="text-zinc-200">NOT RECORDED</strong>.
        </p>
      </section>

      <div className="space-y-3">
        {WALKTHROUGHS.map((record) => (
          <article key={record.id} className="border-2 border-[#2d333d] bg-[#101115] p-4" aria-labelledby={`${record.id}-title`}>
            <header className="flex flex-wrap items-start justify-between gap-2">
              <div>
                <div className="font-mono text-[9px] uppercase text-zinc-500">{projectName(record.projectId)} · target {Math.round(record.durationTargetSeconds / 60)} min</div>
                <h2 id={`${record.id}-title`} className="mt-0.5 font-pixel text-[11px] uppercase text-white">{record.title}</h2>
                <p className="mt-1 font-mono text-[10px] text-zinc-400">{record.subject}</p>
              </div>
              <span className="flex items-center gap-1 border border-red-700/60 px-1.5 py-0.5 font-mono text-[9px] uppercase text-red-300">
                <CircleSlash className="h-3 w-3" aria-hidden="true" /> {record.status.replaceAll("_", " ")}
              </span>
            </header>

            <div className="mt-3 grid gap-3 md:grid-cols-2">
              <div>
                <h3 className="flex items-center gap-1.5 font-pixel text-[9px] uppercase text-amber-300">
                  <BookOpen className="h-3 w-3" aria-hidden="true" /> CHAPTER PLAN
                </h3>
                <ol className="mt-1 list-decimal space-y-1 pl-4">
                  {record.chapters.map((chapter) => (
                    <li key={chapter.title} className="font-mono text-[10px] leading-relaxed text-zinc-300">
                      <span className="text-white">{chapter.title}.</span> {chapter.summary}
                    </li>
                  ))}
                </ol>
              </div>
              <div>
                <h3 className="font-pixel text-[9px] uppercase text-amber-300">QUESTIONS IT MUST ANSWER</h3>
                <ul className="mt-1 space-y-1">
                  {record.interviewQuestions.map((question) => (
                    <li key={question} className="font-mono text-[10px] leading-relaxed text-zinc-300">— {question}</li>
                  ))}
                </ul>
                <h3 className="mt-3 font-pixel text-[9px] uppercase text-zinc-400">RELATED SOURCE</h3>
                <ul className="mt-1 space-y-0.5">
                  {record.sourcePaths.map((path) => <li key={path} className="font-mono text-[9px] text-cyan-300"><code>{path}</code></li>)}
                </ul>
              </div>
            </div>

            <p className="mt-3 border-t border-[#23262d] pt-2 font-mono text-[9px] leading-relaxed text-zinc-500">
              {record.limitations.join(" ")} A text alternative is the written handover itself — no technical content is
              locked behind a video that does not exist.
            </p>
          </article>
        ))}
      </div>
    </div>
  );
}
