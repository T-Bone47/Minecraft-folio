# EA FC INTELLIGENCE — DEVELOPER ONBOARDING

**Repository:** https://github.com/T-Bone47/EA_FC_INTELLIGENCE
**Audited commit:** `0ab8cfebf00570f78b5829c6a64c873075bb8849`
**Licence:** not resolved at the pin — confirm before redistributing anything from this repository
**Onboarding classification:** `REQUIRES_EXTERNAL_SERVICE`
**What that means:** documented commands and paths were read and the environment template exists, but setup needs
PostgreSQL 16 and migration state this audit did not provision.

## 1. What the project is

A tactical analysis and squad-optimisation platform for EA SPORTS FC. The distinguishing design choice is a **frozen,
deterministic recommendation engine** (V3.2.1) that decomposes player suitability into named weighted components instead
of an opaque model. An optional AI coach is restricted to typed tool calls over validated data and is not authoritative.

## 2. Architecture map

| Layer | Where | Notes |
| --- | --- | --- |
| Recommendation engine | `backend/` | Weighted components: overall, position, attribute, tactical, playstyle, team fit |
| Golden fixtures | `backend/tests/test_golden_fixtures_v3_2.py` | Pins expected outputs for the frozen engine |
| Security tests | `backend/tests/test_security.py` | Auth and boundary regressions |
| Computer vision | `backend/cv_training/` | PyAV decode, homography, ByteTrack; no bundled ONNX weights |
| Frontend | `frontend/` | React 18 + Vite, `/api` proxied to the backend |
| Documents | `docs/ARCHITECTURE.md`, `docs/KNOWN_LIMITATIONS.md` | Topology, maths and declared limits |

## 3. Data and licensing restrictions

This is the most sensitive handover of the three.

- Do **not** redistribute game datasets or licensed player information. The repository's own data rights are unresolved
  (no licence file confirmed).
- Use synthetic examples in tests, screenshots and documentation.
- The CV path ships **no trained detector weights**, so published CV proxy metrics derive from a synthetic geometry
  sequence, not broadcast footage. Do not present them as real match accuracy.
- The README declares one pre-existing test failure on databases without the FC27 staging schema. That is an upstream
  condition, not something this handover fixed.

## 4. Setup

| Command | Status | Note |
| --- | --- | --- |
| `cp .env.example .env` | REVIEWED | Template exists at the repository root at the pin |
| `pip install -r backend/requirements.txt` | REVIEWED | NumPy, Pandas, SciPy, scikit-learn, OpenCV, PyAV |
| `DATABASE_URL=... python scripts/setup_database.py` | REVIEWED | Schema, migrations 002–018, reference data |
| `uvicorn backend.api.main:app --port 8000` | REVIEWED | |
| `cd frontend && npm install && npm run dev` | REVIEWED | Vite on :5173 |

Environment: `DATABASE_URL` and `JWT_SECRET` required; `GEMINI_API_KEY` and `REDIS_URL` optional. Use placeholders only.

## 5. Testing

```bash
pytest -p no:cacheprovider -q backend/tests/test_golden_fixtures_v3_2.py backend/tests/test_security.py
cd frontend && npx tsc --noEmit && npx vitest run --run
```

Both commands are documented in the repository. Neither was executed during this audit.

## 6. Known limitations

- Requires PostgreSQL 16 (and optionally Redis).
- No `fc_detector.onnx` weights are bundled.
- CV proxy metrics come from a calibrated synthetic sequence.
- One pre-existing test failure is declared for databases lacking the FC27 staging schema.
- Licence unresolved.

## 7. First engineering task

**Reproduce and document one player identity conflict** (`task-eafc-identity-conflict`).

Start from two synthetic player records that plausibly describe one player. Make the resolution decision inspectable:
which record wins, on what key, and what happens when attributes disagree. The acceptance criteria require a runnable
case, a documented decision path and a regression test — not a prose explanation alone.

## 8. Execution status

No SourceCore capsule exists for this repository. The handover links pinned source and states that no browser execution
path is available. It does not simulate one.

## 9. What remains unverified

- No setup, test run or dataset ingestion was performed.
- Licence status is unresolved and redistribution is therefore prohibited pending review.
- Personal contribution is withheld in the ownership ledger.
