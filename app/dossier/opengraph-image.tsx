import { education } from "@/data/experience";
import { siteIdentity } from "@/data/site";
import { renderPortfolioOgCard } from "@/lib/og/renderOgCard";

export const alt = `${siteIdentity.name} — hiring committee 2-page executive dossier`;
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default function DossierOpenGraphImage() {
  return renderPortfolioOgCard({
    eyebrow: "HIRING COMMITTEE BRIEFING · 2-PAGE PRINTABLE PACKET",
    title: "Executive Dossier",
    subtitle: "Commit provenance, architectural invariants, and ATS summary export",
    highlights: [
      {
        label: "4 ROLE TRACKS",
        body: "Motorsport, Distributed Systems, Applied AI/ML, Systems Architect",
        meta: "Switchable role perspective",
      },
      {
        label: "PRINT & EXPORT",
        body: "2-page committee PDF print layout, ATS blurb copy & JSON manifest",
        meta: education.institution,
      },
    ],
    footerNote: "Technical depth & mathematical evidence packet",
    routePath: "/dossier",
    accentColor: "#eab308",
  });
}
