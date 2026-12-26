"use client";

import React from "react";
import { HandoffHub } from "./HandoffHub";
import { OwnershipLedger } from "./OwnershipLedger";
import { DecisionCourt } from "./DecisionCourt";
import { CodeReviewWorkbench } from "./CodeReviewWorkbench";
import { TechnicalWalkthrough } from "./TechnicalWalkthrough";
import { EngineeringTaskBoard } from "./EngineeringTaskBoard";
import { AskTheEngineer } from "./AskTheEngineer";

/**
 * Maps a collaboration-centre station to the module it opens. Loaded lazily by
 * the HUD so the 3D world bundle does not carry the whole Handoff interface.
 */
export function HandoffStationContent({ stationId }: { stationId: string }) {
  switch (stationId) {
    case "handoff_hub":
      return <HandoffHub />;
    case "handoff_ownership":
      return <OwnershipLedger />;
    case "handoff_decisions":
      return <DecisionCourt />;
    case "handoff_reviews":
      return <CodeReviewWorkbench />;
    case "handoff_walkthroughs":
      return <TechnicalWalkthrough />;
    case "handoff_tasks":
      return <EngineeringTaskBoard />;
    case "handoff_ask":
      return <AskTheEngineer />;
    default:
      return null;
  }
}
