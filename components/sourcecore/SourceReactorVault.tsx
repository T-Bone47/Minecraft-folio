"use client";

import React, { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AlertTriangle, CheckCircle2, ShieldCheck, Workflow } from "lucide-react";
import { VoxelPanel } from "@/components/ui/voxel";
import {
  candidateReactors,
  getCapsule,
  sourceCapsules,
} from "@/lib/sourcecore/capsuleRegistry";
import { coerceParameters, parameterDefaults } from "@/lib/sourcecore/capsuleSchema";
import { compareOutputs } from "@/lib/sourcecore/conformance";
import { buildProofReport, executionModeLabel } from "@/lib/sourcecore/proofReport";
import { fixtureById, fixturesFor } from "@/lib/sourcecore/fixtureRegistry";
import { referenceForFixture } from "@/lib/sourcecore/referenceVectors";
import { SourceCoreRuntimeClient } from "@/lib/sourcecore/runtimeController";
import { verifyCapsuleIntegrity, type IntegrityResult } from "@/lib/sourcecore/sourceIntegrity";
import type {
  CapsuleExecutionResult,
  ConformanceReport,
  ProofReport,
} from "@/lib/sourcecore/types";
import type { RuntimePhase } from "@/lib/sourcecore/workerProtocol";
import { CapsuleParameterPanel } from "./CapsuleParameterPanel";
import { CapsuleSelector } from "./CapsuleSelector";
import { ConformanceViewer } from "./ConformanceViewer";
import { ExecutionConsole } from "./ExecutionConsole";
import { OriginalSourceViewer } from "./OriginalSourceViewer";
import { ProofReportView } from "./ProofReportView";
import { SourceCoreHUD } from "./SourceCoreHUD";

const STEPS = [
  "Select source",
  "Inspect contract",
  "Configure experiment",
  "Load runtime",
  "Execute",
  "View output",
  "Verify",
  "Inspect evidence",
  "Replay or reset",
];

