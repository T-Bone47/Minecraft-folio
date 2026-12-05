/**
 * Best-effort in-memory rate limit for the contact endpoint.
 *
 * Vercel functions may run several cold instances, so this bounds accidental
 * double-submits and casual abuse per instance; it is not a security control.
 * A determined sender would rotate past it, which is why the form is not the
 * only way to reach this site.
 */
const WINDOW_MS = 10 * 60 * 1000;
const MAX_ATTEMPTS = 3;
const MAX_TRACKED_KEYS = 5_000;

const attempts = new Map<string, number[]>();

export interface RateLimitDecision {
  allowed: boolean;
  retryAfterSeconds: number;
}

export function checkContactRateLimit(key: string, now = Date.now()): RateLimitDecision {
  const recent = (attempts.get(key) ?? []).filter((stamp) => now - stamp < WINDOW_MS);

  if (recent.length >= MAX_ATTEMPTS) {
    const oldest = recent[0];
    attempts.set(key, recent);
    return {
      allowed: false,
      retryAfterSeconds: Math.max(1, Math.ceil((WINDOW_MS - (now - oldest)) / 1000)),
    };
  }

  recent.push(now);
  attempts.set(key, recent);

  if (attempts.size > MAX_TRACKED_KEYS) {
    for (const [tracked, stamps] of attempts) {
      if (stamps.every((stamp) => now - stamp >= WINDOW_MS)) attempts.delete(tracked);
    }
  }

  return { allowed: true, retryAfterSeconds: 0 };
}

/** Test hook so cases do not leak attempts into each other. */
export function resetContactRateLimit(): void {
  attempts.clear();
}
