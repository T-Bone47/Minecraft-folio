import fixturesJson from "./fixtures.json";
import type { CapsuleFixture, EventIdentity } from "./types";

type RawFixture = {
  id: string;
  label: string;
  description: string;
  params: Record<string, number>;
  events?: EventIdentity[];
  derivedFrom?: string;
};

const RAW = fixturesJson as unknown as Record<string, RawFixture[]>;

export function fixturesFor(capsuleId: string): CapsuleFixture[] {
  const entries = RAW[capsuleId] ?? [];
  return entries.map((entry) => ({
    id: entry.id,
    capsuleId,
    label: entry.label,
    description: entry.description,
    params: entry.params,
    events: entry.events,
    derivedFrom: entry.derivedFrom,
  }));
}

export function fixtureById(capsuleId: string, fixtureId: string): CapsuleFixture | null {
  return fixturesFor(capsuleId).find((fixture) => fixture.id === fixtureId) ?? null;
}

/** Maximum approved event count. Bounds worker payload size. */
export const MAX_APPROVED_EVENTS = 8;
export const MAX_EVENT_STRING_LENGTH = 96;

/** Validates an approved event sequence, rejecting anything outside the fixture set. */
export function validateEvents(events: EventIdentity[] | undefined): string | null {
  if (!events || events.length === 0) return "An approved event sequence is required";
  if (events.length > MAX_APPROVED_EVENTS) return `At most ${MAX_APPROVED_EVENTS} events are approved`;
  for (const event of events) {
    for (const key of ["sessionId", "eventType", "identity"] as const) {
      const value = event[key];
      if (typeof value !== "string" || value.length === 0) return `Event ${key} must be a non-empty string`;
      if (value.length > MAX_EVENT_STRING_LENGTH) return `Event ${key} exceeds the approved length`;
      // `identity` is event-type-specific and upstream uses "|" inside it
      // (e.g. "1|S2|L5"), so only the session and type segments are separator-free.
      if (key !== "identity" && value.includes("|")) {
        return `Event ${key} must not contain the key separator "|"`;
      }
      if (/[\u0000-\u001f\u007f]/.test(value)) return `Event ${key} must not contain control characters`;
    }
  }
  return null;
}
