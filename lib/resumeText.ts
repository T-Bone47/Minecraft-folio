import { fullResume, type ResumeContent } from "@/data/fullResume";
import { siteIdentity, siteUrls } from "@/data/site";

/**
 * Plain-text mirror of the full resume PDF, for ATS parsers and "paste your
 * resume" portals that mangle a themed PDF. It is built from `data/fullResume.ts`,
 * which derives from the same role resumes as the PDF, so the two cannot drift.
 */
export function buildResumeText(resume: ResumeContent = fullResume): string {
  const contact = [
    "Trichy, Tamil Nadu, India",
    "+91 9500980297",
    siteIdentity.social.email,
    siteIdentity.social.github.replace("https://", ""),
    siteUrls.productionOrigin.replace("https://", ""),
    siteIdentity.social.linkedin.replace("https://www.", ""),
  ].join(" | ");

  const lines = [
    siteIdentity.name,
    resume.headline.replace(/\s*\|\s*/g, "  |  "),
    contact,
    "",
    "PROFESSIONAL SUMMARY",
    resume.summary,
    "",
    "TECHNICAL SKILLS",
    ...resume.skills.map((group) => `${group.label}: ${group.items}`),
    "",
    "EXPERIENCE",
    ...resume.experience.flatMap((role) => [
      `${role.organization} - ${role.role} (${role.period})`,
      ...role.bullets.map((bullet) => `- ${bullet}`),
      "",
    ]),
    "SELECTED ENGINEERING PROJECTS",
    ...resume.projects.flatMap((project) => [
      `${project.name} | ${project.focus} (${project.year})`,
      ...project.bullets.map((bullet) => `- ${bullet}`),
      "",
    ]),
    "EDUCATION & LEADERSHIP",
    `${resume.education.institution} | ${resume.education.program} | ${resume.education.period}`,
    resume.education.leadership,
    "",
    `Portfolio: ${siteUrls.productionOrigin}`,
    `PDF resume: ${siteUrls.resume}`,
    `Role-targeted PDFs: ${siteUrls.productionOrigin}/recruiter`,
    "",
  ];

  return lines.join("\n");
}
