/**
 * FRONTIER HANDOFF — ENGINEERING IMPACT AND FEEDBACK
 *
 * This registry is intentionally empty. No external tester has reviewed this
 * portfolio, so there is no feedback to publish. Inventing a testimonial would
 * be the single fastest way to destroy the credibility of every other claim
 * here, so the UI renders an explicit "none recorded" state instead.
 */

import { evaluateFeedbackPublication } from "./publicationPolicy";
import type { FeedbackRecord } from "./types";

export const FEEDBACK_RECORDS: FeedbackRecord[] = [];

export const FEEDBACK_STATUS = {
  externalTesters: 0,
  publishedRecords: 0,
  onboardingStudies: 0,
  detail:
    "No external feedback, tester session or onboarding study has been completed. Nothing is displayed because nothing exists.",
} as const;

export function getPublishedFeedback(): FeedbackRecord[] {
  return FEEDBACK_RECORDS.filter((record) => evaluateFeedbackPublication(record).publishable);
}

export const FEEDBACK_CONSENT_REQUIREMENTS = [
  "Written consent from the person who gave the feedback, naming what may be published.",
  "Anonymisation of employer, role and any identifying project detail unless explicitly permitted.",
  "The candidate's actual response, not a reconstructed one.",
  "A link to the change made in response, or an explicit statement that no change was made.",
] as const;
