import React from "react";
import type { Metadata } from "next";
import { HandoffHub } from "@/components/handoff/HandoffHub";
import { HandoffPage, handoffMetadata } from "@/components/handoff/HandoffPage";

export const metadata: Metadata = handoffMetadata(
  "Frontier Handoff — Work With Me Before You Hire Me",
  "Developer handovers for RaceMind AI, Sentinel AI and EA FC Intelligence, an engineering ownership ledger, a decision court, a code-review laboratory and bounded work orders.",
  "/handoff"
);

export default function HandoffIndexPage() {
  return (
    <HandoffPage
      path="/handoff"
      badge="FRONTIER HANDOFF — ENGINEERING OWNERSHIP EXPERIENCE"
      title="WORK WITH ME BEFORE YOU HIRE ME"
      tagline="A repository shows what exists. A handover shows how it is maintained."
      description="Three real projects, pinned to audited commits, documented so another engineer can find the entry points, run the tests and pick up a bounded task. Personal ownership claims are withheld until the candidate writes and approves them — the ledger explains exactly what is missing rather than filling the gap with a story."
    >
      <HandoffHub />
    </HandoffPage>
  );
}
