import { projects } from "@/data/projects";
import { matchRequirementsToEvidence } from "./evidenceMatcher";
import { parseJobDescription, sanitizeJobDescriptionText } from "./jobParser";
import { createRequirementsFromParsedCandidates } from "./requirementNormalizer";
import { CANONICAL_SKILL_TAXONOMY } from "./skillTaxonomy";
import type { EvidenceMatchResult } from "./types";

/**
 * Turns a pasted job description into an evidence report for /proofcast.
 *
 * It reuses the RoleForge parser and matcher rather than re-deriving anything,
 * and it refuses to produce a fit score: counts of what is directly evidenced,
 * what is merely adjacent, what has no evidence, and which lines were not
 * understood at all. A hiring claim is only as good as its gaps.
 */

/** Evidence-graph project ids mapped to the case studies a reader can open. */
const EVIDENCE_PROJECT_SLUGS: Record<string, string | null> = {
  "live-f1": "live-f1-intelligence",
  racemind: "racemind-ai",
  vyaparpulse: "vyaparpulse",
  // No dedicated case study page: link to the index instead of a 404.
  sentinel: null,
  world: null,
};

export function projectLinkFor(projectId: string): string | null {
  const slug = EVIDENCE_PROJECT_SLUGS[projectId];
  return slug ? `/projects/${slug}` : null;
}

export interface JdGap {
  skillName: string;
  priority: string;
  reason: string;
}

export interface JdEvidenceReport {
  recognisedRequirements: number;
  direct: EvidenceMatchResult[];
  adjacent: EvidenceMatchResult[];
  /**
   * Required by the posting, but supported only by category-adjacent evidence.
   * Split out because "related" is the easiest place for a matcher to look
   * better than the candidate: a recruiter should see these as risks, not as
   * coverage.
   */
  requiredAdjacent: EvidenceMatchResult[];
  gaps: JdGap[];
  /** Requirement lines that mention nothing in the verification vocabulary. */
  unparsedLines: string[];
  vocabularySize: number;
  limitation: string;
}

const MIN_USEFUL_LENGTH = 40;
const MAX_UNPARSED_LINES = 8;
const MAX_LINE_LENGTH = 160;

/** Splits a JD into the lines that look like individual requirements. */
function requirementLines(text: string): string[] {
  return text
    .split(/\n+/)
    .map((line) => line.replace(/^[\s\-*•\d.)\]]+/, "").trim())
    .filter((line) => line.length >= 12)
    .slice(0, 60);
}

const VOCABULARY = CANONICAL_SKILL_TAXONOMY.flatMap((skill) => [
  skill.name.toLowerCase(),
  ...skill.aliases.map((alias) => alias.toLowerCase()),
  ...skill.keywords.map((keyword) => keyword.toLowerCase()),
]);

function lineIsRecognised(line: string): boolean {
  const lower = line.toLowerCase();
  return VOCABULARY.some((term) => term.length > 1 && lower.includes(term));
}

export function analyseJobDescription(rawText: string): JdEvidenceReport {
  const text = sanitizeJobDescriptionText(rawText);
  const vocabularySize = CANONICAL_SKILL_TAXONOMY.length;

  const limitation =
    `Matching uses a fixed vocabulary of ${vocabularySize} verified skills. A requirement phrased ` +
    `outside it is not scored as a gap — it is listed below as unmapped, because this page cannot ` +
    `claim or deny evidence it has no entry for. No fit percentage is produced: a percentage would ` +
    `measure the vocabulary, not the engineer.`;

  if (text.length < MIN_USEFUL_LENGTH) {
    return {
      recognisedRequirements: 0,
      direct: [],
      adjacent: [],
      requiredAdjacent: [],
      gaps: [],
      unparsedLines: [],
      vocabularySize,
      limitation,
    };
  }

  const candidates = parseJobDescription(text);
  const requirements = createRequirementsFromParsedCandidates(candidates);
  const matches = matchRequirementsToEvidence(requirements);

  const direct = matches.filter((match) => match.strength === "DIRECT");
  const adjacent = matches.filter(
    (match) => match.strength === "RELATED" || match.strength === "PARTIAL"
  );
  const gaps: JdGap[] = matches
    .filter((match) => match.strength === "NONE")
    .map((match) => ({
      skillName: match.requirement.skillName,
      priority: match.requirement.priority,
      reason: match.reason,
    }));

  const unparsedLines = requirementLines(text)
    .filter((line) => !lineIsRecognised(line))
    .slice(0, MAX_UNPARSED_LINES)
    .map((line) => (line.length > MAX_LINE_LENGTH ? `${line.slice(0, MAX_LINE_LENGTH)}…` : line));

  const requiredAdjacent = adjacent.filter(
    (match) => match.requirement.priority === "REQUIRED"
  );

  return {
    recognisedRequirements: matches.length,
    direct,
    adjacent,
    requiredAdjacent,
    gaps,
    unparsedLines,
    vocabularySize,
    limitation,
  };
}

/** Drift guard used by tests: every mapped slug must exist as a project. */
export function mappedSlugs(): string[] {
  return Object.values(EVIDENCE_PROJECT_SLUGS).filter((slug): slug is string => Boolean(slug));
}

export function projectSlugs(): string[] {
  return projects.map((project) => project.slug);
}
