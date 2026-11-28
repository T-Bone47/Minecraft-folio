import React from "react";
import type { Metadata } from "next";
import { CodeReviewWorkbench } from "@/components/handoff/CodeReviewWorkbench";
import { HandoffPage, handoffMetadata } from "@/components/handoff/HandoffPage";
import { REVIEW_CASES } from "@/lib/handoff/reviewCaseRegistry";

export const metadata: Metadata = handoffMetadata(
  "Engineering Code Review Laboratory — Frontier Handoff",
  "Real defects found in this codebase, the reasoning that found them, the correction, and the test that keeps them fixed.",
  "/handoff/reviews"
);

export default function ReviewsPage() {
  const historical = REVIEW_CASES.filter((record) => record.caseType === "VERIFIED_HISTORICAL").length;
  return (
    <HandoffPage
      path="/handoff/reviews"
      badge="MODULE D — CODE REVIEW LABORATORY"
      title="REVIEW THE REVIEW"
      tagline="A defect is only evidence of judgement if the reasoning and the correction are inspectable."
      description={`${REVIEW_CASES.length} cases, ${historical} classified as verified historical and ${REVIEW_CASES.length - historical} as educational exercises. The label matters: an educational case does not claim a recorded commit pair, even when the defect was real.`}
    >
      <CodeReviewWorkbench />
    </HandoffPage>
  );
}
