/**
 * FRONTIER HANDOFF — COLLABORATION CENTRE STATIONS
 *
 * One registry shared by the 3D facility, the station dialog and the tests.
 * A station is only allowed to exist if it opens a real Handoff module, so the
 * building cannot contain a decorative screen that pretends to do work.
 */

export const COLLABORATION_CENTRE_ID = "collaboration";

export type CollaborationStationId =
  | "handoff_hub"
  | "handoff_ownership"
  | "handoff_decisions"
  | "handoff_reviews"
  | "handoff_walkthroughs"
  | "handoff_tasks"
  | "handoff_ask";

export interface CollaborationStation {
  id: CollaborationStationId;
  /** Short physical label on the terminal. */
  label: string;
  sublabel: string;
  /** Handoff route the same content is available at without WebGL. */
  route: string;
  /** Dialog heading used by the HUD. */
  dialogTitle: string;
  /** Position relative to the centre's canonical coordinates. */
  localPosition: [number, number, number];
  /** Screen colour, from the voxel palette. */
  accent: string;
}

export const COLLABORATION_STATIONS: CollaborationStation[] = [
  {
    id: "handoff_hub",
    label: "PROJECT HANDOVER TERMINAL",
    sublabel: "Select a project and join it as an engineer",
    route: "/handoff",
    dialogTitle: "Project handover terminal",
    localPosition: [0, 1.05, 3.1],
    accent: "#f9cf59",
  },
  {
    id: "handoff_ownership",
    label: "OWNERSHIP ARCHIVE",
    sublabel: "Withheld contribution records and their reasons",
    route: "/handoff/ownership",
    dialogTitle: "Engineering ownership archive",
    localPosition: [-4.4, 1.35, -2.7],
    accent: "#ef4444",
  },
  {
    id: "handoff_decisions",
    label: "DECISION COURT",
    sublabel: "Alternatives, trade-offs and reopening conditions",
    route: "/handoff/decisions",
    dialogTitle: "Engineering Decision Court",
    localPosition: [-3.1, 1.35, 0.4],
    accent: "#22d3ee",
  },
  {
    id: "handoff_reviews",
    label: "CODE REVIEW WORKBENCH",
    sublabel: "Before, after, reasoning and the pinning test",
    route: "/handoff/reviews",
    dialogTitle: "Code review workbench",
    localPosition: [-0.6, 1.05, 0.4],
    accent: "#34d399",
  },
  {
    id: "handoff_walkthroughs",
    label: "WALKTHROUGH LIBRARY",
    sublabel: "Planned personal recordings — none exist yet",
    route: "/handoff/walkthroughs",
    dialogTitle: "Technical walkthrough library",
    localPosition: [2.0, 1.35, 0.4],
    accent: "#a78bfa",
  },
  {
    id: "handoff_tasks",
    label: "WORK ORDER BOARD",
    sublabel: "Bounded tasks with acceptance criteria",
    route: "/handoff/tasks",
    dialogTitle: "Engineering work order board",
    localPosition: [4.4, 1.35, -2.7],
    accent: "#fb923c",
  },
  {
    id: "handoff_ask",
    label: "TECHNICAL DISCUSSION DESK",
    sublabel: "Prepare a question — nothing is sent automatically",
    route: "/handoff",
    dialogTitle: "Technical discussion desk",
    localPosition: [1.9, 1.05, -3.0],
    accent: "#60a5fa",
  },
];

const STATION_BY_ID = new Map(COLLABORATION_STATIONS.map((station) => [station.id, station]));

export function getCollaborationStation(id: string): CollaborationStation | null {
  return STATION_BY_ID.get(id as CollaborationStationId) ?? null;
}

export const HANDOFF_STATION_IDS = COLLABORATION_STATIONS.map((station) => station.id);

/** HUD dialogs the collaboration centre is allowed to open. */
export const HANDOFF_STATION_TITLES: Record<string, string> = Object.fromEntries(
  COLLABORATION_STATIONS.map((station) => [station.id, station.dialogTitle])
);

export function isHandoffStation(id: string): boolean {
  return id.startsWith("handoff_");
}
