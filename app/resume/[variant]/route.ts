import { getRoleResume } from "@/data/roleResumes";
import { buildRoleResumeText } from "@/lib/roleResumeText";

export const dynamic = "force-static";

/**
 * /resume/ai-ml.txt and /resume/software-engineering.txt — the role-targeted
 * resumes as plain text, so an ATS or a paste-your-resume form gets parseable
 * content instead of a designed PDF.
 */
export function generateStaticParams() {
  return [{ variant: "ai-ml.txt" }, { variant: "software-engineering.txt" }];
}

export async function GET(_request: Request, { params }: { params: Promise<{ variant: string }> }) {
  const { variant } = await params;
  const resume = getRoleResume(variant.replace(/\.txt$/, ""));

  if (!resume) {
    return new Response("Not found\n", {
      status: 404,
      headers: { "content-type": "text/plain; charset=utf-8" },
    });
  }

  return new Response(buildRoleResumeText(resume), {
    headers: {
      "content-type": "text/plain; charset=utf-8",
      "cache-control": "public, max-age=3600",
    },
  });
}
