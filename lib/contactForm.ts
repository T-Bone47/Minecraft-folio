import { siteIdentity } from "@/data/site";

/**
 * Contact form rules, shared by the browser form and the route handler so the
 * two cannot disagree about what a valid message is.
 *
 * Nothing here touches the network or the filesystem: it is pure so the route,
 * the form and the tests all call the same code.
 */
export interface ContactSubmission {
  name: string;
  email: string;
  organisation: string;
  message: string;
}

export type ContactField = keyof ContactSubmission;
export type ContactErrors = Partial<Record<ContactField | "form", string>>;

export type ContactValidation =
  | { ok: true; value: ContactSubmission }
  | { ok: false; errors: ContactErrors };

export const CONTACT_LIMITS = {
  nameMin: 2,
  nameMax: 80,
  emailMax: 200,
  organisationMax: 120,
  messageMin: 20,
  messageMax: 4000,
} as const;

const EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[A-Za-z]{2,}$/;

function text(value: unknown): string {
  return typeof value === "string" ? value : "";
}

/** Removes control characters but keeps newlines, which messages legitimately use. */
function clean(value: string): string {
  return value.replace(/[\u0000-\u0009\u000B-\u001F\u007F]/g, "").trim();
}

export function validateContactSubmission(raw: unknown): ContactValidation {
  if (typeof raw !== "object" || raw === null) {
    return { ok: false, errors: { form: "Send the form as a JSON object." } };
  }

  const input = raw as Record<string, unknown>;
  const errors: ContactErrors = {};

  // Honeypot: a field hidden from people, filled only by bots.
  if (text(input.website).trim() !== "") {
    return { ok: false, errors: { form: "Submission rejected." } };
  }

  const name = clean(text(input.name));
  const email = clean(text(input.email));
  const organisation = clean(text(input.organisation));
  const message = clean(text(input.message));

  if (name.length < CONTACT_LIMITS.nameMin) {
    errors.name = "Please give a name of at least 2 characters.";
  } else if (name.length > CONTACT_LIMITS.nameMax) {
    errors.name = `Keep the name under ${CONTACT_LIMITS.nameMax} characters.`;
  }

  if (!EMAIL_PATTERN.test(email)) {
    errors.email = "That does not look like an email address.";
  } else if (email.length > CONTACT_LIMITS.emailMax) {
    errors.email = `Keep the email under ${CONTACT_LIMITS.emailMax} characters.`;
  }

  if (organisation.length > CONTACT_LIMITS.organisationMax) {
    errors.organisation = `Keep the organisation under ${CONTACT_LIMITS.organisationMax} characters.`;
  }

  if (message.length < CONTACT_LIMITS.messageMin) {
    errors.message = `Please write at least ${CONTACT_LIMITS.messageMin} characters.`;
  } else if (message.length > CONTACT_LIMITS.messageMax) {
    errors.message = `Keep the message under ${CONTACT_LIMITS.messageMax} characters.`;
  }

  if (Object.keys(errors).length > 0) {
    return { ok: false, errors };
  }

  return { ok: true, value: { name, email, organisation, message } };
}

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

export interface ContactEmail {
  subject: string;
  text: string;
  html: string;
}

/** Builds the notification that lands in the owner's inbox. */
export function buildContactEmail(
  submission: ContactSubmission,
  context: { receivedAt?: string } = {}
): ContactEmail {
  const who = submission.organisation
    ? `${submission.name} (${submission.organisation})`
    : submission.name;
  const subject = `Portfolio enquiry — ${who}`.slice(0, 150);

  const text = [
    `Name: ${submission.name}`,
    `Email: ${submission.email}`,
    submission.organisation ? `Organisation: ${submission.organisation}` : null,
    context.receivedAt ? `Received: ${context.receivedAt}` : null,
    "",
    submission.message,
    "",
    "— Sent from the portfolio contact form. Reply directly to this address to answer.",
  ]
    .filter((line) => line !== null)
    .join("\n");

  const html = [
    `<p><strong>Name:</strong> ${escapeHtml(submission.name)}</p>`,
    `<p><strong>Email:</strong> ${escapeHtml(submission.email)}</p>`,
    submission.organisation
      ? `<p><strong>Organisation:</strong> ${escapeHtml(submission.organisation)}</p>`
      : "",
    context.receivedAt ? `<p><strong>Received:</strong> ${escapeHtml(context.receivedAt)}</p>` : "",
    `<hr />`,
    `<p style="white-space:pre-wrap">${escapeHtml(submission.message)}</p>`,
    `<hr />`,
    `<p style="color:#666">Sent from the portfolio contact form. Reply directly to this address to answer.</p>`,
  ]
    .filter(Boolean)
    .join("\n");

  return { subject, text, html };
}

/**
 * Formats a clean subject and body draft from partial form input, shared by
 * both the pre-filled mailto link and clipboard draft copy.
 */
export function buildContactDraft(partial: Partial<ContactSubmission> = {}): {
  subject: string;
  body: string;
  clipboardText: string;
} {
  const name = partial.name?.trim();
  const subject = name ? `Portfolio enquiry — ${name}` : "Portfolio enquiry";
  const body = [
    partial.organisation?.trim() ? `Organisation: ${partial.organisation.trim()}` : null,
    partial.message?.trim() || null,
  ]
    .filter((line) => line !== null)
    .join("\n\n");

  const clipboardText = body ? `${subject}\n\n${body}` : subject;
  return { subject, body, clipboardText };
}

/**
 * The fallback when no provider key is configured or sending fails: a mailto
 * link that already carries whatever the visitor typed, so their message is
 * never lost to a broken backend.
 */
export function buildMailtoHref(partial: Partial<ContactSubmission> = {}): string {
  const { subject, body } = buildContactDraft(partial);
  const params = new URLSearchParams({ subject });
  if (body) params.set("body", body);

  return `mailto:${siteIdentity.social.email}?${params.toString().replace(/\+/g, "%20")}`;
}
