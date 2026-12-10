import { hiringFacts } from "@/data/hiring";
import { siteIdentity } from "@/data/site";
import { renderPortfolioOgCard } from "@/lib/og/renderOgCard";

export const alt = `${siteIdentity.name} — direct contact channels and email uplink`;
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default function ContactOpenGraphImage() {
  const location = hiringFacts.find((f) => f.label === "Based in")?.value ?? "Trichy, Tamil Nadu, India";
  const availability =
    hiringFacts.find((f) => f.label === "Availability")?.value ?? "Open to AI/ML & SWE internships";

  return renderPortfolioOgCard({
    eyebrow: "COMMUNICATION UPLINK · RESPONSE < 24 HOURS",
    title: "Direct Contact",
    subtitle: `${availability} · ${location}`,
    highlights: [
      {
        label: "DIRECT EMAIL",
        body: siteIdentity.social.email,
        meta: "Web form + mailto uplink",
      },
      {
        label: "GITHUB",
        body: siteIdentity.social.github.replace("https://", ""),
        meta: "Public repositories & commits",
      },
      {
        label: "LINKEDIN",
        body: "asish-oliver-56b454324",
        meta: "Direct messaging & profile",
      },
    ],
    footerNote: "AI/ML, Software Engineering & Motorsport Systems",
    routePath: "/contact",
    accentColor: "#34d399",
  });
}
