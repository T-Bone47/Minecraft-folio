"use client";

import React from "react";
import { Printer } from "lucide-react";

/** Triggers the browser print dialog for the 1-page summary sheet. */
export function PrintSummaryButton() {
  return (
    <button
      type="button"
      onClick={() => window.print()}
      className="voxel-btn voxel-btn-gold px-3.5 py-2 text-[10px] font-pixel flex items-center gap-2"
    >
      <Printer className="w-3.5 h-3.5 text-black" />
      <span>PRINT / SAVE 1-PAGE PDF</span>
    </button>
  );
}
