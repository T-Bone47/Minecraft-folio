import React from "react";
import Link from "next/link";
import { Metadata } from "next";
import { ArrowLeft, Download, ExternalLink, FileText } from "lucide-react";
import { PortfolioNav } from "@/components/navigation/PortfolioNav";
import { PortfolioFooter } from "@/components/navigation/PortfolioFooter";
import { RedstoneStatusBar } from "@/components/navigation/RedstoneStatusBar";
import { PrintSummaryButton } from "@/components/summary/PrintSummaryButton";
import { recruiterSummary } from "@/data/recruiterSummary";
import { canonicalUrl } from "@/lib/siteMetadata";

const SUMMARY_TITLE = "1-Page Recruiter Summary — Asish Oliver M";
const SUMMARY_DESCRIPTION =
  "Printable single-page recruiter summary for Asish Oliver M: role priority, hiring availability, skills, IGNICT experience, top three projects, and direct contact.";
const SUMMARY_CANONICAL = canonicalUrl("/summary");

export const metadata: Metadata = {
  title: SUMMARY_TITLE,
  description: SUMMARY_DESCRIPTION,
  alternates: SUMMARY_CANONICAL ? { canonical: SUMMARY_CANONICAL } : undefined,
  openGraph: {
    type: "website",
    siteName: "Asish Engineering World",
    locale: "en_US",
    url: SUMMARY_CANONICAL,
    title: SUMMARY_TITLE,
    description: SUMMARY_DESCRIPTION,
  },
  twitter: {
    card: "summary_large_image",
    title: SUMMARY_TITLE,
    description: SUMMARY_DESCRIPTION,
  },
};

