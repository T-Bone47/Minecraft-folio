/**
 * Renders the two role-targeted resumes and the single generic resume into
 * /public as real PDF files.
 *
 *   npm run resume:build
 *
 * The content comes from `data/roleResumes.ts` and `data/fullResume.ts`, so the
 * PDFs, the ATS text mirrors and the /recruiter page all state the same claims.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { roleResumes, type RoleResume, type RoleResumeId } from "../data/roleResumes";
import { fullResume, type ResumeContent } from "../data/fullResume";
import { recruiterSummary } from "../data/recruiterSummary";
import { siteAssets, siteIdentity, siteUrls } from "../data/site";
import { ACCENT, CONTENT_WIDTH, INK, LINK, MARGIN, MUTED, BODY, PAGE_HEIGHT, PdfBuilder, measure } from "./lib/resumePdf";

const PROJECTS_HEADING: Record<RoleResumeId, string> = {
  "ai-ml": "SELECTED AI/ML PROJECTS",
  "software-engineering": "SELECTED ENGINEERING PROJECTS",
};

const contactSegments = [
  { text: "Trichy, Tamil Nadu, India" },
  { text: "+91 9500980297" },
  { text: siteIdentity.social.email, uri: `mailto:${siteIdentity.social.email}` },
  { text: siteIdentity.social.github.replace("https://", ""), uri: siteIdentity.social.github },
  { text: siteUrls.productionOrigin.replace("https://", ""), uri: siteUrls.productionOrigin },
  { text: siteIdentity.social.linkedin.replace("https://www.", ""), uri: siteIdentity.social.linkedin },
];

function drawHeader(pdf: PdfBuilder, headline: string): void {
  const top = PAGE_HEIGHT - 40;

  pdf.text(siteIdentity.name, MARGIN, top, "bold", 20, INK);
  pdf.text(headline, MARGIN, top - 19, "bold", 8.4, LINK);

  // Contact details flow onto a second line only when the first one is full,
  // and each address keeps its own clickable box.
  const size = 8;
  let y = top - 34;
  let x = MARGIN;
  const separator = "   *   ";
  contactSegments.forEach((segment, index) => {
    if (index > 0) {
      const separatorWidth = measure(separator, size);
      if (x + separatorWidth + measure(segment.text, size) > MARGIN + CONTENT_WIDTH) {
        y -= 11;
        x = MARGIN;
      } else {
        pdf.text(separator, x, y, "regular", size, MUTED);
        x += separatorWidth;
      }
    }
    if (segment.uri) {
      pdf.link(segment.text, x, y, size, segment.uri);
    } else {
      pdf.text(segment.text, x, y, "regular", size, MUTED);
    }
    x += measure(segment.text, size);
  });

  pdf.rule(y - 9, ACCENT, 1.2);
  pdf.moveTo(y - 24);
}

function drawSkills(pdf: PdfBuilder, resume: ResumeContent): void {
  pdf.section("TECHNICAL SKILLS");
  for (const group of resume.skills) {
    pdf.ensure(26);
    pdf.text(group.label, MARGIN, pdf.cursor, "bold", 8.4, INK);
    pdf.space(10.4);
    pdf.paragraph(group.items, { indent: 10, size: 8.2, after: 2.5 });
  }
}

function drawExperience(pdf: PdfBuilder, resume: ResumeContent): void {
  pdf.section("EXPERIENCE");
  for (const role of resume.experience) {
    pdf.ensure(40);
    pdf.text(role.organization, MARGIN, pdf.cursor, "bold", 9, INK);
    pdf.textRight(role.period, pdf.cursor, "regular", 8.2, MUTED);
    pdf.space(10.6);
    pdf.text(role.role, MARGIN, pdf.cursor, "italic", 8.6, LINK);
    pdf.space(11.6);
    for (const bullet of role.bullets) pdf.bullet(bullet);
    pdf.space(4);
  }
}

function drawProjects(pdf: PdfBuilder, resume: ResumeContent, heading: string): void {
  pdf.section(heading);
  for (const project of resume.projects) {
    pdf.ensure(38);
    pdf.text(project.name, MARGIN, pdf.cursor, "bold", 8.8, INK);
    const focus = `|  ${project.focus}`;
    const nameWidth = measure(project.name, 8.8, "bold");
    const focusFits = nameWidth + 10 + measure(focus, 8.2, "italic") + 44 < CONTENT_WIDTH;
    if (focusFits) {
      pdf.text(focus, MARGIN + nameWidth + 8, pdf.cursor, "italic", 8.2, LINK);
      pdf.textRight(project.year, pdf.cursor, "regular", 8, MUTED);
      pdf.space(11);
    } else {
      pdf.textRight(project.year, pdf.cursor, "regular", 8, MUTED);
      pdf.space(10.6);
      pdf.text(focus, MARGIN + 4, pdf.cursor, "italic", 8.2, LINK);
      pdf.space(11);
    }
    for (const bullet of project.bullets) pdf.bullet(bullet);
    pdf.space(3);
  }
}

function drawEducation(pdf: PdfBuilder, resume: ResumeContent): void {
  pdf.section("EDUCATION & LEADERSHIP");
  pdf.ensure(34);
  const { institution, program, period, leadership } = resume.education;
  pdf.text(institution, MARGIN, pdf.cursor, "bold", 9, INK);
  pdf.textRight(period, pdf.cursor, "regular", 8.2, MUTED);
  pdf.space(10.6);
  pdf.text(program, MARGIN, pdf.cursor, "regular", 8.6, BODY);
  pdf.space(10.6);
  pdf.paragraph(leadership, { size: 8.2, color: MUTED, after: 2 });
}

export function renderResumePdf(resume: ResumeContent, headline: string, projectsHeading: string): Buffer {
  const pdf = new PdfBuilder();
  drawHeader(pdf, headline);
  pdf.section("PROFESSIONAL SUMMARY");
  pdf.paragraph(resume.summary, { size: 8.6, after: 2 });
  drawSkills(pdf, resume);
  drawExperience(pdf, resume);
  drawProjects(pdf, resume, projectsHeading);
  drawEducation(pdf, resume);
  return pdf.build();
}

export function renderRoleResumePdf(resume: RoleResume): Buffer {
  return renderResumePdf(resume, resume.headline, PROJECTS_HEADING[resume.id]);
}

/** The single generic resume, from the same facts as both role versions. */
export function renderFullResumePdf(): Buffer {
  return renderResumePdf(fullResume, fullResume.headline, "SELECTED ENGINEERING PROJECTS");
}

