/**
 * The single "full" resume served at /Asish_Oliver_M_Resume.pdf and mirrored at
 * /resume.txt.
 *
 * It is derived from `data/roleResumes.ts`, so the generic document and the two
 * role-targeted ones tell one story: same employer, same dates, same education
 * end year. Nothing is added here that the two supplied documents do not say.
 */
import { roleResumes, type RoleResume } from "@/data/roleResumes";

export type ResumeContent = Pick<
  RoleResume,
  "headline" | "summary" | "skills" | "experience" | "projects" | "education"
>;

const [aiMl, software] = roleResumes;

/**
 * Union of both project lists, keyed by name. When both documents describe the
 * same project, the first wording is kept so this resume does not print the
 * same result twice.
 */
function mergeProjects(): RoleResume["projects"] {
  const byName = new Map<string, RoleResume["projects"][number]>();
  for (const project of [...aiMl.projects, ...software.projects]) {
    if (!byName.has(project.name)) byName.set(project.name, project);
  }
  return [...byName.values()];
}

export const fullResume: ResumeContent = {
  headline: "MOTORSPORT SOFTWARE ENGINEER  |  AI / ML ENGINEER",
  summary:
    "Integrated M.Tech CSE student (expected 2029) and AI/ML & software development intern at IGNICT. " +
    "Work covers embedding-based applicant-job matching, Python/TypeScript APIs, PostgreSQL systems, " +
    "LLM-assisted applications and measurable retrieval evaluation, with an emphasis on reproducibility, " +
    "evidence-backed outputs and automated testing. Projects span grounded LLM assistants, ML forecasting, " +
    "real-time data platforms and motorsport simulation.",
  skills: [
    {
      label: "Programming & Fundamentals",
      items:
        "Python, TypeScript, JavaScript, SQL, Java; object-oriented programming, data structures and algorithms, pandas, NumPy, Matplotlib",
    },
    {
      label: "AI / Machine Learning",
      items:
        "scikit-learn, XGBoost, PyTorch, TensorFlow, forecasting, embeddings, sentence-transformers, vector search, pgvector, NDCG/MRR model evaluation",
    },
    {
      label: "LLM & Agent Systems",
      items:
        "prompt engineering, retrieval-augmented generation (RAG), typed tool calling, structured outputs, context memory, grounding, evaluation harnesses, Groq/Claude APIs, MCP integration testing",
    },
    {
      label: "Backend, Data & APIs",
      items:
        "FastAPI, Node.js/Fastify, REST APIs, PostgreSQL, Prisma, SQLAlchemy, Alembic, WebSockets, Docker, Pytest, Git/GitHub",
    },
    {
      label: "Frontend & Tools",
      items: "React, Angular, HTML/CSS, Playwright, Vercel",
    },
  ],
  experience: [
    {
      organization: aiMl.experience[0].organization,
      role: aiMl.experience[0].role,
      period: aiMl.experience[0].period,
      bullets: [...aiMl.experience[0].bullets, software.experience[0].bullets[1]],
    },
  ],
  projects: mergeProjects(),
  education: aiMl.education,
};
