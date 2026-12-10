import { education } from "@/data/experience";
import { siteIdentity } from "@/data/site";
import { renderPortfolioOgCard } from "@/lib/og/renderOgCard";

export const alt = `${siteIdentity.name} — engineering background and principles`;
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default function AboutOpenGraphImage() {
  return renderPortfolioOgCard({
    eyebrow: "ENGINEERING PHILOSOPHY & BACKGROUND",
    title: "About Asish Oliver M",
    subtitle: siteIdentity.supportingStatement,
    highlights: [
      {
        label: "PRIMARY FOCUS",
        body: "AI/ML retrieval, Python & TypeScript backends, full-stack systems",
        meta: "Evidence-backed engineering",
      },
      {
        label: "DOMAIN EDGE",
        body: "Real-time telemetry pipelines & quasi-steady lap-time simulation",
        meta: `${education.institution} · ${education.period}`,
      },
    ],
    footerNote: "First-principles software & simulation engineering",
    routePath: "/about",
    accentColor: "#ff8000",
  });
}
