import { fullResume } from "@/data/fullResume";
import { hiringFacts } from "@/data/hiring";
import { projects } from "@/data/projects";
import { roleResumes } from "@/data/roleResumes";
import { rolePriority, siteAssets, siteIdentity, siteUrls } from "@/data/site";

export interface SummaryProject {
  id: string;
  slug: string;
  title: string;
  year: string;
  tagline: string;
  summary: string;
  stack: string[];
  repository?: string;
}

export interface RecruiterSummaryData {
  name: string;
  headline: string;
  domainEdge: string;
  summaryPdfHref: string;
  summaryPdfFileName: string;
  contact: {
    location: string;
    timezone: string;
    phone: string;
    email: string;
    github: string;
    linkedin: string;
    portfolio: string;
  };
  hiringSnapshot: Array<{ label: string; value: string }>;
  roles: typeof rolePriority;
  experience: {
    organization: string;
    role: string;
    period: string;
    bullets: string[];
  };
  skills: typeof fullResume.skills;
  topProjects: SummaryProject[];
  education: typeof fullResume.education;
}

function factValue(label: string): string {
  return hiringFacts.find((fact) => fact.label === label)?.value ?? "";
}

const [aiMlResume, softwareResume] = roleResumes;

/**
 * Single source of truth for the printable 1-page /summary page and its
 * generated PDF (/Asish_Oliver_M_Recruiter_Summary.pdf). Every field comes
 * directly from existing verified site and resume data.
 */
export const recruiterSummary: RecruiterSummaryData = {
  name: siteIdentity.name,
  headline: "AI / ML ENGINEER · SOFTWARE ENGINEER · FULL STACK DEVELOPER",
  domainEdge: "Domain edge: Motorsport telemetry & numerical vehicle simulation",
  summaryPdfHref: siteAssets.summaryPdf,
  summaryPdfFileName: siteAssets.summaryPdf.replace(/^\//, ""),
  contact: {
    location: factValue("Based in") || "Trichy, Tamil Nadu, India",
    timezone: factValue("Time zone") || "IST (UTC+05:30)",
    phone: "+91 9500980297",
    email: siteIdentity.social.email,
    github: siteIdentity.social.github,
    linkedin: siteIdentity.social.linkedin,
    portfolio: siteUrls.productionOrigin,
  },
  hiringSnapshot: [
    { label: "Availability", value: factValue("Availability") },
    { label: "Notice period", value: factValue("Notice period") },
    { label: "Work authorization", value: factValue("Work authorization") },
    { label: "Location / Relocation", value: `${factValue("Based in")} · ${factValue("Time zone")} · ${factValue("Open to")}` },
  ].filter((item) => Boolean(item.value)),
  roles: rolePriority,
  experience: {
    organization: aiMlResume.experience[0].organization,
    role: aiMlResume.experience[0].role,
    period: aiMlResume.experience[0].period,
    bullets: [
      aiMlResume.experience[0].bullets[0],
      aiMlResume.experience[0].bullets[1],
      softwareResume.experience[0].bullets[1],
    ],
  },
  skills: fullResume.skills,
  topProjects: projects.slice(0, 3).map((project) => ({
    id: project.id,
    slug: project.slug,
    title: project.title,
    year: project.year,
    tagline: project.tagline,
    summary: project.evidenceReview?.summary ?? project.description,
    stack: project.technologies.slice(0, 6),
    repository: project.links?.repository,
  })),
  education: fullResume.education,
};
