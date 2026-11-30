import React from "react";
import type { Metadata } from "next";
import { DecisionCourt } from "@/components/handoff/DecisionCourt";
import { HandoffPage, handoffMetadata } from "@/components/handoff/HandoffPage";
import { DECISION_RECORDS } from "@/lib/handoff/decisionRegistry";

export const metadata: Metadata = handoffMetadata(
  "Engineering Decision Court — Frontier Handoff",
  "Engineering decisions with their constraints, rejected alternatives, observed consequences and reconsideration conditions.",
  "/handoff/decisions"
);

export default function DecisionsPage() {
  return (
    <HandoffPage
      path="/handoff/decisions"
      badge="MODULE C — ENGINEERING DECISION COURT"
      title="EVERY IMPORTANT DECISION HAS A REASON"
      tagline="Inspect the alternatives, then decide whether the choice survives scrutiny."
      description={`${DECISION_RECORDS.length} decisions are in session. Each one labels its rationale as quoted from committed documentation or as retrospective analysis, because neither is the same as a recorded design meeting.`}
    >
      <DecisionCourt />
    </HandoffPage>
  );
}
