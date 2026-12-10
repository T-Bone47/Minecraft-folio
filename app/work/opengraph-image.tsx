import { projects } from "@/data/projects";
import { siteIdentity } from "@/data/site";
import { renderPortfolioOgCard } from "@/lib/og/renderOgCard";

export const alt = `${siteIdentity.name} — ${projects.length} engineering systems and case studies`;
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default function WorkOpenGraphImage() {
  return renderPortfolioOgCard({
    eyebrow: `${projects.length} CANONICAL SYSTEMS · CASE STUDIES`,
    title: "Engineering Systems & Labs",
    subtitle: "Telemetry pipelines, vehicle simulation, and applied AI/ML",
    highlights: projects.slice(0, 3).map((project) => ({
      label: `${project.year} · ${project.category.toUpperCase()}`,
      body: project.title,
      meta: project.technologies.slice(0, 3).join(" · "),
    })),
    footerNote: "Architecture, source links & evidence grades",
    routePath: "/work",
    accentColor: "#ff8000",
  });
}
