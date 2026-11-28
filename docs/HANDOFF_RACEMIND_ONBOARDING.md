# RACEMIND AI — DEVELOPER ONBOARDING

**Repository:** https://github.com/T-Bone47/RaceMind-AI
**Audited commit:** `850d3c97e4fdf4aa37112efdde2e1eb7bfbd992d`
**Licence:** MIT (LICENSE present at the pin)
**Onboarding classification:** `COMMANDS_REVIEWED`
**What that means:** commands and paths were read at the pin and every path below resolves. Nothing was installed or
executed during this audit, and one documented command is blocked.

## 1. What the project is

A race-engineering assistant for sim racing. It normalises telemetry from several game titles behind one provider
abstraction, runs a deterministic strategy layer (pit windows, undercut/overcut, traffic, weather, tyre and fuel), and
offers an LLM-backed "AI Engineer" for radio-style questions.

The repository is a monorepo. `backend/` is the implemented service. `apps/desktop/` contains an Electron shell.
`packages/` is a workspace skeleton.

## 2. Reality check before you trust the README

Two documentation defects were verified:

1. The root README says the desktop app is "not yet built", while `apps/desktop/electron/main.ts` and
   `apps/desktop/dist-electron/main.js` exist at the pin.
2. The README instructs `cp .env.example .env`. **No `.env.example` exists** at the repository root or in `backend/`
   (both return 404). The command cannot succeed.

The second defect is why the handover's setup status is not "verified" and why one step is marked `BLOCKED`.

## 3. Architecture map

| Layer | Where | What it does |
| --- | --- | --- |
| Telemetry transport | `backend/telemetry/` | Real asyncio UDP listener, replay and recorder, dispatch by game |
| Packet decoding boundary | `backend/telemetry/packet_router.py` | Registers per-year decoders; unimplemented layouts are explicit stubs |
| Strategy engine | `backend/strategy/` | Pit window, undercut/overcut, traffic, weather, tyre, fuel |
| API | `backend/api/main.py` | FastAPI routes, schemas, WebSocket and DI wiring |
| Persistence | `backend/database/`, `backend/alembic/` | Async SQLAlchemy 2.0 models and migrations |
| AI Engineer | `backend/ai/` | LLM client, prompts, session memory; fails closed with 503 without a key |

## 4. Entry points (verified at the pin)

| Path | Why start here |
| --- | --- |
| `backend/api/main.py` | Application object and router registration |
| `backend/strategy/undercut.py` | The undercut margin calculated from gap, fresh-tyre advantage and laps to stop |
| `backend/strategy/pit_window.py` | Pit-window evaluation and re-entry logic |
| `backend/telemetry/udp_listener.py` | Socket listener and queue |
| `backend/telemetry/packet_router.py` | Where decoding stops, and why |
| `backend/tests/test_strategy_engine.py` | Existing strategy tests — note what they do not cover |

There is no upstream test that imports `backend/strategy/undercut.py`. SourceCore builds its own native reference
vectors for that module, because the repository does not.

## 5. Setup

| Command | Status | Note |
| --- | --- | --- |
| `docker compose up postgres -d` | REVIEWED | Not run here (no Docker daemon) |
| `cd backend && pip install -r requirements-dev.txt` | REVIEWED | File exists at the pin |
| `cp .env.example .env` | **BLOCKED** | File absent; create it from the variable table |
| `cd backend && alembic upgrade head` | REVIEWED | |
| `cd backend && uvicorn api.main:app --reload` | REVIEWED | Docs at `/docs` |

Environment variables to create by hand:

| Variable | Required | Placeholder |
| --- | --- | --- |
| `DATABASE_URL` | yes | `postgresql+asyncpg://USER:PASSWORD@localhost:5432/racemind` |
| `SECRET_KEY` | yes | generate locally |
| `ANTHROPIC_API_KEY` | no | your own key; never commit it |
| `TEST_DATABASE_URL` | no | `postgresql+asyncpg://USER:PASSWORD@localhost:5432/racemind_test` |

## 6. Testing

```bash
cd backend
pytest            # in-memory SQLite by default
ruff check .
mypy .
```

These commands are documented by the repository and were reviewed, not executed. The same suite can run against real
PostgreSQL with `TEST_DATABASE_URL`.

## 7. Known limitations (repository-declared, plus audit findings)

- Per-game-year packet decoding is deliberately unimplemented; the transport is real and tested.
- No local STT/TTS model is wired in.
- The AI Engineer requires an external key and fails closed without one.
- Missing `.env.example` breaks the documented setup path.
- README and tree disagree about the desktop app.

## 8. First engineering task

**Pin the undercut boundary with a real unit test** (`task-racemind-undercut-boundary-test`).

Acceptance criteria are in `lib/handoff/taskRegistry.ts` and on `/handoff/tasks`. The essential requirement: import the
real function, assert its exact returned fields at the zero-margin and zero-lap boundaries, and make the test fail if
the comparison operator is inverted.

A second, smaller work order addresses the missing `.env.example`.

## 9. Executable evidence

SourceCore executes `backend/strategy/undercut.py` from this exact commit in a WebAssembly CPython runtime and compares
its output against native CPython. The executed path is the original file; there is no JavaScript port. See
`/sourcecore/racemind-undercut`.

That proves one function's behaviour. It does not prove the rest of the backend, and it says nothing about authorship.

## 10. What remains unverified

- No clean setup was performed.
- No upstream test was executed.
- No claim is made about the candidate's personal contribution; the ownership ledger withholds it.
