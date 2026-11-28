import React from "react";
import type { Metadata } from "next";
import { HandoffPage, handoffMetadata } from "@/components/handoff/HandoffPage";
import { TechnicalWalkthrough } from "@/components/handoff/TechnicalWalkthrough";
import { RECORDED_WALKTHROUGH_COUNT, WALKTHROUGHS } from "@/lib/handoff/walkthroughRegistry";

export const metadata: Metadata = handoffMetadata(
  "Technical Walkthroughs — Frontier Handoff",
  "Planned personal technical recordings, their chapters and the questions each must answer. No recording is presented as existing.",
  "/handoff/walkthroughs"
);

export default function WalkthroughsPage() {
  return (
    <HandoffPage
      path="/handoff/walkthroughs"
      badge="MODULE E — PERSONAL TECHNICAL WALKTHROUGHS"
      title="A RECORDING ONLY COUNTS IF IT EXISTS"
      tagline="No synthetic presenter, no cloned voice, no invented debugging story."
      description={`${RECORDED_WALKTHROUGH_COUNT} of ${WALKTHROUGHS.length} planned recordings are published. The rest are plans, and the page says so instead of showing a placeholder video.`}
    >
      <TechnicalWalkthrough />
    </HandoffPage>
  );
}
