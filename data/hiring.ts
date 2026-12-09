import { education } from "@/data/experience";

/**
 * The logistics a recruiter checks before reading any code.
 *
 * Every value here aligns with the candidate-supplied resumes in
 * `data/roleResumes.ts`. A `null` entry is omitted from the page rather than
 * guessed: this project does not publish unverified claims about work
 * authorization, notice periods, relocation or pay.
 */
export interface HiringFact {
  label: string;
  value: string;
}

const facts: ReadonlyArray<readonly [string, string | null]> = [
  ["Availability", "Open to AI/ML & SWE internships"],
  ["Based in", "Trichy, Tamil Nadu, India"],
  ["Time zone", "IST (UTC+05:30)"],
  ["Programme", education.program],
  ["Institution", education.institution],
  ["Expected graduation", education.period ?? "Expected 2029"],
  [
    "Work authorization",
    "Indian citizen — authorised to work in India; visa sponsorship required elsewhere",
  ],
  ["Notice period", "None — available immediately"],
  ["Open to", "Relocation within India"],
  ["Earliest start", "Immediately"],
];

export const hiringFacts: HiringFact[] = facts
  .filter(([, value]) => value !== null)
  .map(([label, value]) => ({ label, value: value as string }));
