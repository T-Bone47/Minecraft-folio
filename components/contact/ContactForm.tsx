"use client";

import React, { useState } from "react";
import {
  AlertTriangle,
  ArrowRight,
  Check,
  CheckCircle2,
  Copy,
  ExternalLink,
  Linkedin,
  Loader2,
  Mail,
  Send,
} from "lucide-react";
import { siteIdentity } from "@/data/site";
import {
  CONTACT_LIMITS,
  buildContactDraft,
  buildMailtoHref,
  validateContactSubmission,
  type ContactErrors,
} from "@/lib/contactForm";

type Status = "idle" | "sending" | "sent" | "unsent";

export interface ContactFormProps {
  /** Whether server-side mail delivery (RESEND_API_KEY) is configured. */
  mailConfigured?: boolean;
}

const EMPTY_FIELDS = {
  name: "",
  email: "",
  organisation: "",
  message: "",
  website: "",
};

interface DirectFallbackActionsProps {
  mailtoHref: string;
  draftText?: string;
  hasDraft?: boolean;
  emailAddress?: string;
  linkedinUrl?: string;
}

/**
 * Copies text via the async Clipboard API and falls back to an off-screen
 * textarea selection when clipboard permissions reject (e.g. restricted frames
 * or strict browser policies).
 */
async function copyWithFallback(text: string): Promise<boolean> {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch {
    // Fall through to legacy selection copy.
  }

  try {
    const area = document.createElement("textarea");
    area.value = text;
    area.setAttribute("readonly", "");
    area.style.position = "fixed";
    area.style.opacity = "0";
    area.style.pointerEvents = "none";
    document.body.appendChild(area);
    area.select();
    const ok = document.execCommand("copy");
    area.remove();
    return ok;
  } catch {
    return false;
  }
}

/** Shared direct email, clipboard, and LinkedIn fallback controls. */
function DirectFallbackActions({
  mailtoHref,
  draftText,
  hasDraft = false,
  emailAddress = siteIdentity.social.email,
  linkedinUrl = siteIdentity.social.linkedin,
}: DirectFallbackActionsProps) {
  const [copiedTarget, setCopiedTarget] = useState<"email" | "draft" | null>(null);
  const [manualCopyValue, setManualCopyValue] = useState<string | null>(null);

  async function copyText(text: string, target: "email" | "draft") {
    const ok = await copyWithFallback(text);
    if (ok) {
      setManualCopyValue(null);
      setCopiedTarget(target);
      setTimeout(() => setCopiedTarget((prev) => (prev === target ? null : prev)), 2200);
      return;
    }
    setCopiedTarget(null);
    setManualCopyValue(text);
  }

  return (
    <div className="space-y-2.5">
      <div className="flex flex-wrap items-center gap-2.5">
        <a
          href={mailtoHref}
          className="mc-btn-emerald inline-flex items-center gap-2 px-3.5 py-2 text-[10px] font-pixel"
        >
          <Mail className="w-3.5 h-3.5" />
          <span>OPEN IN EMAIL APP</span>
          <ArrowRight className="w-3 h-3" />
        </a>

        <button
          type="button"
          onClick={() => copyText(emailAddress, "email")}
          className="mc-btn-stone inline-flex items-center gap-2 px-3.5 py-2 text-[10px] font-pixel"
        >
          {copiedTarget === "email" ? (
            <>
              <Check className="w-3.5 h-3.5 text-emerald-400" />
              <span>EMAIL COPIED</span>
            </>
          ) : (
            <>
              <Copy className="w-3.5 h-3.5" />
              <span>COPY EMAIL</span>
            </>
          )}
        </button>

        <a
          href={linkedinUrl}
          target="_blank"
          rel="noopener noreferrer"
          className="mc-btn-stone inline-flex items-center gap-2 px-3.5 py-2 text-[10px] font-pixel !border-cyan-700 text-cyan-200"
        >
          <Linkedin className="w-3.5 h-3.5 text-cyan-400" />
          <span>MESSAGE ON LINKEDIN</span>
          <ExternalLink className="w-3 h-3" />
        </a>

        {hasDraft && draftText && (
          <button
            type="button"
            onClick={() => copyText(draftText, "draft")}
            className="mc-btn-stone inline-flex items-center gap-2 px-3.5 py-2 text-[10px] font-pixel"
          >
            {copiedTarget === "draft" ? (
              <>
                <Check className="w-3.5 h-3.5 text-emerald-400" />
                <span>DRAFT COPIED</span>
              </>
            ) : (
              <>
                <Copy className="w-3.5 h-3.5" />
                <span>COPY NOTE</span>
              </>
            )}
          </button>
        )}
      </div>

      {manualCopyValue && (
        <div className="mc-slot-box p-2.5 text-[11px] text-zinc-300 space-y-1">
          <span className="text-[10px] text-zinc-400 block">
            Clipboard access is blocked here — press Ctrl+C / Cmd+C to copy:
          </span>
          <input
            type="text"
            readOnly
            value={manualCopyValue}
            onFocus={(e) => e.currentTarget.select()}
            className="w-full bg-[#09090b] border border-zinc-700 px-2 py-1 text-xs text-emerald-300 font-mono select-all"
          />
        </div>
      )}
    </div>
  );
}

