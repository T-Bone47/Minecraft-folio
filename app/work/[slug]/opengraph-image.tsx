import { projects, getProjectBySlug } from "@/data/projects";
import { siteIdentity } from "@/data/site";
import { renderPortfolioOgCard } from "@/lib/og/renderOgCard";

export const alt = `${siteIdentity.name} — technical system case study`;
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export function generateStaticParams() {
  return projects.map((project) => ({ slug: project.slug }));
}

export default async function ProjectOpenGraphImage({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  const project = getProjectBySlug(slug) ?? projects[0];

  return renderPortfolioOgCard({
    eyebrow: `CASE STUDY · ${project.year} · ${project.facility.toUpperCase()}`,
    title: project.title,
    subtitle: project.tagline,
    highlights: [
      {
        label: "CORE STACK",
        body: project.technologies.slice(0, 5).join(", "),
        meta: project.domains.join(" · "),
      },
      {
        label: "EVIDENCE STATUS",
        body: project.evidenceReview?.status ?? project.currentState ?? "Documented system architecture",
        meta: project.links?.repository ? "Public GitHub source linked" : "In active development",
      },
    ],
    footerNote: "Problem, architecture, limitations & lessons",
    routePath: `/work/${project.slug}`,
    accentColor: "#38bdf8",
  });
}
