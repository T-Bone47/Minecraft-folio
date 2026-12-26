import { facilities } from "@/data/facilities";
import { projects } from "@/data/projects";

/**
 * Authoritative counts for every user-facing claim on the site.
 *
 * Copy must read from here instead of typing a number, so adding a facility or
 * a canonical system cannot leave stale counts behind. `tests/copy-counts.test.ts`
 * fails when a literal count in copy disagrees with these values.
 */
export const siteCounts = {
  facilities: facilities.length,
  systems: projects.length,
} as const;

const NUMBER_WORDS = [
  "zero",
  "one",
  "two",
  "three",
  "four",
  "five",
  "six",
  "seven",
  "eight",
  "nine",
  "ten",
] as const;

/** Renders a count as a word ("seven") for copy that reads as prose. */
export function countWord(value: number, capitalize = false): string {
  const word = NUMBER_WORDS[value] ?? String(value);
  return capitalize ? word.charAt(0).toUpperCase() + word.slice(1) : word;
}