/**
 * Contact panel. When server-side mail delivery is unconfigured, presents a
 * direct email and LinkedIn handoff composer with no failed POST or error state.
 * When configured, submits to /api/contact and keeps the same fallbacks ready
 * if delivery fails at runtime.
 */
export function ContactForm({ mailConfigured = true }: ContactFormProps) {
  const [fields, setFields] = useState(EMPTY_FIELDS);
  const [errors, setErrors] = useState<ContactErrors>({});
  const [status, setStatus] = useState<Status>("idle");
  const [notice, setNotice] = useState<string | null>(null);
  const [fallback, setFallback] = useState<string | null>(null);
  const [fallbackChannels, setFallbackChannels] = useState<{ email?: string; linkedin?: string }>({});

  const update = (key: keyof typeof EMPTY_FIELDS) => (
    event: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>
  ) => setFields((previous) => ({ ...previous, [key]: event.target.value }));

  async function handleSubmit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setNotice(null);
    setFallback(null);
    setFallbackChannels({});

    const validation = validateContactSubmission(fields);
    if (!validation.ok) {
      setErrors(validation.errors);
      setStatus("idle");
      return;
    }

    setErrors({});
    setStatus("sending");

    try {
      const response = await fetch("/api/contact", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(fields),
      });
      const data = (await response.json().catch(() => ({}))) as {
        ok?: boolean;
        errors?: ContactErrors;
        message?: string;
        fallback?: string;
        email?: string;
        linkedin?: string;
      };

      if (response.ok && data.ok) {
        setStatus("sent");
        setFields(EMPTY_FIELDS);
        return;
      }

      if (response.status === 400 && data.errors) {
        setErrors(data.errors);
        setStatus("idle");
        return;
      }

      setStatus("unsent");
      setNotice(data.message ?? "Web-form delivery is unavailable right now.");
      setFallback(data.fallback ?? buildMailtoHref(fields));
      setFallbackChannels({ email: data.email, linkedin: data.linkedin });
    } catch {
      setStatus("unsent");
      setNotice("The web form could not reach the server.");
      setFallback(buildMailtoHref(fields));
    }
  }

  const fieldClass =
    "w-full bg-[#101115] border-2 border-[#262A31] focus:border-[#ff8000] outline-none px-3 py-2 text-xs text-white font-mono";

  const draft = buildContactDraft(fields);
  const hasDraft = Boolean(fields.name.trim() || fields.organisation.trim() || fields.message.trim());

  if (!mailConfigured) {
    return (
      <section aria-label="Direct contact channels" className="mc-gui-box p-6 sm:p-8 space-y-5 font-mono">
        <div className="flex flex-wrap items-center justify-between gap-2 border-b-2 border-[#121214] pb-3">
          <div className="flex items-center gap-2">
            <Mail className="w-4 h-4 text-emerald-400" />
            <h2 className="font-pixel text-xs sm:text-sm text-white mc-text-shadow uppercase">
              DIRECT EMAIL &amp; LINKEDIN REACH-OUT
            </h2>
          </div>
          <span className="font-pixel text-[9px] text-cyan-300 bg-cyan-950/70 px-2 py-0.5 border border-cyan-800 uppercase">
            DIRECT CHANNELS
          </span>
        </div>

        <div className="mc-slot-box p-3.5 border-cyan-800/80 space-y-1.5">
          <p className="text-xs text-cyan-100 leading-relaxed">
            Reach out directly via <strong className="text-white">{siteIdentity.social.email}</strong> or{" "}
            <strong className="text-white">LinkedIn</strong>—web-form relay is intentionally off on this deployment so no message can fail or get lost.
          </p>
          <p className="text-[11px] text-zinc-400">
            Optional: draft your note below to pre-fill your email client or copy it straight into LinkedIn.
          </p>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <label className="space-y-1 block">
            <span className="font-pixel text-[9px] text-zinc-400 uppercase block">Your name (optional)</span>
            <input
              type="text"
              name="name"
              value={fields.name}
              onChange={update("name")}
              autoComplete="name"
              maxLength={CONTACT_LIMITS.nameMax}
              className={fieldClass}
              placeholder="Priya Raman"
            />
          </label>

          <label className="space-y-1 block">
            <span className="font-pixel text-[9px] text-zinc-400 uppercase block">Company / team (optional)</span>
            <input
              type="text"
              name="organisation"
              value={fields.organisation}
              onChange={update("organisation")}
              autoComplete="organization"
              maxLength={CONTACT_LIMITS.organisationMax}
              className={fieldClass}
              placeholder="Team, school or organisation"
            />
          </label>
        </div>

        <label className="space-y-1 block">
          <span className="font-pixel text-[9px] text-zinc-400 uppercase block">Quick note (optional)</span>
          <textarea
            name="message"
            value={fields.message}
            onChange={update("message")}
            rows={4}
            maxLength={CONTACT_LIMITS.messageMax}
            className={`${fieldClass} resize-y`}
            placeholder="Role, team, or question — pre-fills your email or copies for LinkedIn"
          />
        </label>

        <DirectFallbackActions
          mailtoHref={buildMailtoHref(fields)}
          draftText={draft.clipboardText}
          hasDraft={hasDraft}
        />

        <p className="text-[10px] text-zinc-500 leading-relaxed">
          Direct inbox: {siteIdentity.social.email} · Typical response within 24 hours.
        </p>
      </section>
    );
  }

  if (status === "sent") {
    return (
      <div role="status" aria-live="polite" className="mc-gui-box p-6 sm:p-8 space-y-4 font-mono !border-emerald-500">
        <div className="flex items-center gap-2 font-pixel text-sm text-emerald-300 mc-text-shadow uppercase">
          <CheckCircle2 className="w-4 h-4" />
          <span>Transmission received</span>
        </div>
        <p className="text-xs text-zinc-300 leading-relaxed">
          Your message is in my inbox. I reply to engineering enquiries within 24 hours; if you asked
          something that needs a longer answer, expect a short acknowledgement first.
        </p>
        <button
          type="button"
          onClick={() => setStatus("idle")}
          className="mc-btn-stone px-3 py-2 text-[10px] font-pixel"
        >
          SEND ANOTHER
        </button>
      </div>
    );
  }

  return (
    <form onSubmit={handleSubmit} noValidate className="mc-gui-box p-6 sm:p-8 space-y-4 font-mono">
      <div className="flex flex-wrap items-center justify-between gap-2 border-b-2 border-[#121214] pb-3">
        <div className="flex items-center gap-2">
          <Send className="w-4 h-4 text-[#ff8000]" />
          <h2 className="font-pixel text-xs sm:text-sm text-white mc-text-shadow uppercase">
            SEND A MESSAGE DIRECTLY
          </h2>
        </div>
        <span className="font-pixel text-[9px] text-zinc-500 uppercase">
          no account needed
        </span>
      </div>

      <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
        <label className="space-y-1 block">
          <span className="font-pixel text-[9px] text-zinc-400 uppercase block">Name *</span>
          <input
            type="text"
            name="name"
            value={fields.name}
            onChange={update("name")}
            autoComplete="name"
            maxLength={CONTACT_LIMITS.nameMax}
            aria-invalid={Boolean(errors.name)}
            aria-describedby={errors.name ? "contact-error-name" : undefined}
            className={fieldClass}
            placeholder="Who is writing"
          />
          {errors.name && <span id="contact-error-name" className="text-[10px] text-red-400 block">{errors.name}</span>}
        </label>

        <label className="space-y-1 block">
          <span className="font-pixel text-[9px] text-zinc-400 uppercase block">Email *</span>
          <input
            type="email"
            name="email"
            value={fields.email}
            onChange={update("email")}
            autoComplete="email"
            maxLength={CONTACT_LIMITS.emailMax}
            aria-invalid={Boolean(errors.email)}
            aria-describedby={errors.email ? "contact-error-email" : undefined}
            className={fieldClass}
            placeholder="you@company.com"
          />
          {errors.email && <span id="contact-error-email" className="text-[10px] text-red-400 block">{errors.email}</span>}
        </label>
      </div>

      <label className="space-y-1 block">
        <span className="font-pixel text-[9px] text-zinc-400 uppercase block">
          Company / team (optional)
        </span>
        <input
          type="text"
          name="organisation"
          value={fields.organisation}
          onChange={update("organisation")}
          autoComplete="organization"
          maxLength={CONTACT_LIMITS.organisationMax}
          className={fieldClass}
          placeholder="Team, school or organisation"
        />
        {errors.organisation && (
          <span className="text-[10px] text-red-400 block">{errors.organisation}</span>
        )}
      </label>

      <label className="space-y-1 block">
        <span className="font-pixel text-[9px] text-zinc-400 uppercase block">Message *</span>
        <textarea
          name="message"
          value={fields.message}
          onChange={update("message")}
          rows={5}
          maxLength={CONTACT_LIMITS.messageMax}
          aria-invalid={Boolean(errors.message)}
          aria-describedby={errors.message ? "contact-error-message" : undefined}
          className={`${fieldClass} resize-y`}
          placeholder="The role, project or question you have in mind"
        />
        <span className="flex items-center justify-between text-[10px] text-zinc-500">
          <span>{errors.message ? <span id="contact-error-message" className="text-red-400">{errors.message}</span> : "Minimum 20 characters."}</span>
          <span>
            {fields.message.length}/{CONTACT_LIMITS.messageMax}
          </span>
        </span>
      </label>

      {/* Honeypot: hidden from people, filled by bots. */}
      <div className="hidden" aria-hidden="true">
        <label>
          Website
          <input type="text" name="website" value={fields.website} onChange={update("website")} tabIndex={-1} />
        </label>
      </div>

      {errors.form && (
        <p role="alert" className="text-[10px] text-red-400 flex items-center gap-1.5">
          <AlertTriangle className="w-3 h-3" />
          {errors.form}
        </p>
      )}

      {status === "unsent" && (
        <div role="alert" className="mc-slot-box p-3.5 space-y-3 border-cyan-800">
          <p className="text-[11px] text-cyan-100 leading-relaxed">
            {notice} Your draft is still here—open it in your email app, copy the email address, or message directly on LinkedIn.
          </p>
          <DirectFallbackActions
            mailtoHref={fallback ?? buildMailtoHref(fields)}
            draftText={draft.clipboardText}
            hasDraft={hasDraft}
            emailAddress={fallbackChannels.email}
            linkedinUrl={fallbackChannels.linkedin}
          />
        </div>
      )}

      <div className="flex flex-wrap items-center justify-between gap-3 pt-1">
        <p className="text-[10px] text-zinc-500 leading-relaxed max-w-sm">
          Sent straight to my inbox. Nothing is stored on this site and there is no tracking on this
          form.
        </p>
        <button
          type="submit"
          disabled={status === "sending"}
          className="mc-btn-emerald px-4 py-2.5 text-[11px] font-pixel flex items-center gap-2 disabled:opacity-60"
        >
          {status === "sending" ? (
            <>
              <Loader2 className="w-3.5 h-3.5 animate-spin" />
              <span>TRANSMITTING</span>
            </>
          ) : (
            <>
              <Send className="w-3.5 h-3.5" />
              <span>TRANSMIT MESSAGE</span>
            </>
          )}
        </button>
      </div>
    </form>
  );
}
