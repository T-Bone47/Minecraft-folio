import { education } from "@/data/experience";
import { hiringFacts } from "@/data/hiring";
import { projects } from "@/data/projects";
import { siteIdentity, siteUrls } from "@/data/site";
import type { ProjectDomain } from "@/types/project";

/**
 * Text the CLI prints about the candidate.
 *
 * Every value is read from the same modules the pages render, so the terminal
 * cannot contradict the site: education comes from `data/experience`, roles and
 * URLs from `data/site`, the stack from the technologies actually listed on the
 * case studies, and availability from `data/hiring`.
 */

const DOMAIN_LABELS: Record<ProjectDomain, string> = {
  motorsport: "Motorsport software",
  simulation: "Numerical simulation",
  "ai-ml": "Applied AI/ML",
  game: "Simulation games",
  data: "Real-time data pipelines",
};

function hiringFact(label: string): string | undefined {
  return hiringFacts.find((fact) => fact.label === label)?.value;
}

function pad(label: string): string {
  return `${label}:`.padEnd(17);
}

/** "VIT-AP University (Integrated M.Tech — Computer Science & Engineering)" */
export function affiliationLine(): string {
  return `${education.institution} (${education.program})`;
}

/** Technologies ranked by how many case studies list them. */
export function technologyFrequency(): Array<{ name: string; systems: number }> {
  const counts = new Map<string, number>();
  for (const project of projects) {
    for (const technology of project.technologies ?? []) {
      counts.set(technology, (counts.get(technology) ?? 0) + 1);
    }
  }
  return [...counts.entries()]
    .map(([name, systems]) => ({ name, systems }))
    .sort((a, b) => b.systems - a.systems || a.name.localeCompare(b.name));
}

/** The domains the case studies actually cover, in first-seen order. */
export function domainLine(): string {
  const seen = new Set<ProjectDomain>();
  for (const project of projects) {
    for (const domain of project.domains ?? []) seen.add(domain);
  }
  return [...seen].map((domain) => DOMAIN_LABELS[domain] ?? domain).join(" · ");
}

export function resumeBriefLines(): string[] {
  const stack = technologyFrequency()
    .slice(0, 8)
    .map((entry) => entry.name)
    .join(", ");

  return [
    `==================== ${siteIdentity.name} — RESUME BRIEF ====================`,
    `${pad("EDUCATION")}${affiliationLine()}`,
    `${pad("EXPERIENCE")}${siteIdentity.primaryRole.join(" · ")}`,
    `${pad("DOMAINS")}${domainLine()}`,
    `${pad("STACK")}${stack}`,
    `${pad("SYSTEMS")}${projects.length} case studies documented on this site`,
    "",
    "DOWNLOAD THE FULL RESUME:",
    `  ${siteUrls.resume}`,
    "  Plain text (ATS friendly): /resume.txt",
    "=======================================================================",
  ];
}

export function contactLines(): string[] {
  return [
    "---------------- DIRECT COMMUNICATION CHANNELS ----------------",
    `${pad("EMAIL")}${siteIdentity.social.email}`,
    `${pad("GITHUB")}${siteIdentity.social.github}`,
    `${pad("LINKEDIN")}${siteIdentity.social.linkedin}`,
    `${pad("LOCATION")}${hiringFact("Based in") ?? "—"}`,
    `${pad("RESPONSE")}Available for interviews and technical discussions within 24 hours.`,
    "----------------------------------------------------------------",
  ];
}

export function whoamiLines(): string[] {
  return [
    `${pad("CANDIDATE")}${siteIdentity.name}`,
    `${pad("SPECIALIZATION")}${siteIdentity.primaryRole.join(" · ")}`,
    `${pad("LOCATION")}${hiringFact("Based in") ?? "—"}`,
    `${pad("AFFILIATION")}${affiliationLine()}`,
    `${pad("PORTFOLIO")}${siteUrls.productionOrigin}`,
    `${pad("GITHUB")}${siteIdentity.social.github}`,
    `${pad("AVAILABILITY")}${hiringFact("Notice period") ?? hiringFact("Availability") ?? "—"}`,
  ];
}
