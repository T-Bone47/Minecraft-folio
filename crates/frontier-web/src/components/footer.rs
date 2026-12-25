use crate::components::voxel_ui::{
    IconArrowUpRight, IconMail, IconMapPin, IconNavGlyph, IconShield, IconSparkles, IconTerminal,
};
use frontier_data::{SITE_COUNTS, SITE_IDENTITY_DATA};
use leptos::prelude::*;

#[component]
pub fn PortfolioFooter() -> impl IntoView {
    let identity = &*SITE_IDENTITY_DATA;
    let systems_label = format!("> {} Canonical Systems", SITE_COUNTS.systems);
    let email_href = format!("mailto:{}", identity.social.email);

    view! {
        <footer class="border-t-4 border-[#121214] bg-[#1a1a1e] font-mono text-xs text-zinc-300 mt-20 shadow-[0_-4px_0_#000000]">
            <div class="max-w-6xl mx-auto px-4 sm:px-6 py-10 sm:py-12">
                <div class="grid grid-cols-1 md:grid-cols-12 gap-8 mb-8">
                    <div class="md:col-span-5 space-y-3.5">
                        <div class="flex items-center gap-2.5">
                            <div class="w-4 h-4 bg-[#ff8000] border border-white/60 shadow-[inset_1px_1px_0_#ffb866,inset_-1px_-1px_0_#663000,1px_1px_0_#000]" aria-hidden="true"></div>
                            <span class="font-pixel text-xs sm:text-sm text-white mc-text-shadow tracking-wider">
                                {identity.name.clone()}
                            </span>
                        </div>

                        <div class="font-pixel text-[10px] text-[#00d2be] mc-text-shadow uppercase tracking-wide">
                            "AI / ML ENGINEER · SOFTWARE ENGINEER · MOTORSPORT DOMAIN EDGE"
                        </div>

                        <div class="mc-slot-box p-3 text-zinc-300 text-xs leading-relaxed">
                            {format!(
                                "{} Built with authentic engineering rigor, mathematical telemetry guarantees, and interactive voxel architecture.",
                                identity.supporting_statement
                            )}
                        </div>

                        <div class="flex items-center gap-2 text-[10px] text-zinc-400 pt-1">
                            <span class="w-2 h-2 bg-emerald-400 border border-emerald-200 shadow-[0_0_6px_#34d399] shrink-0" aria-hidden="true"></span>
                            <IconMapPin class="w-3.5 h-3.5 text-amber-400 shrink-0" />
                            <span class="font-pixel text-[8px] text-zinc-300 mc-text-shadow">
                                "TRICHY, TAMIL NADU, INDIA [10.7905° N, 78.7047° E]"
                            </span>
                        </div>
                    </div>

                    <div class="md:col-span-3 space-y-2.5">
                        <div class="font-pixel text-[10px] text-yellow-400 mc-text-shadow uppercase tracking-wider mb-3 flex items-center gap-1.5">
                            <IconTerminal class="w-3.5 h-3.5 text-[#ff8000]" />
                            <span>"PORTFOLIO MAP"</span>
                        </div>

                        <ul class="space-y-1.5 text-xs font-mono">
                            <li>
                                <a href="/" class="mc-item-chip px-2.5 py-1 text-[11px] block hover:text-white hover:border-[#ff8000] transition-colors">
                                    "> Overview & Story"
                                </a>
                            </li>
                            <li>
                                <a href="/work" class="mc-item-chip px-2.5 py-1 text-[11px] block hover:text-white hover:border-[#ff8000] transition-colors">
                                    {systems_label}
                                </a>
                            </li>
                            <li>
                                <a href="/experience" class="mc-item-chip px-2.5 py-1 text-[11px] block hover:text-white hover:border-[#ff8000] transition-colors">
                                    "> Experience & Roles"
                                </a>
                            </li>
                            <li>
                                <a href="/about" class="mc-item-chip px-2.5 py-1 text-[11px] block hover:text-white hover:border-[#ff8000] transition-colors">
                                    "> Engineering Philosophy"
                                </a>
                            </li>
                            <li>
                                <a href="/recruiter" class="mc-item-chip px-2.5 py-1 text-[11px] text-emerald-400 hover:text-emerald-300 border-emerald-900/60 transition-colors flex items-center justify-between">
                                    <span>"> Recruiter Fast Track"</span>
                                    <IconSparkles class="w-3 h-3" />
                                </a>
                            </li>
                            <li>
                                <a href="/roleforge" class="mc-item-chip px-2.5 py-1 text-[11px] text-cyan-400 hover:text-cyan-300 border-cyan-900/60 transition-colors flex items-center justify-between">
                                    <span>"> RoleForge Proof Compiler"</span>
                                    <IconSparkles class="w-3 h-3 text-cyan-400" />
                                </a>
                            </li>
                            <li>
                                <a href="/world" class="mc-item-chip px-2.5 py-1 text-[11px] text-yellow-300 hover:text-white border-amber-900/60 transition-colors flex items-center justify-between">
                                    <span>"> 3D Engineering World"</span>
                                    <IconArrowUpRight class="w-3 h-3" />
                                </a>
                            </li>
                        </ul>
                    </div>

                    <div class="md:col-span-4 space-y-2.5">
                        <div class="font-pixel text-[10px] text-emerald-400 mc-text-shadow uppercase tracking-wider mb-3 flex items-center gap-1.5">
                            <IconShield class="w-3.5 h-3.5 text-emerald-400" />
                            <span>"DIRECT UPLINKS"</span>
                        </div>

                        <div class="space-y-2">
                            <a
                                href=identity.social.github.clone()
                                target="_blank"
                                rel="noopener noreferrer"
                                class="mc-btn-stone p-2 text-[10px] flex items-center justify-between group"
                            >
                                <div class="flex items-center gap-2">
                                    <IconNavGlyph kind="github" class="w-4 h-4 text-zinc-300 group-hover:text-white" />
                                    <span>"GITHUB REPOSITORIES"</span>
                                </div>
                                <IconArrowUpRight class="w-3.5 h-3.5 text-zinc-400 group-hover:text-white" />
                            </a>

                            <a
                                href=identity.social.linkedin.clone()
                                target="_blank"
                                rel="noopener noreferrer"
                                class="mc-btn-stone p-2 text-[10px] flex items-center justify-between group !border-cyan-800"
                            >
                                <div class="flex items-center gap-2">
                                    <IconNavGlyph kind="linkedin" class="w-4 h-4 text-cyan-400 group-hover:text-cyan-200" />
                                    <span class="text-cyan-200">"LINKEDIN PROFILE"</span>
                                </div>
                                <IconArrowUpRight class="w-3.5 h-3.5 text-cyan-400 group-hover:text-cyan-200" />
                            </a>

                            <a
                                href=email_href
                                class="mc-btn-emerald p-2 text-[10px] flex items-center justify-between group"
                            >
                                <div class="flex items-center gap-2">
                                    <IconMail class="w-4 h-4 text-emerald-200" />
                                    <span>"DIRECT EMAIL TRANSMISSION"</span>
                                </div>
                                <IconArrowUpRight class="w-3.5 h-3.5 text-emerald-200" />
                            </a>
                        </div>

                        <div class="mc-slot-box p-2 text-[9px] text-zinc-400 flex items-center justify-between">
                            <span>"ACTIVE PING RESPONSE"</span>
                            <span class="font-pixel text-[8px] text-emerald-400 mc-text-shadow">"< 24 HOURS"</span>
                        </div>
                    </div>
                </div>

                <div class="pt-6 border-t-2 border-[#121214] flex flex-col sm:flex-row items-center justify-between gap-3 text-[10px] text-zinc-500 font-mono">
                    <div class="flex items-center gap-2">
                        <span class="w-2 h-2 bg-[#ff8000] border border-amber-600" aria-hidden="true"></span>
                        <span class="font-pixel text-[8px] text-zinc-400 mc-text-shadow">
                            {format!("© 2026 {}", identity.name)}
                        </span>
                    </div>

                    <div class="font-pixel text-[8px] text-zinc-400 mc-text-shadow text-center sm:text-right">
                        "CHUNK GEN: DETERMINISTIC · PROTOCOL: CANONICAL F1"
                    </div>
                </div>
            </div>
        </footer>
    }
}
