"use client";

import React, { useState, useRef, useEffect } from "react";
import { useRouter } from "next/navigation";
import { Terminal, Send, Trash2, ArrowUpRight, Sparkles, HelpCircle } from "lucide-react";
import { executeCLICommand, CLI_COMMANDS } from "@/lib/cli/commandRegistry";
import { CLITerminalLine } from "@/lib/cli/types";

interface TerminalWindowProps {
  initialCommand?: string;
  isOverlay?: boolean;
  onClose?: () => void;
}

export function TerminalWindow({ initialCommand, isOverlay, onClose }: TerminalWindowProps) {
  const router = useRouter();
  const [lines, setLines] = useState<CLITerminalLine[]>([
    {
      id: "welcome-1",
      type: "system",
      content: "ASISH: THE ENGINEERING FRONTIER — QUAKE CLI v2.4 [CONNECTED TO CANONICAL RUNTIME]",
      timestamp: new Date().toLocaleTimeString(),
    },
    {
      id: "welcome-2",
      type: "system",
      content: "Type 'help' to inspect commands. Try 'telemetry', 'garage', 'chaos', or 'dossier'. Press Tab for autocomplete.",
      timestamp: new Date().toLocaleTimeString(),
    },
  ]);

  const [inputVal, setInputVal] = useState(initialCommand || "");
  const [history, setHistory] = useState<string[]>([]);
  const [historyIndex, setHistoryIndex] = useState<number>(-1);
  const bottomRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  // Auto scroll to bottom
  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [lines]);

  // Focus input when opened as an overlay dialog
  useEffect(() => {
    if (isOverlay) {
      inputRef.current?.focus();
    }
  }, [isOverlay]);

  const handleExecute = async (cmdStr: string) => {
    const trimmed = cmdStr.trim();
    if (!trimmed) return;

    // Add to input history
    setHistory((prev) => [trimmed, ...prev.slice(0, 50)]);
    setHistoryIndex(-1);

    // Append user input line
    const userLine: CLITerminalLine = {
      id: `input-${Date.now()}`,
      type: "input",
      content: trimmed,
      timestamp: new Date().toLocaleTimeString(),
    };

    setLines((prev) => [...prev, userLine]);
    setInputVal("");

    const result = await executeCLICommand(trimmed, (path) => {
      router.push(path);
      if (onClose && isOverlay) {
        setTimeout(onClose, 800);
      }
    });

    if (result.systemAction?.type === "clear") {
      setLines([]);
      return;
    }

    const outputLine: CLITerminalLine = {
      id: `output-${Date.now()}`,
      type: result.status === "error" ? "error" : "output",
      content: typeof result.output === "string" ? result.output : JSON.stringify(result.output, null, 2),
      timestamp: new Date().toLocaleTimeString(),
    };

    setLines((prev) => [...prev, outputLine]);
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") {
      e.preventDefault();
      handleExecute(inputVal);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (history.length > 0 && historyIndex + 1 < history.length) {
        const nextIdx = historyIndex + 1;
        setHistoryIndex(nextIdx);
        setInputVal(history[nextIdx]);
      }
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      if (historyIndex > 0) {
        const nextIdx = historyIndex - 1;
        setHistoryIndex(nextIdx);
        setInputVal(history[nextIdx]);
      } else if (historyIndex === 0) {
        setHistoryIndex(-1);
        setInputVal("");
      }
    } else if (e.key === "Tab") {
      // Shift+Tab is always left to the browser so focus can leave the prompt.
      if (e.shiftKey) return;
      const current = inputVal.trim().toLowerCase();
      if (!current) return;

      const matches = Object.keys(CLI_COMMANDS).filter((cmd) => cmd.startsWith(current));
      // No candidate means no completion, so Tab must keep moving focus.
      if (matches.length === 0) return;
      e.preventDefault();

      if (matches.length === 1) {
        setInputVal(matches[0] + " ");
      } else if (matches.length > 1) {
        setLines((prev) => [
          ...prev,
          {
            id: `tab-${Date.now()}`,
            type: "system",
            content: `Possible matches: ${matches.join(", ")}`,
            timestamp: new Date().toLocaleTimeString(),
          },
        ]);
      }
    } else if (e.key === "Escape" && onClose) {
      onClose();
    }
  };

  const quickCommands = ["help", "telemetry", "garage", "chaos", "dossier", "whoami", "sysinfo", "clear"];

  return (
    <div className="w-full h-full flex flex-col mc-panel-dark !bg-[#0b0e14] border-2 border-[#7E8790] font-mono text-xs shadow-2xl relative overflow-hidden select-text text-[#E8EBED]">
      {/* Terminal Title Bar */}
      <div className="flex items-center justify-between gap-2 px-3 sm:px-4 py-2.5 bg-[#1a1e26] border-b border-[#343b48] shrink-0">
        <div className="flex items-center gap-2 min-w-0">
          <Terminal className="w-4 h-4 text-[#64C99B] shrink-0" />
          <span className="font-pixel text-[10px] text-[#E8EBED] tracking-wider truncate">
            ASISH@FRONTIER: ~ <span className="hidden sm:inline text-[#9ca3af]">(UNIX &amp; VOXEL SHELL)</span>
          </span>
          <span className="text-[9px] px-2 py-0.5 bg-[#10251c] text-[#64C99B] border border-[#64C99B]/40 hidden md:inline shrink-0">
            60Hz RK4 ONLINE
          </span>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          <button
            type="button"
            onClick={() => setLines([])}
            className="px-2 py-1 bg-[#242934] hover:bg-[#2f3644] text-[#C8CDD2] hover:text-white border border-[#475060] transition-colors flex items-center gap-1 text-[10px]"
            title="Clear Terminal Output"
            aria-label="Clear Terminal Output"
          >
            <Trash2 className="w-3.5 h-3.5" />
            <span className="hidden sm:inline font-pixel text-[8px]">CLEAR</span>
          </button>
          {onClose && (
            <button
              type="button"
              onClick={onClose}
              className="px-2.5 py-1 font-pixel text-[9px] bg-[#A51125] hover:bg-[#D71D35] text-white border border-[#f4b1ba]/40 transition-colors"
              title="Close Terminal (ESC or `)"
            >
              ESC / CLOSE
            </button>
          )}
        </div>
      </div>

      {/* Quick Action Command Chips */}
      <div className="px-3 sm:px-4 py-2 bg-[#12161d] border-b border-[#292d34] flex items-center gap-1.5 overflow-x-auto shrink-0 scrollbar-none">
        <span className="text-[9px] font-pixel text-[#8d96a2] uppercase tracking-widest shrink-0 mr-1">
          COMMANDS:
        </span>
        {quickCommands.map((cmd) => (
          <button
            key={cmd}
            type="button"
            onClick={() => handleExecute(cmd)}
            className="px-2 py-1 bg-[#1b2029] hover:bg-[#132920] text-[#E8EBED] hover:text-[#64C99B] border border-[#343b48] hover:border-[#64C99B]/60 font-mono text-[11px] shrink-0 transition-colors"
          >
            <span className="text-[#64C99B] mr-0.5">$</span>
            {cmd}
          </button>
        ))}
      </div>

      {/* Scrollable Output Viewport */}
      <div
        role="log"
        aria-live="polite"
        aria-label="Command output"
        className="flex-1 p-3 sm:p-4 overflow-y-auto space-y-3 bg-[#0b0e14] font-mono leading-relaxed text-[#E8EBED]"
      >
        {lines.map((line) => (
          <div key={line.id} className="space-y-1">
            {line.type === "input" ? (
              <div className="flex items-center gap-2 text-[#E9B958]">
                <span className="text-[#64C99B] font-pixel text-[9px] shrink-0">asish@frontier:~$</span>
                <span className="font-semibold text-[#F4F3EF] break-all">{line.content}</span>
                <span className="text-[9px] text-zinc-500 ml-auto shrink-0">{line.timestamp}</span>
              </div>
            ) : line.type === "system" ? (
              <div className="text-[#C8CDD2] text-xs border-l-2 border-[#64C99B] bg-[#131821] px-3 py-2">
                {line.content}
              </div>
            ) : line.type === "error" ? (
              <div className="text-rose-200 bg-rose-950/50 border border-rose-500/50 p-2.5 whitespace-pre-wrap font-mono text-xs overflow-x-auto">
                {line.content}
              </div>
            ) : (
              <div className="text-[#d6f5e5] whitespace-pre-wrap font-mono text-[11px] bg-[#11161f] p-3 border-l-2 border-[#64C99B]/60 overflow-x-auto">
                {line.content}
              </div>
            )}
          </div>
        ))}
        <div ref={bottomRef} />
      </div>

      {/* Interactive Command Prompt Line */}
      <div className="p-2.5 sm:p-3 bg-[#141820] border-t border-[#2c323d] shrink-0">
        <div className="cli-prompt-bar flex items-center gap-2 bg-[#090c11] border border-[#3a404d] px-2.5 sm:px-3 py-1.5 transition-colors">
          <span className="text-[#64C99B] font-pixel text-[10px] shrink-0">
            <span className="hidden min-[420px]:inline">asish@frontier:</span>~$
          </span>
          <input
            ref={inputRef}
            type="text"
            value={inputVal}
            onChange={(e) => setInputVal(e.target.value)}
            onKeyDown={handleKeyDown}
            aria-label="Engineering shell command input"
            placeholder="Type command... (e.g. telemetry, garage, chaos, dossier, help)"
            className="cli-prompt-input flex-1 min-w-0 bg-transparent border-none outline-none text-[#F4F3EF] font-mono text-xs caret-[#64C99B] placeholder:text-zinc-500"
            autoFocus={Boolean(isOverlay)}
          />
          <button
            type="button"
            onClick={() => handleExecute(inputVal)}
            disabled={!inputVal.trim()}
            aria-label="Run command"
            className="px-2.5 py-1.5 bg-[#15803d] hover:bg-[#16a34a] text-white border border-[#64C99B]/60 text-xs font-mono flex items-center gap-1 transition-colors disabled:bg-[#1f242d] disabled:border-[#343b48] disabled:text-zinc-500 disabled:cursor-not-allowed shrink-0"
          >
            <Send className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>
    </div>
  );
}

