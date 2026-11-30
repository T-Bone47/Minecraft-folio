"use client";

import React, { useMemo, useState } from "react";
import { Check, Copy, Mail, MessageSquareText, ShieldOff } from "lucide-react";
import { PROJECT_HANDOFFS } from "@/lib/handoff/projectHandoffRegistry";
import { buildTechnicalQuestion, validateQuestionInput, MAX_QUESTION_LENGTH } from "@/lib/handoff/questionBuilder";
import type { BuiltQuestion } from "@/lib/handoff/types";

export function AskTheEngineer({ initialProjectId }: { initialProjectId?: string }) {
  const [projectId, setProjectId] = useState(
    PROJECT_HANDOFFS.find((project) => project.projectId === initialProjectId)?.projectId ?? PROJECT_HANDOFFS[0].projectId
  );
  const [modulePath, setModulePath] = useState("");
  const [question, setQuestion] = useState("");
  const [name, setName] = useState("");
  const [draft, setDraft] = useState<BuiltQuestion | null>(null);
  const [problems, setProblems] = useState<string[]>([]);
  const [copied, setCopied] = useState(false);

  const project = PROJECT_HANDOFFS.find((item) => item.projectId === projectId) ?? PROJECT_HANDOFFS[0];
  const modules = useMemo(() => project.entryPoints, [project]);
  const activeModule = modules.find((entry) => entry.path === modulePath) ?? modules[0];

  function prepare(event: React.FormEvent) {
    event.preventDefault();
    setCopied(false);
    const input = {
      projectId: project.projectId,
      projectName: project.displayName,
      modulePath: activeModule.path,
      auditedCommit: project.auditedCommit,
      visitorQuestion: question,
      visitorName: name,
    };
    const validation = validateQuestionInput(input);
    if (!validation.ok) {
      setProblems(validation.problems);
      setDraft(null);
      return;
    }
    setProblems([]);
    setDraft(buildTechnicalQuestion(input));
  }

  async function copyDraft() {
    if (!draft) return;
    try {
      await navigator.clipboard.writeText(`Subject: ${draft.subject}\n\n${draft.body}`);
      setCopied(true);
    } catch {
      setCopied(false);
      setProblems(["Your browser blocked clipboard access. Select the text below and copy it manually."]);
    }
  }

  return (
    <div className="space-y-4">
      <div className="border-2 border-cyan-800/50 bg-[#0a171b] p-3.5">
        <h2 className="flex items-center gap-2 font-pixel text-[11px] uppercase text-cyan-300">
          <MessageSquareText className="h-4 w-4" aria-hidden="true" /> PREPARE A TECHNICAL QUESTION
        </h2>
        <p className="mt-1.5 font-mono text-[10px] leading-relaxed text-zinc-300">
          This is not a chatbot and it will not answer for the candidate. It attaches the project, the exact module and
          the audited revision to your question so the reply can be specific.
        </p>
      </div>

      <form onSubmit={prepare} className="space-y-3" aria-describedby="ask-privacy">
        <div className="grid gap-3 sm:grid-cols-2">
          <label className="block font-mono text-[10px] uppercase text-zinc-400">
            Project
            <select
              value={project.projectId}
              onChange={(event) => {
                setProjectId(event.target.value as typeof project.projectId);
                setModulePath("");
                setDraft(null);
              }}
              className="mt-1 w-full border-2 border-[#2d333d] bg-[#0c0d11] px-2 py-1.5 font-mono text-[11px] text-white focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-400"
            >
              {PROJECT_HANDOFFS.map((item) => (
                <option key={item.projectId} value={item.projectId}>{item.displayName}</option>
              ))}
            </select>
          </label>

          <label className="block font-mono text-[10px] uppercase text-zinc-400">
            Source module
            <select
              value={activeModule.path}
              onChange={(event) => {
                setModulePath(event.target.value);
                setDraft(null);
              }}
              className="mt-1 w-full border-2 border-[#2d333d] bg-[#0c0d11] px-2 py-1.5 font-mono text-[11px] text-white focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-400"
            >
              {modules.map((entry) => (
                <option key={entry.path} value={entry.path}>{entry.path}</option>
              ))}
            </select>
          </label>
        </div>

        <p className="font-mono text-[9px] text-zinc-500">
          Revision attached automatically: <code className="text-zinc-400">{project.auditedCommit}</code>
        </p>

        <label className="block font-mono text-[10px] uppercase text-zinc-400">
          Your question
          <textarea
            value={question}
            onChange={(event) => {
              setQuestion(event.target.value);
              setDraft(null);
            }}
            rows={5}
            maxLength={MAX_QUESTION_LENGTH}
            placeholder="For example: why does the undercut comparison ignore pit-lane loss, and what would change if it did not?"
            className="mt-1 w-full border-2 border-[#2d333d] bg-[#0c0d11] p-2 font-mono text-[11px] text-white placeholder:text-zinc-600 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-400"
          />
        </label>
        <div className="flex flex-wrap items-center justify-between gap-2">
          <label className="font-mono text-[10px] uppercase text-zinc-400">
            Your name (optional)
            <input
              value={name}
              onChange={(event) => setName(event.target.value)}
              maxLength={80}
              className="ml-2 border-2 border-[#2d333d] bg-[#0c0d11] px-2 py-1 font-mono text-[11px] text-white focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-400"
            />
          </label>
          <span className="font-mono text-[9px] text-zinc-500">{question.length}/{MAX_QUESTION_LENGTH}</span>
        </div>

        <button type="submit" className="mc-btn-gold px-3 py-2 font-pixel text-[10px] uppercase">
          Prepare draft
        </button>
      </form>

      {problems.length ? (
        <div role="alert" className="border-2 border-red-800/60 bg-[#180d0d] p-3">
          <ul className="space-y-1">
            {problems.map((problem) => <li key={problem} className="font-mono text-[10px] text-red-200">— {problem}</li>)}
          </ul>
        </div>
      ) : null}

      {draft ? (
        <section className="border-2 border-emerald-800/60 bg-[#0c140f] p-3.5 space-y-2" aria-labelledby="draft-ready">
          <h3 id="draft-ready" className="font-pixel text-[10px] uppercase text-emerald-300">DRAFT READY — NOT SENT</h3>
          <pre className="overflow-x-auto whitespace-pre-wrap border border-[#23262d] bg-black/40 p-2 font-mono text-[10px] leading-relaxed text-zinc-200" tabIndex={0}>
            <code>{`Subject: ${draft.subject}\n\n${draft.body}`}</code>
          </pre>
          <div className="flex flex-wrap gap-2">
            <button type="button" onClick={copyDraft} className="mc-btn-stone inline-flex items-center gap-1.5 px-2.5 py-1.5 font-pixel text-[10px] uppercase text-white">
              {copied ? <Check className="h-3 w-3 text-emerald-300" aria-hidden="true" /> : <Copy className="h-3 w-3" aria-hidden="true" />}
              {copied ? "Copied" : "Copy draft"}
            </button>
            <a href={draft.mailtoHref} className="mc-btn-emerald inline-flex items-center gap-1.5 px-2.5 py-1.5 font-pixel text-[10px] uppercase">
              <Mail className="h-3 w-3" aria-hidden="true" /> Open in mail client
            </a>
          </div>
          <p aria-live="polite" className="font-mono text-[10px] text-emerald-200">{copied ? "Draft copied to your clipboard." : draft.deliveryNotice}</p>
        </section>
      ) : null}

      <p id="ask-privacy" className="flex items-start gap-1.5 font-mono text-[9px] leading-relaxed text-zinc-500">
        <ShieldOff className="mt-0.5 h-3 w-3 shrink-0" aria-hidden="true" />
        No account, no analytics call and no server request: every field stays in this tab. Nothing is stored, and no
        question is transmitted unless you press the mail-client link and send it yourself.
      </p>
    </div>
  );
}
