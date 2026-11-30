import React from "react";
import type { Metadata } from "next";
import { HandoffPage, handoffMetadata } from "@/components/handoff/HandoffPage";
import { OwnershipLedger } from "@/components/handoff/OwnershipLedger";
import { summariseOwnership } from "@/lib/handoff/ownershipRegistry";

export const metadata: Metadata = handoffMetadata(
  "Engineering Ownership Ledger — Frontier Handoff",
  "Which contributions can be attributed, which are withheld, and why a commit is not proof of authorship.",
  "/handoff/ownership"
);

export default function OwnershipPage() {
  const summary = summariseOwnership();
  return (
    <HandoffPage
      path="/handoff/ownership"
      badge="MODULE A — ENGINEERING OWNERSHIP LEDGER"
      title="OWNERSHIP, NOT ATTRIBUTION THEATRE"
      tagline="A commit proves a change happened. It does not prove who decided it."
      description={`${summary.published} claims are published and ${summary.withheld} are withheld pending a candidate statement. The withheld records are still shown, with their revision-pinned evidence, so absence of a claim is visible rather than disguised as evidence.`}
    >
      <OwnershipLedger />
    </HandoffPage>
  );
}
