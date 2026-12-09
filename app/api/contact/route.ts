import { NextResponse } from "next/server";
import { siteIdentity } from "@/data/site";
import {
  buildContactEmail,
  buildMailtoHref,
  validateContactSubmission,
  type ContactSubmission,
} from "@/lib/contactForm";
import { checkContactRateLimit } from "@/lib/contactRateLimit";

export const runtime = "nodejs";
export const dynamic = "force-dynamic";

const RESEND_ENDPOINT = "https://api.resend.com/emails";

function json(body: unknown, status: number) {
  return NextResponse.json(body, {
    status,
    headers: { "cache-control": "no-store" },
  });
}

/** Rejects cross-site posts so the endpoint cannot be used as an open relay. */
function isSameOrigin(request: Request): boolean {
  const origin = request.headers.get("origin");
  if (!origin) return true; // same-origin fetches and server-side calls omit it
  try {
    const host = request.headers.get("host");
    if (!host) return false;
    const originHost = new URL(origin).host;
    const forwardedHost = request.headers.get("x-forwarded-host")?.split(",")[0]?.trim();
    return originHost === host || (Boolean(forwardedHost) && originHost === forwardedHost);
  } catch {
    return false;
  }
}

export async function POST(request: Request) {
  if (!isSameOrigin(request)) {
    return json({ code: "forbidden", message: "Cross-origin submissions are not accepted." }, 403);
  }

  const forwardedFor = request.headers.get("x-forwarded-for")?.split(",")[0]?.trim();
  const clientKey = forwardedFor || request.headers.get("x-real-ip") || "unknown";
  const limit = checkContactRateLimit(clientKey);
  if (!limit.allowed) {
    return json(
      {
        code: "rate_limited",
        message: "Too many messages from this connection. Please try again shortly.",
        retryAfterSeconds: limit.retryAfterSeconds,
      },
      429
    );
  }

  let payload: unknown;
  try {
    payload = await request.json();
  } catch {
    return json({ code: "invalid", errors: { form: "Expected a JSON body." } }, 400);
  }

  const validation = validateContactSubmission(payload);
  if (!validation.ok) {
    return json({ code: "invalid", errors: validation.errors }, 400);
  }

  const submission: ContactSubmission = validation.value;
  const apiKey = process.env.RESEND_API_KEY?.trim();

  if (!apiKey) {
    // No provider configured yet: hand the visitor direct email and LinkedIn
    // fallbacks instead of pretending the message was delivered.
    return json(
      {
        code: "not_configured",
        message: "Direct web-form delivery is not configured on this deployment. Reach out via email or LinkedIn instead.",
        fallback: buildMailtoHref(submission),
        email: siteIdentity.social.email,
        linkedin: siteIdentity.social.linkedin,
      },
      503
    );
  }

  const { subject, text, html } = buildContactEmail(submission, {
    receivedAt: new Date().toISOString(),
  });

  try {
    const response = await fetch(RESEND_ENDPOINT, {
      method: "POST",
      headers: {
        authorization: `Bearer ${apiKey}`,
        "content-type": "application/json",
      },
      body: JSON.stringify({
        from: process.env.CONTACT_FROM_EMAIL || "Portfolio Contact <onboarding@resend.dev>",
        to: [process.env.CONTACT_TO_EMAIL || siteIdentity.social.email],
        reply_to: submission.email,
        subject,
        text,
        html,
      }),
    });

    if (!response.ok) {
      const detail = await response.text();
      console.error("contact form: provider rejected the message", response.status, detail.slice(0, 300));
      return json(
        {
          code: "send_failed",
          message: "The mail provider rejected the message.",
          fallback: buildMailtoHref(submission),
          email: siteIdentity.social.email,
          linkedin: siteIdentity.social.linkedin,
        },
        502
      );
    }

    const result = (await response.json().catch(() => ({}))) as { id?: string };
    return json({ ok: true, id: result.id ?? null }, 200);
  } catch (error) {
    console.error("contact form: provider request failed", error instanceof Error ? error.message : error);
    return json(
      {
        code: "send_failed",
        message: "The mail provider could not be reached.",
        fallback: buildMailtoHref(submission),
        email: siteIdentity.social.email,
        linkedin: siteIdentity.social.linkedin,
      },
      502
    );
  }
}
