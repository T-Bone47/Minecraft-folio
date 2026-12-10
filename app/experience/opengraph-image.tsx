import { education, experience } from "@/data/experience";
import { siteIdentity } from "@/data/site";
import { renderPortfolioOgCard } from "@/lib/og/renderOgCard";

export const alt = `${siteIdentity.name} — engineering experience and education timeline`;
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default function ExperienceOpenGraphImage() {
  const role = experience[0];

  return renderPortfolioOgCard({
    eyebrow: "EXPERIENCE, EDUCATION & ENGINEERING TRACKS",
    title: "Experience & Trajectory",
    subtitle: `${role.organization} — ${role.role}`,
    highlights: [
      {
        label: role.period.toUpperCase(),
        body: role.focus.slice(0, 2).join(" · "),
        meta: role.organization,
      },
      {
        label: (education.period ?? "Expected 2029").toUpperCase(),
        body: education.program,
        meta: education.institution,
      },
      {
        label: "LEADERSHIP",
        body: education.leadership ?? "VIT-AP technical communities",
        meta: "Campus technical communities",
      },
    ],
    footerNote: "Verified internship work and interactive engineering labs",
    routePath: "/experience",
    accentColor: "#38bdf8",
  });
}
