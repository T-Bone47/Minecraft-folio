import React from "react";
import type { Metadata } from "next";
import { EngineeringTaskBoard } from "@/components/handoff/EngineeringTaskBoard";
import { HandoffPage, handoffMetadata } from "@/components/handoff/HandoffPage";
import { ENGINEERING_TASKS } from "@/lib/handoff/taskRegistry";

export const metadata: Metadata = handoffMetadata(
  "Engineering Work Order Board — Frontier Handoff",
  "Bounded, actionable engineering tasks with acceptance criteria, scope boundaries and a testing approach.",
  "/handoff/tasks"
);

export default function TasksPage() {
  const proposed = ENGINEERING_TASKS.filter((task) => task.proposedBy === "CANDIDATE_PLAN").length;
  return (
    <HandoffPage
      path="/handoff/tasks"
      badge="MODULE F — ENGINEERING WORK ORDER BOARD"
      title="WORK THAT CAN ACTUALLY BE FINISHED"
      tagline="Specific behaviour, specific evidence, specific boundaries."
      description={`${ENGINEERING_TASKS.length} work orders, ${proposed} proposed by this handover. None is presented as a filed GitHub issue, and no page here can create one.`}
    >
      <EngineeringTaskBoard />
    </HandoffPage>
  );
}
