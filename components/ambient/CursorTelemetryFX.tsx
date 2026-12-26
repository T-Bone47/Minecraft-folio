"use client";

import React, { useEffect, useRef } from "react";
import { advanceEffectAge } from "@/lib/cursorTelemetry";

interface SparkParticle {
  x: number;
  y: number;
  vx: number;
  vy: number;
  size: number;
  color: string;
  age: number;
  life: number;
  painted: boolean;
  gravity: number;
}

interface VoxelBurst {
  x: number;
  y: number;
  color: string;
  accent: string;
  age: number;
  life: number;
  painted: boolean;
  startRadius: number;
  endRadius: number;
}

const INTERACTIVE_SELECTOR = [
  "a",
  "button",
  "summary",
  "label",
  "select",
  "[role='button']",
  "[role='link']",
  "[role='tab']",
  "[role='menuitem']",
  "[role='switch']",
  "[role='checkbox']",
  "[role='radio']",
  ".mc-btn",
  ".mc-btn-stone",
  ".mc-btn-gold",
  ".mc-btn-emerald",
  ".mc-btn-cyan",
  ".mc-slot",
  ".voxel-btn",
  ".voxel-slot",
  ".cursor-pointer",
].join(", ");

const TEXT_SELECTOR = "input:not([type='button']):not([type='submit']):not([type='reset']):not([type='checkbox']):not([type='radio']):not([type='range']), textarea, [contenteditable='true']";
const DISABLED_SELECTOR = "button:disabled, input:disabled, select:disabled, textarea:disabled, [aria-disabled='true']";

const MAX_PARTICLES = 48;
const MAX_BURSTS = 6;
const TRAIL_STEP_PX = 14;

/** Classify the hovered DOM target to choose telemetry trail/burst palette. */
function classifyTarget(target: EventTarget | null): "disabled" | "text" | "interactive" | "default" {
  if (!(target instanceof Element)) return "default";
  if (target.closest(DISABLED_SELECTOR)) return "disabled";
  if (target.closest(TEXT_SELECTOR)) return "text";
  if (target.closest(INTERACTIVE_SELECTOR)) return "interactive";
  return "default";
}

function drawVoxelBrackets(
  ctx: CanvasRenderingContext2D,
  cx: number,
  cy: number,
  radius: number,
  arm: number,
  thickness: number,
  color: string,
  accent: string,
  alpha: number
) {
  ctx.save();
  ctx.globalAlpha = alpha;
  const r = Math.round(radius);
  const x0 = Math.round(cx - r);
  const y0 = Math.round(cy - r);
  const x1 = Math.round(cx + r);
  const y1 = Math.round(cy + r);

  ctx.fillStyle = color;
  // Top-left L
  ctx.fillRect(x0, y0, arm, thickness);
  ctx.fillRect(x0, y0, thickness, arm);
  // Top-right L
  ctx.fillRect(x1 - arm, y0, arm, thickness);
  ctx.fillRect(x1 - thickness, y0, thickness, arm);
  // Bottom-left L
  ctx.fillRect(x0, y1 - thickness, arm, thickness);
  ctx.fillRect(x0, y1 - arm, thickness, arm);
  // Bottom-right L
  ctx.fillRect(x1 - arm, y1 - thickness, arm, thickness);
  ctx.fillRect(x1 - thickness, y1 - arm, thickness, arm);

  // Corner anchor pixels for voxel crispness
  ctx.fillStyle = accent;
  ctx.fillRect(x0, y0, thickness, thickness);
  ctx.fillRect(x1 - thickness, y0, thickness, thickness);
  ctx.fillRect(x0, y1 - thickness, thickness, thickness);
  ctx.fillRect(x1 - thickness, y1 - thickness, thickness, thickness);
  ctx.restore();
}

/**
 * Lightweight, non-blocking pixel slipstream and click-burst overlay paired
 * with the native 32x32 Chrome Era x Minecraft CSS cursors. Stops its RAF loop
 * when idle and suspends during touch input, reduced motion, or /world pointer lock.
 */
