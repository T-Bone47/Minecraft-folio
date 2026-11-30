# ENGINEERING DECISION COURT

**Subtitle:** Every important engineering decision has a reason.

## 1. Purpose

The portfolio already had a Technical Review Board explaining architecture. The Court does something different: it puts
the **rejected** options on trial, with constraints, costs, failure modes and the conditions under which the decision
should be reopened.

## 2. Lifecycle rendered for each record

```
PROBLEM → CONSTRAINTS → OPTIONS → TRADE-OFFS → SELECTED → IMPLEMENTATION → VERIFICATION
        → CONSEQUENCES → RECONSIDERATION CONDITIONS
```

The interface shows the selected option beside its alternatives. Selecting an alternative reveals its advantages,
disadvantages, risks and evidence. The selected option cannot be chosen as a "rejected" alternative — the UI reads
`selectedAlternativeId` from the same record the tests validate.

## 3. Provenance, honestly labelled

Each record declares `rationaleProvenance`:

| Value | Meaning | Records |
| --- | --- | --- |
| `REPOSITORY_DOCUMENTED` | The reasoning appears in committed project documentation at the pin | 3 |
| `RETROSPECTIVE_ANALYSIS` | The reasoning was reconstructed by reading code; it is analysis, not a recorded meeting | 1 |

No record claims a contemporaneous design meeting, an ADR that does not exist, or an author. All four have
`candidateApproved: false` and an attribution status that says so.

## 4. Records in session

1. **`decision-racemind-packet-decoding`** — decode only the packet layouts that are actually implemented, versus
   guessing at formats. Consequence: real transport, explicit stubs for unimplemented years.
2. **`decision-racemind-pit-loss`** — model pit loss as a configurable constant versus deriving it from circuit data.
   Provenance: retrospective. The record states that per-circuit variation is unmodelled, which is exactly the kind of
   limitation a reviewer should want to see.
3. **`decision-portfolio-original-execution`** — execute the original Python in WebAssembly versus porting algorithms to
   JavaScript for display. Consequence: the executed artefact is the repository file; there is no second implementation
   to drift.
4. **`decision-handoff-withhold-claims`** — publish zero ownership claims until the candidate writes them, versus
   inferring contribution from commits. Consequence: an empty ledger with visible reasons.

## 5. Comparison integrity

- Every numeric value shown is quoted from a commit, a test or a build; nothing is simulated for the Court.
- Where an executable experiment exists (RaceMind undercut via SourceCore), the Court links to it rather than
  duplicating it.
- Qualitative comparisons carry the label "qualitative" in the interface. They are not dressed as benchmarks.

## 6. Reconsideration

Each record lists triggers, for example: a second telemetry provider with a different packet layout, per-circuit pit-loss
data becoming available, or a browser runtime that cannot execute the pinned module. A decision with no reopening
condition is a belief, and the Court refuses to render one as engineering.

## 7. What the Court does not do

- It does not let a visitor change the recorded outcome and "win" an argument.
- It does not invent scores. There is no weighted matrix of made-up numbers.
- It does not speak in the candidate's first person. Rationale is quoted or labelled as analysis until the candidate
  approves their own wording.
