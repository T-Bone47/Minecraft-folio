"use client";

import React, { useState } from "react";
import { AlertTriangle, ArrowRight, CheckCircle2, Loader2, Send } from "lucide-react";
import {
  CONTACT_LIMITS,
  buildMailtoHref,
  validateContactSubmission,
  type ContactErrors,
} from "@/lib/contactForm";

type Status = "idle" | "sending" | "sent" | "unsent";

const EMPTY_FIELDS = {
  name: "",
  email: "",
  organisation: "",
  message: "",
  website: "",
};

/**
 * Contact form. It validates with the same module the route handler uses, and
 * falls back to a pre-filled mailto whenever the backend cannot deliver, so a
 * message is never silently lost.
 */
export function ContactForm() {
  const [fields, setFields] = useState(EMPTY_FIELDS);
  const [errors, setErrors] = useState<ContactErrors>({});
  const [status, setStatus] = useState<Status>("idle");
  const [notice, setNotice] = useState<string | null>(null);
  const [fallback, setFallback] = useState<string | null>(null);

  const update = (key: keyof typeof EMPTY_FIELDS) => (
    event: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>
  ) => setFields((previous) => ({ ...previous, [key]: event.target.value }));

  async function handleSubmit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setNotice(null);
    setFallback(null);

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
      setNotice(data.message ?? "The form could not deliver that message just now.");
      setFallback(data.fallback ?? buildMailtoHref(fields));
    } catch {
      setStatus("unsent");
      setNotice("The form could not reach the server.");
      setFallback(buildMailtoHref(fields));
    }
  }

  const fieldClass =
    "w-full bg-[#101115] border-2 border-[#262A31] focus:border-[#ff8000] outline-none px-3 py-2 text-xs text-white font-mono";

  if (status === "sent") {
    return (
      <div className="mc-gui-box p-6 sm:p-8 space-y-4 font-mono !border-emerald-500">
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
            className={fieldClass}
            placeholder="Who is writing"
          />
          {errors.name && <span className="text-[10px] text-red-400 block">{errors.name}</span>}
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
            className={fieldClass}
            placeholder="you@company.com"
          />
          {errors.email && <span className="text-[10px] text-red-400 block">{errors.email}</span>}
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
          className={`${fieldClass} resize-y`}
          placeholder="The role, project or question you have in mind"
        />
        <span className="flex items-center justify-between text-[10px] text-zinc-500">
          <span>{errors.message ? <span className="text-red-400">{errors.message}</span> : "Minimum 20 characters."}</span>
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
        <p className="text-[10px] text-red-400 flex items-center gap-1.5">
          <AlertTriangle className="w-3 h-3" />
          {errors.form}
        </p>
      )}

      {status === "unsent" && (
        <div className="mc-slot-box p-3 space-y-2 border-amber-700">
          <p className="text-[11px] text-amber-300 flex items-start gap-1.5">
            <AlertTriangle className="w-3.5 h-3.5 mt-0.5 shrink-0" />
            <span>{notice} Your message is still in this form — use the link below and it opens in your mail app, already filled in.</span>
          </p>
          {fallback && (
            <a href={fallback} className="mc-btn-gold inline-flex items-center gap-2 px-3 py-2 text-[10px] font-pixel">
              <span>OPEN IN MAIL APP</span>
              <ArrowRight className="w-3 h-3" />
            </a>
          )}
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
