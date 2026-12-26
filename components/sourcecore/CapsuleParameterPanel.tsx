"use client";

import React from "react";
import { SlidersHorizontal, ListChecks } from "lucide-react";
import type { CapsuleFixture, SourceCapsuleManifest } from "@/lib/sourcecore/types";

interface CapsuleParameterPanelProps {
  capsule: SourceCapsuleManifest;
  fixtures: CapsuleFixture[];
  fixtureId: string;
  params: Record<string, number>;
  disabled: boolean;
  onFixtureChange: (fixtureId: string) => void;
  onParamChange: (name: string, value: number) => void;
}

export function CapsuleParameterPanel({
  capsule,
  fixtures,
  fixtureId,
  params,
  disabled,
  onFixtureChange,
  onParamChange,
}: CapsuleParameterPanelProps) {
  const fixture = fixtures.find((entry) => entry.id === fixtureId) ?? fixtures[0];

  return (
    <div className="space-y-4">
      <fieldset disabled={disabled} className="space-y-3">
        <legend className="flex items-center gap-2 font-pixel text-[10px] uppercase tracking-wider text-white mc-text-shadow">
          <ListChecks className="h-3.5 w-3.5 text-cyan-300" aria-hidden="true" />
          APPROVED FIXTURE
        </legend>
        <label className="block font-mono text-[10px] uppercase text-zinc-400" htmlFor="sourcecore-fixture">
          Experiment baseline
        </label>
        <select
          id="sourcecore-fixture"
          value={fixtureId}
          onChange={(event) => onFixtureChange(event.target.value)}
          className="w-full border-2 border-[#2d333d] bg-[#0c0d11] px-3 py-2 font-mono text-xs text-zinc-200 focus-visible:outline focus-visible:outline-2 focus-visible:outline-cyan-300"
        >
          {fixtures.map((entry) => (
            <option key={entry.id} value={entry.id}>
              {entry.label} · {entry.id}
            </option>
          ))}
        </select>
        {fixture && (
          <div className="space-y-1 border-l-2 border-cyan-500/50 bg-black/40 p-2.5">
            <p className="font-mono text-[11px] leading-relaxed text-zinc-300">{fixture.description}</p>
            {fixture.derivedFrom && (
              <p className="font-mono text-[10px] text-amber-300/90">Derived from: {fixture.derivedFrom}</p>
            )}
          </div>
        )}
      </fieldset>

      <fieldset disabled={disabled} className="space-y-3 border-t-2 border-zinc-800 pt-3">
        <legend className="flex items-center gap-2 font-pixel text-[10px] uppercase tracking-wider text-white mc-text-shadow">
          <SlidersHorizontal className="h-3.5 w-3.5 text-red-400" aria-hidden="true" />
          BOUNDED INPUTS
        </legend>
        {capsule.parameters.map((spec) => {
          const value = params[spec.name] ?? spec.defaultValue;
          const inputId = `param-${spec.name}`;
          return (
            <div key={spec.name} className="space-y-1.5">
              <div className="flex items-baseline justify-between gap-2">
                <label htmlFor={inputId} className="font-mono text-[11px] uppercase text-zinc-300">
                  {spec.label}
                  {spec.unit ? <span className="text-zinc-500"> [{spec.unit}]</span> : null}
                </label>
                <input
                  id={`${inputId}-number`}
                  type="number"
                  aria-label={`${spec.label} numeric value`}
                  value={value}
                  min={spec.min}
                  max={spec.max}
                  step={spec.step}
                  onChange={(event) => onParamChange(spec.name, Number(event.target.value))}
                  className="w-24 border-2 border-[#2d333d] bg-[#0c0d11] px-2 py-1 text-right font-mono text-xs text-cyan-200 focus-visible:outline focus-visible:outline-2 focus-visible:outline-cyan-300"
                />
              </div>
              <input
                id={inputId}
                type="range"
                value={value}
                min={spec.min}
                max={spec.max}
                step={spec.step}
                onChange={(event) => onParamChange(spec.name, Number(event.target.value))}
                className="w-full accent-cyan-400"
              />
              <div className="flex justify-between font-mono text-[9px] uppercase text-zinc-600">
                <span>{spec.min}</span>
                <span>
                  {spec.min}–{spec.max} approved
                </span>
                <span>{spec.max}</span>
              </div>
              <p className="font-mono text-[10px] leading-relaxed text-zinc-500">{spec.description}</p>
            </div>
          );
        })}
        <p className="font-mono text-[10px] leading-relaxed text-zinc-500 border-l-2 border-amber-500/50 pl-2">
          Values outside the approved bounds are rejected by the adapter, not clamped. The original
          algorithm is never silently modified.
        </p>
      </fieldset>
    </div>
  );
}
