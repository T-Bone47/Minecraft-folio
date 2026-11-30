# FRONTIER HANDOFF — PRIVACY AND PUBLICATION

## 1. Data the feature collects

**None.** There is no form submission, no API route, no cookie, no analytics event, no localStorage write and no
third-party script in the Handoff routes. A visitor can read every page with JavaScript disabled except the interactive
selectors, which are client-side only.

Ask the Engineer builds a draft in the browser. It does not transmit anything, and the interface says so next to the
buttons.

## 2. Outbound paths

| Action | What happens |
| --- | --- |
| Copy question | Writes to the clipboard locally |
| Email draft | Opens the visitor's mail client with a `mailto:` URL; sending remains the visitor's decision |
| GitHub link | Opens a public repository page in a new tab |
| Contact page | Navigates to the existing contact route |

No message is sent by the application, and no "sent" confirmation is shown, because nothing is sent.

## 3. Header-injection handling

`buildTechnicalQuestion()` strips control characters from project name, module path and question text before composing
subject and body. The subject is built only from the project name and module path, so a visitor cannot inject a `Bcc:`
header through the question field. Tests assert that neither subject nor mailto URL contains a newline.

## 4. What must never be published here

- Private source code or unpublished project documents.
- Private GitHub issues, tokens, `.env` values or infrastructure details.
- AI conversation histories, prompts or transcripts without explicit review and sanitisation.
- Real incident data, customer records, licensed game data or player datasets.
- Tester names, email addresses or employers without consent.
- Credentials of any kind, including read-only tokens.

The handover for Sentinel explicitly requires synthetic fixtures; the EA FC handover prohibits redistributing game data
because the repository's licence is unresolved.

## 5. External links

All repository links are public `github.com` URLs pinned to a commit. `evidencePermalink()` always produces
`/blob/<40-hex>/<path>`; a branch-based link cannot be produced by the adapter, which prevents a link from silently
following a moving target. References marked `localOnly` (currently the three SourceCore artefacts on unpushed commit
`0089d64`) render as text, never as a link, so the feature does not ship a URL that 404s.

External projects are not modified, forked or re-hosted by this feature.

## 6. Publication states

| State | Public behaviour |
| --- | --- |
| `DRAFT` | Not rendered |
| `AWAITING_REVIEW` | Rendered only in the withheld inventory, with reasons |
| `APPROVED` | Not yet public; awaiting publication |
| `PUBLISHED` | Rendered as a claim, only if every gate passes |
| `ARCHIVED` | Retained with its historical label, not presented as current |

## 7. Build-time enforcement

`validateHandoffContent()` fails on: non-canonical repository URLs, short commits, entry points whose evidence does not
match, missing evidence references, published ownership that policy refuses, decisions without alternatives,
`VERIFIED_HISTORICAL` cases without commits or tests, unpublished recordings exposing video, and fabricated GitHub issue
links. `tests/handoff.test.ts` requires an empty problem list.

## 8. Residual privacy risks

- A visitor's browser may cache pages; nothing sensitive is in them.
- Clipboard contents are visible to the visitor's other applications; the draft is visitor-authored by design.
- The `mailto:` handler is controlled by the visitor's OS and mail client.
- If a contact backend is added later, it must implement rate limiting, data minimisation and a retention policy before
  it accepts input; none exists today.
