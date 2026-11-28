"use client";

import React from "react";
import Link from "next/link";
import { usePathname } from "next/navigation";

const LINKS = [
  { href: "/handoff", label: "HUB" },
  { href: "/handoff/ownership", label: "OWNERSHIP" },
  { href: "/handoff/decisions", label: "DECISIONS" },
  { href: "/handoff/reviews", label: "REVIEWS" },
  { href: "/handoff/walkthroughs", label: "WALKTHROUGHS" },
  { href: "/handoff/tasks", label: "WORK ORDERS" },
  { href: "/handoff/feedback", label: "FEEDBACK" },
];

export function HandoffNav() {
  const pathname = usePathname();

  return (
    <nav aria-label="Handoff modules" className="border-y-2 border-[#23262d] bg-[#0c0d11]">
      <ul className="mx-auto flex max-w-7xl flex-wrap gap-1 px-3 py-2 sm:px-6 lg:px-8">
        {LINKS.map((link) => {
          const active = pathname === link.href;
          return (
            <li key={link.href}>
              <Link
                href={link.href}
                aria-current={active ? "page" : undefined}
                className={`inline-flex border-2 px-2 py-1 font-pixel text-[9px] uppercase transition-colors focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-400 ${
                  active
                    ? "border-amber-500 bg-[#2a2008] text-amber-200"
                    : "border-transparent text-zinc-400 hover:border-[#3d4450] hover:text-white"
                }`}
              >
                {link.label}
              </Link>
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
