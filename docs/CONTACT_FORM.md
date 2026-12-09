# Contact form — provider setup and behaviour

The form on `/contact` posts to `POST /api/contact`. Nothing is stored: the route validates the
message and forwards it to a mail provider, which delivers it to the owner's inbox.

## Behaviour without a key

`/contact` reads `RESEND_API_KEY` on the server per request. When `RESEND_API_KEY` is not set, the page skips the `POST` form completely and renders a direct email and LinkedIn reach-out composer (`OPEN IN EMAIL APP` with a pre-filled `mailto:`, `COPY EMAIL`, `MESSAGE ON LINKEDIN`, and `COPY NOTE`), so visitors never trigger a `503` error.

If `POST /api/contact` is called directly without `RESEND_API_KEY`, the route answers `503` with `code: "not_configured"`, a pre-filled `mailto:` `fallback`, `email`, and `linkedin`. The `mailConfigured` runtime fallback inside `ContactForm` also surfaces those same email, copy, and LinkedIn controls if sending fails. This is deliberate: a form that silently drops messages is worse than one that admits it cannot send.

## Provider

Resend (`https://api.resend.com/emails`), called with `fetch` from the route handler. No SDK, no
npm dependency, no client-side key. One REST call per message.

## Environment variables

| Variable | Required | Purpose |
| --- | --- | --- |
| `RESEND_API_KEY` | yes, to send | Provider key. Server-only: it never reaches the browser. |
| `CONTACT_TO_EMAIL` | optional | Inbox that receives messages. Defaults to `siteIdentity.social.email` (`dreamteamoliver@gmail.com`). |
| `CONTACT_FROM_EMAIL` | optional | Sender. Defaults to `Portfolio Contact <onboarding@resend.dev>`. |

**Free-tier constraint:** until a domain is verified in Resend, messages can only be delivered to
the email address that owns the Resend account. Set `CONTACT_TO_EMAIL` to that address, or verify
a domain and set `CONTACT_FROM_EMAIL` to an address on it.

## Setup steps

1. Create an account at <https://resend.com> and verify the account email.
2. Dashboard → **API Keys** → **Create API Key**. Sending permission only.
3. In Vercel, project → **Settings → Environment Variables**:
   - Name `RESEND_API_KEY`, value the key, environment **Production** (add **Preview** too if you
     want to test on preview deployments).
   - Optional: `CONTACT_TO_EMAIL`, `CONTACT_FROM_EMAIL`.
4. Redeploy so the function picks the variable up (environment changes do not apply to an existing
   deployment).

CLI alternative for step 3 (paste the key at the prompt, not on the command line, so it stays out
of shell history):

```bash
npx vercel env add RESEND_API_KEY production
```

## Verification

Locally, without a key, the expected result is `503 not_configured`, which the tests assert:

```bash
npx tsx --test tests/contact-form.test.ts
```

After the key is set and the deployment is rebuilt, a real submission should return `200` with an
`id` from Resend, and the message should arrive in the inbox set in `CONTACT_TO_EMAIL`.

## Abuse controls

- Honeypot field (`website`), hidden from users and focus.
- Same-origin check on `Origin`.
- In-memory limit of 3 messages per 10 minutes per connection (`lib/contactRateLimit.ts`). This is
  best-effort: serverless instances do not share memory, so it is a courtesy limit, not a
  security boundary.
- Message capped at 4000 characters; all input is trimmed and control characters stripped; the
  HTML body is escaped.

## Files

- `app/api/contact/route.ts` — endpoint, provider call, fallbacks.
- `lib/contactForm.ts` — validation, email composition, mailto builder (shared with the browser).
- `lib/contactRateLimit.ts` — per-instance throttle.
- `components/contact/ContactForm.tsx` — the form and its states.
- `tests/contact-form.test.ts` — validation, composition, throttle and route cases.
