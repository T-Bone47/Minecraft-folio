import { roleResumes, type RoleResume } from "@/data/roleResumes";
import { siteIdentity, siteUrls } from "@/data/site";

/**
 * Plain-text mirror of a role-targeted resume PDF, for ATS parsers and
 * "paste your resume" forms. Every line is built from `data/roleResumes.ts`,
 * the same module the PDF is rendered from, so the two cannot disagree.
 */
export function buildRoleResumeText(resume: RoleResume): string {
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
    resume.id === "ai-ml" ? "SELECTED AI/ML PROJECTS" : "SELECTED ENGINEERING PROJECTS",
    ...resume.projects.flatMap((project) => [
      `${project.name} | ${project.focus} (${project.year})`,
      ...project.bullets.map((bullet) => `- ${bullet}`),
      "",
    ]),
    "EDUCATION & LEADERSHIP",
    `${resume.education.institution} | ${resume.education.program} | ${resume.education.period}`,
    resume.education.leadership,
    "",
  ];

  return lines.join("\n");
}

export const roleResumeTexts: Record<string, string> = Object.fromEntries(
  roleResumes.map((resume) => [resume.id, buildRoleResumeText(resume)])
);