export const CursorTelemetryFX: React.FC = () => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d", { alpha: true });
    if (!ctx) return;

    const finePointer = window.matchMedia("(pointer: fine)");
    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");

    let dpr = 1;
    let width = 0;
    let height = 0;
    let rafId: number | null = null;
    let lastFrameTime = 0;
    let lastSpawnX = -1000;
    let lastSpawnY = -1000;

    const particles: SparkParticle[] = [];
    const bursts: VoxelBurst[] = [];

    const isFxEnabled = () =>
      finePointer.matches &&
      !reducedMotion.matches &&
      !document.hidden &&
      document.pointerLockElement === null;

    const syncCanvasSize = () => {
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      width = window.innerWidth;
      height = window.innerHeight;
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.imageSmoothingEnabled = false;
    };

    const clearAll = () => {
      particles.length = 0;
      bursts.length = 0;
      lastSpawnX = -1000;
      lastSpawnY = -1000;
      if (rafId !== null) {
        cancelAnimationFrame(rafId);
        rafId = null;
      }
      ctx.clearRect(0, 0, width, height);
    };

    const tick = (now: number) => {
      if (!isFxEnabled()) {
        clearAll();
        return;
      }

      const rawDt = lastFrameTime ? Math.max(0, now - lastFrameTime) : 16;
      lastFrameTime = now;
      const step = Math.min(34, rawDt) / 16.667;

      ctx.clearRect(0, 0, width, height);
      ctx.imageSmoothingEnabled = false;

      for (let i = bursts.length - 1; i >= 0; i--) {
        const b = bursts[i];
        if (!advanceEffectAge(b, rawDt)) {
          bursts.splice(i, 1);
          continue;
        }
        const progress = b.age / b.life;
        const eased = 1 - Math.pow(1 - progress, 3);
        const radius = b.startRadius + (b.endRadius - b.startRadius) * eased;
        const arm = Math.max(3, Math.round(6 - progress * 2));
        drawVoxelBrackets(ctx, b.x, b.y, radius, arm, 2, b.color, b.accent, (1 - progress) * 0.9);
      }

      for (let i = particles.length - 1; i >= 0; i--) {
        const p = particles[i];
        if (!advanceEffectAge(p, rawDt)) {
          particles.splice(i, 1);
          continue;
        }
        p.x += p.vx * step;
        p.y += p.vy * step;
        p.vy += p.gravity * step;

        const alpha = Math.max(0, 1 - p.age / p.life);
        ctx.save();
        ctx.globalAlpha = alpha;
        ctx.fillStyle = p.color;
        ctx.fillRect(Math.round(p.x), Math.round(p.y), p.size, p.size);
        ctx.restore();
      }

      if (particles.length > 0 || bursts.length > 0) {
        rafId = requestAnimationFrame(tick);
      } else {
        rafId = null;
        lastFrameTime = 0;
      }
    };

    const ensureLoop = () => {
      if (rafId !== null) return;
      lastFrameTime = performance.now();
      rafId = requestAnimationFrame(tick);
    };

    const pushParticle = (particle: SparkParticle) => {
      if (particles.length >= MAX_PARTICLES) particles.shift();
      particles.push(particle);
    };

    const handlePointerMove = (e: PointerEvent) => {
      if (e.pointerType && e.pointerType !== "mouse") return;
      if (!isFxEnabled()) return;

      if (lastSpawnX < 0) {
        lastSpawnX = e.clientX;
        lastSpawnY = e.clientY;
        return;
      }

      const dx = e.clientX - lastSpawnX;
      const dy = e.clientY - lastSpawnY;
      const dist = Math.hypot(dx, dy);
      if (dist < TRAIL_STEP_PX) return;

      lastSpawnX = e.clientX;
      lastSpawnY = e.clientY;

      const kind = classifyTarget(e.target);
      if (kind === "text" || kind === "disabled") return;

      const palette =
        kind === "interactive"
          ? ["#ff4b62", "#d71d35", "#eabf52"]
          : ["#22d3ee", "#e8ebed", "#a5f3fc"];

      const count = dist > 42 ? 2 : 1;
      const normX = dist > 0 ? dx / dist : 0;
      const normY = dist > 0 ? dy / dist : 0;

      for (let i = 0; i < count; i++) {
        pushParticle({
          x: e.clientX + 4 + (Math.random() - 0.5) * 6,
          y: e.clientY + 6 + (Math.random() - 0.5) * 6,
          vx: -normX * (0.4 + Math.random() * 0.6) + (Math.random() - 0.5) * 0.4,
          vy: -normY * (0.4 + Math.random() * 0.6) - 0.25 + (Math.random() - 0.5) * 0.4,
          size: Math.random() < 0.4 ? 3 : 2,
          color: palette[Math.floor(Math.random() * palette.length)],
          age: 0,
          life: 240 + Math.random() * 90,
          painted: false,
          gravity: 0.015,
        });
      }

      ensureLoop();
    };

    const handlePointerDown = (e: PointerEvent) => {
      if (e.pointerType && e.pointerType !== "mouse") return;
      if (!isFxEnabled()) return;

      const kind = classifyTarget(e.target);
      const isInteractive = kind === "interactive";
      const isDisabled = kind === "disabled";

      if (bursts.length >= MAX_BURSTS) bursts.shift();
      bursts.push({
        x: e.clientX,
        y: e.clientY,
        color: isDisabled ? "#d71d35" : isInteractive ? "#ff4b62" : "#22d3ee",
        accent: isDisabled ? "#ff4b62" : isInteractive ? "#eabf52" : "#e8ebed",
        age: 0,
        life: isDisabled ? 180 : 230,
        painted: false,
        startRadius: isDisabled ? 7 : 6,
        endRadius: isDisabled ? 12 : 18,
      });

      const chipPalette = isDisabled
        ? ["#d71d35", "#ff4b62"]
        : isInteractive
          ? ["#ff4b62", "#d71d35", "#eabf52", "#e8ebed"]
          : ["#22d3ee", "#a5f3fc", "#e8ebed", "#d71d35"];

      const chipCount = isDisabled ? 4 : 8;
      for (let i = 0; i < chipCount; i++) {
        const angle = (Math.PI * 2 * i) / chipCount + (Math.random() - 0.5) * 0.45;
        const speed = (isDisabled ? 1.1 : 1.7) + Math.random() * 1.4;
        pushParticle({
          x: e.clientX,
          y: e.clientY,
          vx: Math.cos(angle) * speed,
          vy: Math.sin(angle) * speed - 0.55,
          size: Math.random() < 0.45 ? 3 : 2,
          color: chipPalette[i % chipPalette.length],
          age: 0,
          life: 260 + Math.random() * 100,
          painted: false,
          gravity: 0.08,
        });
      }

      ensureLoop();
    };

    const handleEnvironmentChange = () => {
      if (!isFxEnabled()) clearAll();
    };

    syncCanvasSize();
    window.addEventListener("resize", syncCanvasSize, { passive: true });
    window.addEventListener("pointermove", handlePointerMove, { passive: true });
    window.addEventListener("pointerdown", handlePointerDown, { passive: true });
    document.addEventListener("pointerlockchange", handleEnvironmentChange);
    document.addEventListener("visibilitychange", handleEnvironmentChange);
    finePointer.addEventListener("change", handleEnvironmentChange);
    reducedMotion.addEventListener("change", handleEnvironmentChange);

    return () => {
      clearAll();
      window.removeEventListener("resize", syncCanvasSize);
      window.removeEventListener("pointermove", handlePointerMove);
      window.removeEventListener("pointerdown", handlePointerDown);
      document.removeEventListener("pointerlockchange", handleEnvironmentChange);
      document.removeEventListener("visibilitychange", handleEnvironmentChange);
      finePointer.removeEventListener("change", handleEnvironmentChange);
      reducedMotion.removeEventListener("change", handleEnvironmentChange);
    };
  }, []);

  return (
    <canvas
      ref={canvasRef}
      aria-hidden="true"
      className="fixed inset-0 w-full h-full pointer-events-none z-[200] select-none print:hidden"
    />
  );
};