export function SourceReactorVault({ initialCapsuleId }: { initialCapsuleId?: string }) {
  const initial = (initialCapsuleId && getCapsule(initialCapsuleId)) || sourceCapsules[0];
  const [selectedId, setSelectedId] = useState(initial.id);
  const capsule = getCapsule(selectedId) ?? sourceCapsules[0];

  const fixtures = useMemo(() => fixturesFor(capsule.id), [capsule.id]);
  const [fixtureId, setFixtureId] = useState(fixtures[0].id);
  const [params, setParams] = useState<Record<string, number>>(() =>
    fixtures[0] ? fixtures[0].params : parameterDefaults(capsule),
  );

  const [phase, setPhase] = useState<RuntimePhase>("idle");
  const [detail, setDetail] = useState("No Python has been downloaded. The runtime loads only when you execute.");
  const [pythonVersion, setPythonVersion] = useState<string | null>(null);
  const [running, setRunning] = useState(false);
  const [result, setResult] = useState<CapsuleExecutionResult | null>(null);
  const [report, setReport] = useState<ProofReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [integrity, setIntegrity] = useState<IntegrityResult | null>(null);

  const runtimeRef = useRef<SourceCoreRuntimeClient | null>(null);

  useEffect(() => {
    let cancelled = false;
    setIntegrity(null);
    verifyCapsuleIntegrity(capsule)
      .then((check) => {
        if (!cancelled) setIntegrity(check);
      })
      .catch(() => {
        if (!cancelled) setIntegrity(null);
      });
    return () => {
      cancelled = true;
    };
  }, [capsule]);

  useEffect(() => {
    return () => {
      runtimeRef.current?.reset();
      runtimeRef.current = null;
    };
  }, []);

  const selectCapsule = (id: string) => {
    const next = getCapsule(id);
    if (!next) return;
    setSelectedId(id);
    const nextFixtures = fixturesFor(id);
    setFixtureId(nextFixtures[0].id);
    setParams(nextFixtures[0].params);
    setResult(null);
    setReport(null);
    setError(null);
    setPhase("idle");
    setDetail("No Python has been downloaded for this reactor yet.");
    runtimeRef.current?.reset();
  };

  const selectFixture = (id: string) => {
    const fixture = fixtureById(capsule.id, id);
    setFixtureId(id);
    if (fixture) setParams(fixture.params);
    setResult(null);
    setReport(null);
    setError(null);
  };

  const changeParam = (name: string, value: number) => {
    setParams((current) => ({ ...current, [name]: value }));
    setResult(null);
    setReport(null);
    setError(null);
  };

  const ensureRuntime = (): SourceCoreRuntimeClient => {
    if (!runtimeRef.current) {
      const client = new SourceCoreRuntimeClient();
      client.setStatusListener((nextPhase, nextDetail) => {
        setPhase(nextPhase);
        setDetail(nextDetail);
        const info = client.runtimeInfo;
        if (info) setPythonVersion(info.pythonVersion);
      });
      runtimeRef.current = client;
    }
    return runtimeRef.current;
  };

  const run = useCallback(async () => {
    setError(null);
    setResult(null);
    setReport(null);

    const fixture = fixtureById(capsule.id, fixtureId);
    if (!fixture) {
      setError("The selected fixture is not approved for this capsule.");
      return;
    }
    const coercion = coerceParameters(capsule, params);
    if (!coercion.ok) {
      setError(coercion.error);
      return;
    }
    if (integrity && !integrity.passed) {
      setError("Packaged source does not match the audited digest. Execution is blocked.");
      return;
    }

    setRunning(true);
    setPhase("executing");
    setDetail("Invoking the original Python module in the worker");

    const client = ensureRuntime();
    try {
      const outcome = await client.run({
        capsuleId: capsule.id,
        fixtureId,
        params: coercion.params,
        events: fixture.events ?? [],
      });

      if (outcome.kind === "cancelled") {
        setPhase("cancelled");
        setDetail("Execution cancelled; the worker was terminated.");
        setRunning(false);
        return;
      }

      if (outcome.kind === "error") {
        setError(outcome.message.message);
        setPhase("error");
        setDetail("Execution did not produce a result.");
        setRunning(false);
        return;
      }

      const message = outcome.message;
      const reference = referenceForFixture(fixtureId);
      const referenceMatchesSource =
        !reference ||
        (reference.sourceDigest === capsule.sourceDigests[capsule.sourcePaths[0]] &&
          reference.sourceCommit === capsule.sourceCommit);

      let conformance: ConformanceReport;
      if (!referenceMatchesSource) {
        conformance = {
          status: "NOT_VERIFIED",
          checks: [],
          tolerance: 0,
          referenceFixtureId: fixtureId,
          referenceSourceCommit: reference?.sourceCommit ?? null,
          note: "The bundled reference vector was produced from a different source revision than this capsule. Conformance is refused rather than approximated.",
        };
      } else {
        conformance = compareOutputs(message.output, reference?.output, {
          fixtureId,
          referenceSourceCommit: reference?.sourceCommit ?? null,
        });
      }

      const execution: CapsuleExecutionResult = {
        capsuleId: capsule.id,
        fixtureId,
        executionId: message.requestId,
        status: message.status,
        actualOutput: message.output,
        expectedOutput: reference?.output,
        conformance: conformance.status,
        elapsedMs: message.elapsedMs,
        errors: message.errors,
        conformanceReport: conformance,
        environment: {
          runtime: capsule.runtime.runtime,
          runtimeVersion: message.runtimeVersion,
          pythonVersion: message.pythonVersion,
        },
      };

      setResult(execution);
      setReport(buildProofReport({ capsule, fixture, result: execution, reference }));
      setPythonVersion(message.pythonVersion);
      setPhase("ready");
      setDetail(
        message.status === "SUCCESS"
          ? `Execution complete in ${message.elapsedMs} ms · conformance ${conformance.status}`
          : "Execution raised an error inside the original module.",
      );
      if (message.status === "ERROR") setError(message.errors.join("\n"));
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : "Unknown execution failure");
      setPhase("error");
      setDetail("Execution failed before a result was produced.");
    } finally {
      setRunning(false);
    }
  }, [capsule, fixtureId, integrity, params]);

  const cancel = () => {
    runtimeRef.current?.cancel();
    setRunning(false);
    setPhase("cancelled");
    setDetail("Cancellation terminates the worker; the next run cold-starts the runtime.");
  };

  const reset = () => {
    runtimeRef.current?.reset();
    runtimeRef.current = null;
    setPythonVersion(null);
    setResult(null);
    setReport(null);
    setError(null);
    setPhase("idle");
    setDetail("Reactor reset. The runtime will cold-start on the next execution.");
  };

  const activeStep = running ? 4 : report ? 7 : phase === "ready" ? 3 : integrity?.passed ? 2 : 0;

  return (
    <div className="space-y-6">
      <SourceCoreHUD
        phase={phase}
        detail={detail}
        pythonVersion={pythonVersion}
        verifiedCapsules={sourceCapsules.length}
        totalCapsules={sourceCapsules.length + candidateReactors.length}
      />

      <ol className="flex flex-wrap gap-1.5" aria-label="Source reactor procedure">
        {STEPS.map((step, index) => (
          <li
            key={step}
            aria-current={index === activeStep ? "step" : undefined}
            className={`border px-2 py-1 font-mono text-[9px] uppercase tracking-wider ${
              index === activeStep
                ? "border-cyan-400 bg-[#082830] text-cyan-200"
                : index < activeStep
                  ? "border-emerald-600/50 bg-[#0d1a14] text-emerald-300/80"
                  : "border-[#2d333d] bg-[#101115] text-zinc-500"
            }`}
          >
            {String(index + 1).padStart(2, "0")} · {step}
          </li>
        ))}
      </ol>

      <CapsuleSelector
        capsules={sourceCapsules}
        candidates={candidateReactors}
        selectedId={capsule.id}
        onSelect={selectCapsule}
      />

      <div className="grid gap-4 lg:grid-cols-2">
        <VoxelPanel
          material="deepslate"
          title="CONFIGURE EXPERIMENT"
          titleLamp="redstone"
          headerActions={<span className="font-mono text-[9px] uppercase text-zinc-500">bounded inputs</span>}
        >
          <CapsuleParameterPanel
            capsule={capsule}
            fixtures={fixtures}
            fixtureId={fixtureId}
            params={params}
            disabled={running}
            onFixtureChange={selectFixture}
            onParamChange={changeParam}
          />
        </VoxelPanel>

        <VoxelPanel
          material="deepslate"
          title="SOURCE REACTOR"
          titleLamp={running ? "cyan" : "emerald"}
          headerActions={
            <span className="font-mono text-[9px] uppercase text-zinc-500">
              {executionModeLabel(capsule.executionMode)}
            </span>
          }
        >
          <div className="space-y-4">
            <div className="space-y-1.5">
              <div className="font-pixel text-[10px] uppercase text-white mc-text-shadow">{capsule.title}</div>
              <p className="font-mono text-[11px] leading-relaxed text-zinc-300">{capsule.summary}</p>
              <div className="flex flex-wrap items-center gap-2 pt-1 font-mono text-[9px] uppercase">
                <span className="border border-cyan-500/50 bg-[#082830] px-2 py-0.5 text-cyan-300">
                  {capsule.executionMode}
                </span>
                <span
                  className={`border px-2 py-0.5 ${
                    capsule.verificationState === "VERIFIED"
                      ? "border-emerald-500/60 bg-[#0d2818] text-emerald-300"
                      : "border-amber-500/60 bg-[#281c08] text-amber-300"
                  }`}
                >
                  {capsule.verificationState}
                </span>
                <a
                  href={capsule.repository}
                  target="_blank"
                  rel="noreferrer noopener"
                  className="text-zinc-400 underline decoration-zinc-600 hover:text-zinc-200"
                >
                  {capsule.repository.replace("https://github.com/", "github.com/")}
                </a>
              </div>
            </div>

            <div className="space-y-1.5 border-l-2 border-[#3d4450] bg-black/40 p-2.5">
              <div className="font-mono text-[9px] uppercase tracking-wider text-zinc-500">Execution contract</div>
              <p className="font-mono text-[11px] text-zinc-300">
                Entry point <span className="text-cyan-300">{capsule.entryPoint}</span> · adapter{" "}
                <span className="text-cyan-300">{capsule.adapterEntry}</span>
              </p>
              <p className="font-mono text-[11px] text-zinc-400">
                Python {capsule.runtime.version} via Pyodide {capsule.runtime.runtimeVersion} ·{" "}
                {capsule.runtime.dependencies.join(", ")}
              </p>
            </div>

            {integrity && (
              <div
                className={`flex items-start gap-2 border-2 p-2.5 font-mono text-[10px] leading-relaxed ${
                  integrity.passed
                    ? "border-emerald-500/50 bg-[#0d1a14] text-emerald-200"
                    : "border-red-500/60 bg-[#1d0a0d] text-red-200"
                }`}
              >
                {integrity.passed ? (
                  <ShieldCheck className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                ) : (
                  <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                )}
                <span>{integrity.statement}</span>
              </div>
            )}

            <ExecutionConsole
              phase={phase}
              detail={detail}
              running={running}
              result={result}
              error={error}
              canRun={integrity?.passed !== false && Boolean(fixtureId)}
              onRun={() => void run()}
              onCancel={cancel}
              onReset={reset}
            />
          </div>
        </VoxelPanel>
      </div>

      <div className="grid gap-4 lg:grid-cols-2">
        <VoxelPanel
          material="deepslate"
          title="NATIVE / BROWSER CONFORMANCE"
          titleLamp={result?.conformance === "PASS" ? "emerald" : result?.conformance === "FAIL" ? "redstone" : "amber"}
          headerActions={<Workflow className="h-3.5 w-3.5 text-zinc-500" aria-hidden="true" />}
        >
          <ConformanceViewer report={result?.conformanceReport ?? null} />
        </VoxelPanel>

        <VoxelPanel material="deepslate" title="PROOF REPORT" titleLamp="cyan">
          <ProofReportView report={report} />
        </VoxelPanel>
      </div>

      <VoxelPanel material="deepslate" title="ORIGINAL SOURCE VIEWER" titleLamp="gold">
        <OriginalSourceViewer capsule={capsule} />
      </VoxelPanel>

      <section aria-labelledby="candidate-status" className="space-y-2">
        <h2
          id="candidate-status"
          className="flex items-center gap-2 font-pixel text-[10px] uppercase tracking-wider text-white mc-text-shadow"
        >
          <CheckCircle2 className="h-3.5 w-3.5 text-amber-300" aria-hidden="true" />
          CANDIDATE REACTORS — NOT PROMOTED
        </h2>
        <div className="grid gap-3 md:grid-cols-2">
          {candidateReactors.map((candidate) => (
            <div key={candidate.id} className="border-2 border-[#2d333d] bg-[#0c0d11] p-3">
              <div className="font-pixel text-[10px] uppercase text-zinc-300">{candidate.shortTitle}</div>
              <p className="mt-1.5 font-mono text-[11px] leading-relaxed text-zinc-400">{candidate.reason}</p>
              <p className="mt-1.5 font-mono text-[10px] leading-relaxed text-amber-300/80">
                Next step: {candidate.nextStep}
              </p>
              <a
                href={`${candidate.repository}/blob/${candidate.sourceCommit}/${candidate.candidatePath}`}
                target="_blank"
                rel="noreferrer noopener"
                className="mt-2 inline-block font-mono text-[10px] uppercase text-cyan-300 underline decoration-cyan-500/40"
              >
                Inspect {candidate.candidatePath} at {candidate.sourceCommit.slice(0, 7)}
              </a>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
