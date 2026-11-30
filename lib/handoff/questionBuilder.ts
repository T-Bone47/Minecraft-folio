/**
 * FRONTIER HANDOFF — ASK THE ENGINEER
 *
 * This is not a chatbot and it is not a contact form backend. It assembles a
 * precise, revision-pinned technical question the visitor can send through
 * their own mail client. Nothing is transmitted by this module, and the returned
 * notice says so.
 */

import { siteIdentity } from "@/data/site";
import type { BuiltQuestion, QuestionContext } from "./types";

export const MAX_QUESTION_LENGTH = 1200;
export const MIN_QUESTION_LENGTH = 12;

export const QUESTION_DELIVERY_NOTICE =
  "Nothing has been sent. This page only prepares a draft on your device; your mail client decides whether to send it.";

function stripControlCharacters(value: string): string {
  // Control characters (including CR/LF) would let a crafted field inject
  // extra mail headers, so collapse them to spaces before composing.
  return value.replace(/[\u0000-\u001F\u007F]+/g, " ").replace(/\s+/g, " ").trim();
}

function clamp(value: string, max: number): string {
  const cleaned = stripControlCharacters(value);
  return cleaned.length > max ? `${cleaned.slice(0, max - 1)}…` : cleaned;
}

export interface QuestionValidation {
  ok: boolean;
  problems: string[];
}

export function validateQuestionInput(input: QuestionContext): QuestionValidation {
  const problems: string[] = [];
  const question = stripControlCharacters(input.visitorQuestion);

  if (!input.projectId) problems.push("No project selected.");
  if (!input.modulePath.trim()) problems.push("No source module selected.");
  if (!/^[0-9a-f]{40}$/i.test(input.auditedCommit)) {
    problems.push("The audited revision is not a full 40-character commit SHA.");
  }
  if (question.length < MIN_QUESTION_LENGTH) {
    problems.push(`Ask at least ${MIN_QUESTION_LENGTH} characters so the question is answerable.`);
  }
  if (question.length > MAX_QUESTION_LENGTH) {
    problems.push(`Keep the question under ${MAX_QUESTION_LENGTH} characters.`);
  }

  return { ok: problems.length === 0, problems };
}

export function buildTechnicalQuestion(input: QuestionContext): BuiltQuestion {
  const project = clamp(input.projectName, 80);
  const modulePath = clamp(input.modulePath, 160);
  const commit = stripControlCharacters(input.auditedCommit);
  const name = input.visitorName ? clamp(input.visitorName, 80) : "";
  const question = clamp(input.visitorQuestion, MAX_QUESTION_LENGTH);

  const subject = `Technical question — ${project} · ${modulePath.split("/").pop() ?? modulePath}`;

  const lines = [
    `Hello Asish,`,
    ``,
    `I reviewed the ${project} handover in FRONTIER HANDOFF and I have a technical question.`,
    ``,
    `Project: ${project}`,
    `Module: ${modulePath}`,
    `Audited revision: ${commit}`,
    input.decisionId ? `Decision record: ${input.decisionId}` : null,
    input.experimentId ? `Executable experiment: ${input.experimentId}` : null,
    ``,
    `Question:`,
    question,
    ``,
    name ? `— ${name}` : null,
    ``,
    `(Prepared locally in the Engineering Frontier handover. No visitor data was stored or transmitted to build this draft.)`,
  ].filter((line): line is string => line !== null);

  const body = lines.join("\n");
  const mailtoHref = `mailto:${siteIdentity.social.email}?subject=${encodeURIComponent(
    subject
  )}&body=${encodeURIComponent(body)}`;

  return { subject, body, mailtoHref, deliveryNotice: QUESTION_DELIVERY_NOTICE };
}
