import React from "react";
import type { Metadata } from "next";
import { FeedbackAndImpact } from "@/components/handoff/FeedbackAndImpact";
import { HandoffPage, handoffMetadata } from "@/components/handoff/HandoffPage";
import { FEEDBACK_STATUS } from "@/lib/handoff/feedbackRegistry";

export const metadata: Metadata = handoffMetadata(
  "Engineering Impact and Feedback — Frontier Handoff",
  "Genuine external feedback only. No testimonials, adoption numbers or users are invented.",
  "/handoff/feedback"
);

export default function FeedbackPage() {
  return (
    <HandoffPage
      path="/handoff/feedback"
      badge="MODULE H — ENGINEERING IMPACT AND FEEDBACK"
      title="NO USERS, NO TESTIMONIALS, NO INVENTIONS"
      tagline="An empty feedback section is more credible than a fabricated one."
      description={`${FEEDBACK_STATUS.externalTesters} external testers and ${FEEDBACK_STATUS.publishedRecords} published feedback records. This page documents what a real record would have to contain and why nothing is shown today.`}
    >
      <FeedbackAndImpact />
    </HandoffPage>
  );
}
