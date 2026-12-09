import type { ExperienceEntry, EducationEntry } from "@/types/experience";

export const experience: ExperienceEntry[] = [
  {
    id: "ignict",
    organization: "IGNICT",
    role: "AI/ML & Software Development Intern",
    period: "Aug 2026 — Present",
    focus: [
      "Embedding retrieval (sentence-transformers, pgvector)",
      "Deterministic ranking evaluation (NDCG@3, MRR, Precision@1)",
      "Interniate backend (Fastify, Prisma, PostgreSQL)",
      "Docker configuration & automated validation",
    ],
    isPersonalProject: false,
  },
];

export const education: EducationEntry = {
  institution: "VIT-AP University",
  program: "Integrated M.Tech, Computer Science & Engineering (Core)",
  period: "Expected 2029",
  leadership: "CSI, VIT-AP: Associate Lead · GDG VIT-AP: AI/ML Team Member",
};
