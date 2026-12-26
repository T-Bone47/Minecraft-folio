import { recruiterSummary } from "@/data/recruiterSummary";
import { renderPortfolioOgCard } from "@/lib/og/renderOgCard";

export const alt = `${recruiterSummary.name} — 1-page printable recruiter summary`;
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default function SummaryOpenGraphImage() {
  return renderPortfolioOgCard({
    eyebrow: "1-PAGE PRINTABLE SUMMARY · PDF READY",
    title: recruiterSummary.name,
    subtitle: recruiterSummary.headline,
    highlights: [
      {
        label: "AVAILABILITY",
        body: recruiterSummary.hiringSnapshot[0]?.value ?? "Open to AI/ML & SWE internships",
        meta: recruiterSummary.hiringSnapshot[1]?.value ?? "Available immediately",
      },
      {
        label: "EXPERIENCE",
        body: `${recruiterSummary.experience.organization} — ${recruiterSummary.experience.role}`,
        meta: recruiterSummary.experience.period,
      },
      {
        label: "TOP PROJECTS",
        body: recruiterSummary.topProjects.map((project) => project.title).join(" · "),
        meta: `${recruiterSummary.education.institution} (${recruiterSummary.education.period})`,
      },
    ],
    footerNote: "Role order, skills, projects & contact on one page",
    routePath: "/summary",
    accentColor: "#34d399",
  });
}