function drawInlineSummarySection(pdf: PdfBuilder, title: string): void {
  pdf.ensure(34);
  pdf.space(3);
  pdf.text(title, MARGIN, pdf.cursor, "bold", 9.2, INK);
  pdf.space(4);
  pdf.rule(pdf.cursor, ACCENT, 1.2);
  pdf.space(11);
}

/**
 * Renders the single-page recruiter summary PDF from `data/recruiterSummary.ts`.
 * Throws if content spills past page 1 so the 1-page promise cannot silently break.
 */
export function renderRecruiterSummaryPdf(): Buffer {
  const pdf = new PdfBuilder();
  drawHeader(pdf, recruiterSummary.headline);
  pdf.moveTo(pdf.cursor + 7);
  pdf.text(recruiterSummary.domainEdge, MARGIN, pdf.cursor, "italic", 7.8, MUTED);
  pdf.space(11);

  drawInlineSummarySection(pdf, "AVAILABILITY & HIRING SNAPSHOT");
  for (const item of recruiterSummary.hiringSnapshot) {
    pdf.paragraph(`${item.label}: ${item.value}`, { size: 7.9, after: 1 });
  }

  drawInlineSummarySection(pdf, "ROLE PRIORITY (STRONGEST EVIDENCE FIRST)");
  recruiterSummary.roles.forEach((role, index) => {
    pdf.paragraph(`#${index + 1} ${role.label} (${role.tier}): ${role.note}`, {
      size: 7.8,
      after: 1.2,
    });
  });

  drawInlineSummarySection(pdf, "EXPERIENCE & EDUCATION");
  pdf.text(recruiterSummary.experience.organization, MARGIN, pdf.cursor, "bold", 8.6, INK);
  pdf.textRight(recruiterSummary.experience.period, pdf.cursor, "regular", 7.9, MUTED);
  pdf.space(9.6);
  pdf.text(recruiterSummary.experience.role, MARGIN, pdf.cursor, "italic", 8.1, LINK);
  pdf.space(10.2);
  for (const bullet of recruiterSummary.experience.bullets) {
    pdf.bullet(bullet, { size: 7.8, after: 0.5 });
  }
  pdf.space(2);
  pdf.text(recruiterSummary.education.institution, MARGIN, pdf.cursor, "bold", 8.5, INK);
  pdf.textRight(recruiterSummary.education.period, pdf.cursor, "regular", 7.9, MUTED);
  pdf.space(9.6);
  pdf.text(recruiterSummary.education.program, MARGIN, pdf.cursor, "regular", 8.0, BODY);
  pdf.space(9.6);
  pdf.paragraph(recruiterSummary.education.leadership, { size: 7.7, color: MUTED, after: 1 });

  drawInlineSummarySection(pdf, "TECHNICAL SKILLS");
  for (const group of recruiterSummary.skills) {
    pdf.paragraph(`${group.label}: ${group.items}`, { size: 7.7, after: 1 });
  }

  drawInlineSummarySection(pdf, "TOP 3 PROJECTS");
  for (const project of recruiterSummary.topProjects) {
    pdf.text(`${project.title} (${project.year})`, MARGIN, pdf.cursor, "bold", 8.3, INK);
    if (project.repository) {
      const repoLabel = project.repository.replace("https://", "");
      const width = measure(repoLabel, 7.6);
      pdf.link(repoLabel, MARGIN + CONTENT_WIDTH - width, pdf.cursor, 7.6, project.repository);
    }
    pdf.space(9.4);
    pdf.paragraph(`${project.tagline} - ${project.summary} [${project.stack.join(", ")}]`, {
      indent: 6,
      size: 7.7,
      after: 2,
    });
  }

  pdf.space(4);
  const footerPrefix = "Interactive summary & role-specific resumes: ";
  const summaryPageUrl = `${siteUrls.productionOrigin}/summary`;
  pdf.text(footerPrefix, MARGIN, pdf.cursor, "italic", 7.5, MUTED);
  pdf.link(summaryPageUrl, MARGIN + measure(footerPrefix, 7.5), pdf.cursor, 7.5, summaryPageUrl);

  if (pdf.pageCount !== 1) {
    throw new Error(`Expected 1-page recruiter summary PDF, got ${pdf.pageCount} pages`);
  }
  return pdf.build();
}

function main(): void {
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
  mkdirSync(resolve(root, "public"), { recursive: true });

  for (const resume of roleResumes) {
    const pdf = renderRoleResumePdf(resume);
    const outPath = resolve(root, "public", resume.fileName);
    writeFileSync(outPath, pdf);
    console.log(`${resume.fileName}: ${(pdf.length / 1024).toFixed(1)} KB`);
  }

  // The file every nav, HUD, world and CLI link points at. It is rendered from
  // the same facts, so a recruiter never sees a second, older story.
  const fullPdf = renderFullResumePdf();
  const fullName = siteAssets.resumePdf.replace(/^\//, "");
  writeFileSync(resolve(root, "public", fullName), fullPdf);
  console.log(`${fullName}: ${(fullPdf.length / 1024).toFixed(1)} KB`);

  const summaryPdf = renderRecruiterSummaryPdf();
  const summaryName = siteAssets.summaryPdf.replace(/^\//, "");
  writeFileSync(resolve(root, "public", summaryName), summaryPdf);
  console.log(`${summaryName}: ${(summaryPdf.length / 1024).toFixed(1)} KB`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main();
}
