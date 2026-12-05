import { buildResumeText } from "@/lib/resumeText";

export const dynamic = "force-static";

/**
 * /resume.txt — the same resume as the PDF, as plain text, so an ATS or a
 * "paste your resume" form gets parseable content instead of a designed page.
 */
export function GET() {
  return new Response(buildResumeText(), {
    headers: {
      "content-type": "text/plain; charset=utf-8",
      "cache-control": "public, max-age=3600",
    },
  });
}
