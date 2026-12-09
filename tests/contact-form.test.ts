import { describe, test, beforeEach } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import {
  CONTACT_LIMITS,
  buildContactDraft,
  buildContactEmail,
  buildMailtoHref,
  validateContactSubmission,
} from "../lib/contactForm";
import { checkContactRateLimit, resetContactRateLimit } from "../lib/contactRateLimit";
import { POST } from "../app/api/contact/route";

const valid = {
  name: "Priya Raman",
  email: "priya.raman@example.com",
  organisation: "Example Motorsport",
  message: "We are hiring for a telemetry role and would like to talk about your F1 pipeline.",
  website: "",
};

function postRequest(body: unknown, headers: Record<string, string> = {}) {
  return new Request("https://asish-engineering-world.vercel.app/api/contact", {
    method: "POST",
    headers: { "content-type": "application/json", ...headers },
    body: JSON.stringify(body),
  });
}

describe("contact form validation", () => {
  test("accepts a well-formed submission and trims whitespace", () => {
    const result = validateContactSubmission({ ...valid, name: "  Priya Raman  " });
    assert.equal(result.ok, true);
    assert.equal(result.ok && result.value.name, "Priya Raman");
  });

  test("reports each problem field instead of one generic error", () => {
    const result = validateContactSubmission({ name: "P", email: "not-an-email", message: "too short" });
    assert.equal(result.ok, false);
    if (result.ok) return;
    assert.ok(result.errors.name);
    assert.ok(result.errors.email);
    assert.ok(result.errors.message);
  });

  test("enforces the message length ceiling", () => {
    const result = validateContactSubmission({
      ...valid,
      message: "a".repeat(CONTACT_LIMITS.messageMax + 1),
    });
    assert.equal(result.ok, false);
    assert.ok(result.ok === false && result.errors.message);
  });

  test("rejects a submission that fills the honeypot", () => {
    const result = validateContactSubmission({ ...valid, website: "https://spam.example" });
    assert.equal(result.ok, false);
    assert.ok(result.ok === false && result.errors.form);
  });

  test("rejects a non-object body", () => {
    assert.equal(validateContactSubmission("nope").ok, false);
  });
});

describe("contact email and mailto fallback", () => {
  test("notification carries the sender, reply address and message", () => {
    const built = buildContactEmail(
      { name: valid.name, email: valid.email, organisation: valid.organisation, message: valid.message },
      { receivedAt: "2026-12-05T00:00:00.000Z" }
    );
    assert.match(built.subject, /Priya Raman/);
    assert.match(built.text, /priya\.raman@example\.com/);
    assert.match(built.text, /telemetry role/);
    assert.match(built.html, /2026-12-05/);
  });

  test("escapes markup in the HTML body", () => {
    const built = buildContactEmail({
      name: "Test <script>",
      email: valid.email,
      organisation: "",
      message: "<img src=x onerror=alert(1)> is a message long enough to pass",
    });
    assert.ok(!built.html.includes("<img src=x"));
    assert.ok(built.html.includes("&lt;img"));
  });

  test("mailto fallback keeps what the visitor typed", () => {
    const href = buildMailtoHref({
      name: "Priya Raman",
      organisation: "Example Motorsport",
      message: "Can we talk about the telemetry role?",
    });
    assert.ok(href.startsWith("mailto:dreamteamoliver@gmail.com?"));
    assert.ok(href.includes("Priya%20Raman"));
    assert.ok(href.includes("Can%20we%20talk"));
    assert.ok(!href.includes("+"));
  });
});

describe("contact rate limit", () => {
  beforeEach(() => resetContactRateLimit());

  test("allows three attempts then asks the sender to wait", () => {
    assert.equal(checkContactRateLimit("1.2.3.4").allowed, true);
    assert.equal(checkContactRateLimit("1.2.3.4").allowed, true);
    assert.equal(checkContactRateLimit("1.2.3.4").allowed, true);
    const blocked = checkContactRateLimit("1.2.3.4");
    assert.equal(blocked.allowed, false);
    assert.ok(blocked.retryAfterSeconds > 0);
  });

  test("tracks connections independently", () => {
    checkContactRateLimit("5.5.5.5");
    checkContactRateLimit("5.5.5.5");
    checkContactRateLimit("5.5.5.5");
    assert.equal(checkContactRateLimit("6.6.6.6").allowed, true);
  });
});

describe("contact route handler", () => {
  beforeEach(() => {
    resetContactRateLimit();
    delete process.env.RESEND_API_KEY;
  });

  test("rejects invalid input with per-field errors", async () => {
    const response = await POST(postRequest({ name: "A", email: "bad", message: "short" }));
    assert.equal(response.status, 400);
    const body = await response.json();
    assert.equal(body.code, "invalid");
    assert.ok(body.errors.email);
  });

  test("rejects a cross-origin post", async () => {
    const response = await POST(
      postRequest(valid, { origin: "https://evil.example" })
    );
    assert.equal(response.status, 403);
  });

  test("accepts a same-origin post", async () => {
    const response = await POST(
      postRequest(valid, {
        origin: "https://asish-engineering-world.vercel.app",
        host: "asish-engineering-world.vercel.app",
      })
    );
    assert.notEqual(response.status, 403);
  });

  test("without a provider key it says so and returns mailto, email and LinkedIn fallbacks", async () => {
    const response = await POST(postRequest(valid));
    assert.equal(response.status, 503);
    const body = await response.json();
    assert.equal(body.code, "not_configured");
    assert.ok(String(body.fallback).startsWith("mailto:dreamteamoliver@gmail.com?"));
    assert.equal(body.email, "dreamteamoliver@gmail.com");
    assert.equal(body.linkedin, "https://www.linkedin.com/in/asish-oliver-56b454324");
    assert.equal(response.headers.get("cache-control"), "no-store");
  });

  test("buildContactDraft formats subject and clipboard text cleanly", () => {
    const draft = buildContactDraft({
      name: "Priya Raman",
      organisation: "Example Motorsport",
      message: "Telemetry engineer role inquiry.",
    });
    assert.equal(draft.subject, "Portfolio enquiry — Priya Raman");
    assert.match(draft.clipboardText, /Organisation: Example Motorsport/);
    assert.match(draft.clipboardText, /Telemetry engineer role inquiry\./);
  });

  test("contact page checks provider env dynamically and wires direct email and LinkedIn fallbacks", () => {
    const pageSource = fs.readFileSync(path.resolve(process.cwd(), "app/contact/page.tsx"), "utf-8");
    const formSource = fs.readFileSync(path.resolve(process.cwd(), "components/contact/ContactForm.tsx"), "utf-8");
    assert.match(pageSource, /export const dynamic = "force-dynamic"/);
    assert.match(pageSource, /mailConfigured=\{mailConfigured\}/);
    assert.ok(formSource.includes("OPEN IN EMAIL APP"));
    assert.ok(formSource.includes("COPY EMAIL"));
    assert.ok(formSource.includes("MESSAGE ON LINKEDIN"));
  });

  test("rate limits the fourth message from one connection", async () => {
    const headers = { "x-forwarded-for": "9.9.9.9" };
    for (let attempt = 0; attempt < 3; attempt += 1) {
      await POST(postRequest(valid, headers));
    }
    const blocked = await POST(postRequest(valid, headers));
    assert.equal(blocked.status, 429);
  });
});
