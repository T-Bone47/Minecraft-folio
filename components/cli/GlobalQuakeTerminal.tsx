"use client";

import React, { useState, useEffect, useRef } from "react";
import { Terminal } from "lucide-react";
import { TerminalWindow } from "./TerminalWindow";

export function GlobalQuakeTerminal() {
  const [isOpen, setIsOpen] = useState(false);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const dialogRef = useRef<HTMLDivElement>(null);

  const closeOverlay = () => {
    setIsOpen(false);
    setTimeout(() => triggerRef.current?.focus(), 0);
  };

  useEffect(() => {
    const handleGlobalKeyDown = (e: KeyboardEvent) => {
      // Toggle on backtick/tilde when not typing inside an input or textarea
      if (e.key === "`" || e.key === "~") {
        const target = e.target as HTMLElement;
        const isInputField =
          target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable;

        if (!isInputField) {
          e.preventDefault();
          if (isOpen) {
            closeOverlay();
          } else {
            setIsOpen(true);
          }
        }
      } else if (e.key === "Escape" && isOpen) {
        closeOverlay();
      }
    };

    window.addEventListener("keydown", handleGlobalKeyDown);
    return () => window.removeEventListener("keydown", handleGlobalKeyDown);
  }, [isOpen]);

  // Keep Tab inside the open dialog so focus never lands on the page behind it.
  useEffect(() => {
    if (!isOpen) return;
    const node = dialogRef.current;
    if (!node) return;

    const handleTab = (e: KeyboardEvent) => {
      if (e.key !== "Tab" || e.defaultPrevented) return;
      const focusable = Array.from(
        node.querySelectorAll<HTMLElement>(
          'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'
        )
      ).filter((el) => el.offsetParent !== null);

      if (focusable.length === 0) {
        e.preventDefault();
        return;
      }

      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement as HTMLElement | null;

      if (!active || !node.contains(active) || (e.shiftKey && active === first)) {
        e.preventDefault();
        (e.shiftKey ? last : first).focus();
      } else if (!e.shiftKey && active === last) {
        e.preventDefault();
        first.focus();
      }
    };

    document.addEventListener("keydown", handleTab);
    return () => document.removeEventListener("keydown", handleTab);
  }, [isOpen]);

  return (
    <>
      {/* Floating HUD Trigger Pill (Bottom-Right) */}
      <div className="fixed bottom-4 right-4 z-50 print:hidden">
        <button
          ref={triggerRef}
          type="button"
          onClick={() => (isOpen ? closeOverlay() : setIsOpen(true))}
          className="px-3 py-1.5 flex items-center justify-center gap-2 font-pixel text-[10px] bg-[#171A20]/95 border-2 border-[#64C99B]/80 text-[#E8EBED] shadow-[0_4px_12px_rgba(0,0,0,0.85)] hover:bg-[#132920] hover:text-[#64C99B] transition-all hover:scale-105 active:scale-95"
          title="Toggle Quake Engineering Shell (` or ~)"
          aria-label={isOpen ? "Close command shell" : "Open command shell"}
          aria-expanded={isOpen}
        >
          <Terminal className="w-3.5 h-3.5 text-[#64C99B] animate-pulse" />
          {/* Icon only on phones, so the pill does not cover page buttons. */}
          <span className="hidden sm:inline">{isOpen ? "CLOSE SHELL [~]" : "CLI SHELL [~]"}</span>
        </button>
      </div>

      {/* Quake Dropdown Modal / Slide-down Panel */}
      {isOpen && (
        <div
          ref={dialogRef}
          role="dialog"
          aria-modal="true"
          aria-label="Quake Engineering Shell"
          className="fixed inset-0 z-50 flex flex-col justify-start print:hidden"
        >
          {/* Backdrop Blur */}
          <div
            className="fixed inset-0 bg-black/75 backdrop-blur-sm transition-opacity"
            onClick={closeOverlay}
          />

          {/* Slide-down Terminal Container */}
          <div className="relative z-10 w-full h-[70vh] sm:h-[65vh] max-w-5xl mx-auto shadow-2xl p-2 sm:p-4">
            <TerminalWindow isOverlay onClose={closeOverlay} />
          </div>
        </div>
      )}
    </>
  );
}

