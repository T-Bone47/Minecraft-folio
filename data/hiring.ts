import { education } from "@/data/experience";

/**
 * The logistics a recruiter checks before reading any code.
 *
 * Values marked `null` are facts only the candidate can supply. They are left
 * out of the page rather than guessed: this project does not publish unverified
 * claims about work authorization, notice periods, relocation or pay. Fill one
 * in here and it appears on /recruiter on the next build.
 */
export interface HiringFact {
  label: string;
  value: string;
}

const facts: ReadonlyArray<readonly [string, string | null]> = [
  ["Availability", "Open to full-time roles"],
  ["Based in", "Trichy, Tamil Nadu, India"],
  ["Time zone", "IST (UTC+05:30)"],
  ["Programme", education.program],
  ["Institution", education.institution],
  ["Work authorization", null],
  ["Notice period", null],
  ["Relocation / on-site", null],
  ["Earliest start", null],
];

export const hiringFacts: HiringFact[] = facts
  .filter(([, value]) => value !== null)
  .map(([label, value]) => ({ label, value: value as string }));
