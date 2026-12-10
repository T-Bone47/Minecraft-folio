import { countWord, siteCounts } from "@/lib/siteFacts";

/**
 * The recruiter's route through the site, ordered by the time they have:
 * 30 seconds, 2 minutes, 10 minutes. Every link points at a page that
 * already exists, so the path adds no new pages.
 */
export interface StartHereLink {
  href: string;
  label: string;
}

export interface StartHereStep {
  budget: string;
  title: string;
  body: string;
  links: StartHereLink[];
}

export const startHerePath: StartHereStep[] = [
  {
    budget: "30 SECONDS",
    title: "The role order and the proof",
    body: "Read the role priority below, then the top three systems. Take the resume for the role you are hiring for, or the 2-page packet.",
    links: [
      { href: "/recruiter#role-resumes", label: "RESUMES" },
      { href: "/dossier", label: "2-PAGE PDF DOSSIER" },
    ],
  },
  {
    budget: "2 MINUTES",
    title: "One case study that matches the role",
    body: "AI/ML roles: open RaceMind-AI. Software engineering roles: open Live F1 Intelligence. Each page states the problem, the design and the measured result.",
    links: [
      { href: "/work/racemind-ai", label: "RACEMIND-AI" },
      { href: "/work/live-f1-intelligence", label: "LIVE F1 INTELLIGENCE" },
    ],
  },
  {
    budget: "10 MINUTES",
    title: "Range and claim checks",
    body: `All ${countWord(siteCounts.systems)} systems, the arena that challenges my claims, the 60-second proofcast and the work timeline.`,
    links: [
      { href: "/work", label: "ALL SYSTEMS" },
      { href: "/roleforge?tab=defense", label: "CLAIM CHECKS" },
      { href: "/proofcast", label: "60-SECOND PROOFCAST" },
      { href: "/experience", label: "TIMELINE" },
    ],
  },
];
