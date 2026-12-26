import { Metadata } from "next";
import { PortfolioNav } from "@/components/navigation/PortfolioNav";
import { TerminalWindow } from "@/components/cli/TerminalWindow";

export const metadata: Metadata = {
  title: "Engineering Quake CLI — Asish Oliver M — ASISH: THE ENGINEERING FRONTIER",
  description:
    "Interactive UNIX-style terminal and engineering shell for Asish Oliver M. Inspect live FastF1 Grand Prix telemetry, execute vehicle setup simulations, inject chaos bursts, and review 2-page hiring committee dossiers via keyboard.",
};

export default function CLIPage() {
  return (
    <div className="min-h-screen bg-transparent flex flex-col">
      <PortfolioNav />
      <main id="main-content" className="flex-1 py-6 sm:py-10 px-3 sm:px-6 flex flex-col items-center justify-center">
        <h1 className="sr-only">Engineering Quake CLI</h1>
        <div className="w-full max-w-5xl h-[78vh]">
          <TerminalWindow />
        </div>
      </main>
    </div>
  );
}

