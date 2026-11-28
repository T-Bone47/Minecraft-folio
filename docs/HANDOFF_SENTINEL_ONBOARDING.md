# SENTINEL AI — DEVELOPER ONBOARDING

**Repository:** https://github.com/T-Bone47/Sentinel-AI
**Audited commit:** `da9583bf6c731903a77b44c84c7868c701bdccea`
**Licence:** Apache-2.0 (LICENSE present at the pin)
**Onboarding classification:** `REQUIRES_EXTERNAL_SERVICE`
**What that means:** every path and command below was read at the pin, `.env.example` exists in `sentinel-ai-backend/`,
and PostgreSQL 16 plus seeded fictional datasets are prerequisites this audit did not provision.

## 1. What the project is

A defensive security research platform for AI systems. It stores security events immutably, applies five deterministic
identity-detection rules, and computes a transparent trust score whose components and weights are published. It is
explicitly **not** presented as production software, and its own README reports a negative evaluation result on real
red-team data.

Do not upgrade that into a compliance certification. No SOC 2, ISO 27001 or NIST attestation was verified, and the
presence of an `ai-governance-rmf` skill tag elsewhere in the portfolio is not an audit.

## 2. Architecture map

| Layer | Where | Notes |
| --- | --- | --- |
| API application | `sentinel-ai-backend/app/main.py` | FastAPI app, routers, startup checks |
| Detection rules | `sentinel-ai-backend/app/detections/rules.py` | Five pre-registered identity rules, deterministic |
| Risk evaluation | `sentinel-ai-backend/app/services/risk_intelligence.py` | Trust score with published components |
| Evidence coverage | `sentinel-ai-backend/app/services/evidence_intelligence.py` | Coverage and provenance reporting |
| Event contract | `docs/EVENT_CONTRACT.md` | What a new event type must satisfy |
| Data provenance | `sentinel-ai-backend/datasets/` | 15 fictional CSVs with their own provenance note |
| Frontend | `src/` | React integration client, no runtime data fallback |

## 3. Security boundaries you must respect

- Authentication is JWT-based; permissions are enforced in the API, not the client.
- The event store is append-only by contract. Do not add update paths.
- All datasets are fictional. Do not introduce private incident data, real customer records or internal credentials into
  fixtures, tests or screenshots.
- The AI layer is optional and declares `llm_used: false` when unconfigured. Do not make an LLM authoritative over a
  detection verdict.

## 4. Setup

| Command | Status | Note |
| --- | --- | --- |
| `cd sentinel-ai-backend && bash scripts/setup_postgres.sh` | REVIEWED | Unix-like shell script; not line-by-line reviewed |
| `pip install -e ".[dev]"` | REVIEWED | |
| `cp .env.example .env` | REVIEWED | File present in `sentinel-ai-backend/` |
| `alembic upgrade head` | REVIEWED | Creates the schema |
| `python -m app.ingestion.run` | REVIEWED | Loads the fictional datasets idempotently |
| `uvicorn app.main:app --reload` | REVIEWED | |

Required environment: `DATABASE_URL` (PostgreSQL 16) and `JWT_SECRET` (generate locally). No secret is committed here.

## 5. Testing

```bash
cd sentinel-ai-backend && pytest
TEST_DATABASE_URL=postgresql://... pytest   # against PostgreSQL
```

The repository README reports 628 passed / 2 skipped in CI. That is the repository's claim; this audit did not execute
the suite and does not repeat the count as a verified result.

## 6. Known limitations

- Clean setup needs PostgreSQL 16 and seeded data; not performed here.
- Detection rules are tested on synthetic fixtures; the README reports a documented negative result on real red-team
  data.
- The investigation workflow and grounded AI answers are declared not built.
- All datasets are fictional demo data.

## 7. First engineering task

**Add a malformed-event rejection test for the detection boundary** (`task-sentinel-event-contract-test`).

The point is not coverage theatre: it is to prove that an event violating `docs/EVENT_CONTRACT.md` is rejected before a
rule can interpret it. The test must use a synthetic malformed payload, assert the rejection path and the error shape,
and must fail if validation is bypassed.

## 8. Execution status

No SourceCore capsule is promoted for Sentinel. `app/detections/rules.py` is registered as `SOURCE_ONLY`, so the
handover links the pinned source and states that browser execution is unavailable. It does not show a dead Run button.

## 9. What remains unverified

- No clean setup, no test run, no database provisioning.
- No security assessment was performed; nothing here is a penetration test or compliance attestation.
- Personal contribution is withheld in the ownership ledger.