export default function RecruiterSummaryPage() {
  const { contact, hiringSnapshot, roles, experience, skills, topProjects, education } = recruiterSummary;

  return (
    <div className="min-h-screen bg-transparent text-[#f4f4f5] font-sans selection:bg-[#ff8000] selection:text-black print:bg-white print:text-zinc-900">
      <div className="print:hidden">
        <PortfolioNav />
        <RedstoneStatusBar
          status="SUMMARY: 1-PAGE RECRUITER SHEET"
          location="PRINTABLE & SHAREABLE"
          badgeText="PDF"
          badgeLabel="RECRUITER HUB"
          badgeHref="/recruiter"
        />
      </div>

      <main id="main-content" className="max-w-4xl mx-auto px-3 sm:px-6 py-6 sm:py-10 space-y-5 print:max-w-none print:px-0 print:py-0 print:space-y-0">
        {/* Action Bar (hidden when printing) */}
        <div className="print:hidden mc-gui-box p-4 flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-wrap items-center gap-2.5">
            <Link
              href="/recruiter"
              className="mc-btn-stone px-3 py-2 text-[10px] font-pixel flex items-center gap-1.5"
            >
              <ArrowLeft className="w-3.5 h-3.5" />
              <span>RECRUITER HUB</span>
            </Link>
            <PrintSummaryButton />
            <a
              href={recruiterSummary.summaryPdfHref}
              download={recruiterSummary.summaryPdfFileName}
              className="mc-btn-emerald px-3.5 py-2 text-[10px] font-pixel flex items-center gap-2"
            >
              <Download className="w-3.5 h-3.5" />
              <span>DOWNLOAD 1-PAGE PDF</span>
            </a>
          </div>

          <div className="flex flex-wrap items-center gap-3 text-[10px] font-pixel text-zinc-400">
            <a href="/resume.txt" className="hover:text-white flex items-center gap-1">
              <FileText className="w-3.5 h-3.5 text-sky-400" />
              <span>ATS PLAIN TEXT</span>
            </a>
            <Link href="/dossier" className="hover:text-white">
              2-PAGE DOSSIER
            </Link>
          </div>
        </div>

        {/* Printable Single-Page Sheet */}
        <article
          aria-label="Printable one-page recruiter summary"
          className="bg-white text-zinc-900 border-2 border-zinc-300 shadow-2xl p-4 sm:p-7 space-y-4 font-sans print:border-0 print:shadow-none print:p-0 print:space-y-2.5 print:text-[10px] print:leading-[1.28]"
        >
          {/* Header & Contact */}
          <header className="border-b-2 border-amber-500 pb-2.5 print:pb-1.5 space-y-1">
            <div className="flex flex-col sm:flex-row sm:items-baseline justify-between gap-1">
              <h1 className="text-xl sm:text-2xl font-bold tracking-tight text-zinc-950 print:text-lg">
                {recruiterSummary.name}
              </h1>
              <span className="text-[11px] font-semibold uppercase tracking-wider text-zinc-600 print:text-[9px]">
                {contact.location} · {contact.timezone}
              </span>
            </div>

            <p className="text-xs sm:text-sm font-bold text-blue-800 print:text-[10px]">
              {recruiterSummary.headline}
            </p>
            <p className="text-[11px] italic text-zinc-600 print:text-[9px]">
              {recruiterSummary.domainEdge}
            </p>

            <div className="flex flex-wrap items-center gap-x-3 gap-y-1 pt-1 text-[11px] text-zinc-700 print:text-[8.5px]">
              <span>{contact.phone}</span>
              <span aria-hidden="true">·</span>
              <a href={`mailto:${contact.email}`} className="text-blue-700 underline break-all">
                {contact.email}
              </a>
              <span aria-hidden="true">·</span>
              <a
                href={contact.github}
                target="_blank"
                rel="noopener noreferrer"
                className="text-blue-700 underline break-all"
              >
                {contact.github.replace("https://", "")}
              </a>
              <span aria-hidden="true">·</span>
              <a
                href={contact.linkedin}
                target="_blank"
                rel="noopener noreferrer"
                className="text-blue-700 underline break-all"
              >
                {contact.linkedin.replace("https://www.", "")}
              </a>
              <span aria-hidden="true">·</span>
              <a
                href={contact.portfolio}
                target="_blank"
                rel="noopener noreferrer"
                className="text-blue-700 underline break-all"
              >
                {contact.portfolio.replace("https://", "")}
              </a>
            </div>
          </header>

          {/* Availability & Hiring Snapshot */}
          <section className="space-y-1.5 print:space-y-1">
            <h2 className="text-[11px] font-bold uppercase tracking-wider text-zinc-900 border-b border-zinc-300 pb-0.5 print:text-[9.5px]">
              Availability &amp; Hiring Snapshot
            </h2>
            <dl className="grid grid-cols-1 sm:grid-cols-2 gap-x-4 gap-y-1 text-xs print:grid-cols-2 print:gap-y-0.5 print:text-[9px]">
              {hiringSnapshot.map((item) => (
                <div key={item.label} className="min-w-0">
                  <dt className="font-semibold text-zinc-800 inline">{item.label}: </dt>
                  <dd className="text-zinc-700 inline">{item.value}</dd>
                </div>
              ))}
            </dl>
          </section>

          {/* Role Priority */}
          <section className="space-y-1.5 print:space-y-1">
            <h2 className="text-[11px] font-bold uppercase tracking-wider text-zinc-900 border-b border-zinc-300 pb-0.5 print:text-[9.5px]">
              Role Priority (Strongest Evidence First)
            </h2>
            <ol className="space-y-1 text-xs print:space-y-0.5 print:text-[8.8px]">
              {roles.map((role, index) => (
                <li key={role.id} className="text-zinc-800">
                  <strong className="text-zinc-950">
                    #{index + 1} {role.label} ({role.tier}):
                  </strong>{" "}
                  <span className="text-zinc-700">{role.note}</span>
                </li>
              ))}
            </ol>
          </section>

          {/* Experience & Education */}
          <section className="space-y-2 print:space-y-1">
            <h2 className="text-[11px] font-bold uppercase tracking-wider text-zinc-900 border-b border-zinc-300 pb-0.5 print:text-[9.5px]">
              Experience &amp; Education
            </h2>
            <div className="space-y-1">
              <div className="flex flex-wrap items-baseline justify-between gap-1 text-xs print:text-[9.5px]">
                <div>
                  <strong className="text-zinc-950">{experience.organization}</strong>{" "}
                  <span className="italic text-blue-800">— {experience.role}</span>
                </div>
                <span className="text-[11px] text-zinc-600 print:text-[8.5px]">{experience.period}</span>
              </div>
              <ul className="list-disc pl-4 space-y-0.5 text-xs text-zinc-700 print:text-[8.8px] print:space-y-0">
                {experience.bullets.map((bullet) => (
                  <li key={bullet}>{bullet}</li>
                ))}
              </ul>
            </div>

            <div className="flex flex-wrap items-baseline justify-between gap-1 text-xs pt-0.5 print:text-[9px]">
              <div>
                <strong className="text-zinc-950">{education.institution}</strong>{" "}
                <span className="text-zinc-700">— {education.program}</span>
                <span className="block text-[11px] text-zinc-600 print:text-[8.3px]">{education.leadership}</span>
              </div>
              <span className="text-[11px] text-zinc-600 print:text-[8.5px]">{education.period}</span>
            </div>
          </section>

          {/* Technical Skills */}
          <section className="space-y-1 print:space-y-0.5">
            <h2 className="text-[11px] font-bold uppercase tracking-wider text-zinc-900 border-b border-zinc-300 pb-0.5 print:text-[9.5px]">
              Technical Skills
            </h2>
            <div className="space-y-0.5 text-xs text-zinc-700 print:text-[8.8px]">
              {skills.map((group) => (
                <div key={group.label}>
                  <strong className="text-zinc-950">{group.label}:</strong> {group.items}
                </div>
              ))}
            </div>
          </section>

          {/* Top 3 Projects */}
          <section className="space-y-1.5 print:space-y-1">
            <h2 className="text-[11px] font-bold uppercase tracking-wider text-zinc-900 border-b border-zinc-300 pb-0.5 print:text-[9.5px]">
              Top 3 Projects
            </h2>
            <div className="space-y-1.5 print:space-y-1">
              {topProjects.map((project) => (
                <div key={project.id} className="text-xs print:text-[8.8px]">
                  <div className="flex flex-wrap items-baseline justify-between gap-x-2">
                    <div className="font-semibold text-zinc-950">
                      <Link href={`/work/${project.slug}`} className="hover:underline">
                        {project.title}
                      </Link>{" "}
                      <span className="font-normal text-zinc-500">({project.year})</span>
                      <span className="font-normal text-zinc-700"> — {project.tagline}</span>
                    </div>
                    {project.repository && (
                      <a
                        href={project.repository}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="text-[11px] text-blue-700 underline inline-flex items-center gap-0.5 print:text-[8.2px]"
                      >
                        <span>{project.repository.replace("https://", "")}</span>
                        <ExternalLink className="w-2.5 h-2.5 print:hidden" />
                      </a>
                    )}
                  </div>
                  <p className="text-zinc-700">
                    {project.summary}{" "}
                    <span className="text-zinc-500">[{project.stack.join(", ")}]</span>
                  </p>
                </div>
              ))}
            </div>
          </section>

          {/* Footer line */}
          <footer className="pt-1.5 border-t border-zinc-300 flex flex-wrap items-center justify-between gap-2 text-[10px] text-zinc-600 print:pt-1 print:text-[8px]">
            <span>
              Interactive summary &amp; role-specific resumes:{" "}
              <Link href="/recruiter" className="text-blue-700 underline">
                {contact.portfolio}/recruiter
              </Link>
            </span>
            <span>Summary PDF: {recruiterSummary.summaryPdfFileName}</span>
          </footer>
        </article>
      </main>

      <div className="print:hidden">
        <PortfolioFooter />
      </div>
    </div>
  );
}
