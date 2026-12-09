export interface TimedEffect {
  age: number;
  life: number;
  painted: boolean;
}

const FIRST_FRAME_MAX_AGE_MS = 32;

/**
 * Advances a visual effect's age. Its first frame caps elapsed time at 32 ms
 * so heavy frame stalls never drop a burst before it paints once; every frame
 * after that uses true wall-clock elapsed time so effects never linger on
 * slow software-WebGL frames.
 */
export function advanceEffectAge(effect: TimedEffect, elapsedMs: number): boolean {
  const safeElapsed = Math.max(0, elapsedMs);
  const delta = effect.painted ? safeElapsed : Math.min(FIRST_FRAME_MAX_AGE_MS, safeElapsed);
  effect.age += delta;
  if (effect.age >= effect.life) return false;
  effect.painted = true;
  return true;
}
