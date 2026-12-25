use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelAiChipIcon, VoxelButton, VoxelButtonSize, VoxelButtonVariant, VoxelLampTone, VoxelPanel,
    VoxelPanelMaterial, VoxelRaceCarIcon, VoxelShieldIcon, VoxelTelemetryTowerIcon,
};
use frontier_core::frontier_director::get_all_experiences;
use frontier_data::EXPERIENCE;
use leptos::prelude::*;
use serde_json::Value;

#[component]
pub fn ExperiencePage() -> impl IntoView {
    let experiences = get_all_experiences();

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 font-sans selection:bg-[#ff8000] selection:text-white">
            <PortfolioNav />
            <RedstoneStatusBar
                status="MISSION BOARD: READY"
                location="3 FLAGSHIP SHOWCASES & 6-LAYER PROOFS"
                badge_text="WORLD"
                badge_label="ENTER 3D CAMPUS"
                badge_href="/world"
            />

            <main id="main-content" class="flex-1 max-w-7xl w-full mx-auto px-3 sm:px-6 lg:px-8 py-8 sm:py-12 space-y-12">
                <section aria-labelledby="experience-hero-title">
                    <VoxelPanel
                        material=VoxelPanelMaterial::Iron
                        title="CAMPUS MISSION DISPATCH BOARD // TECHNICAL SHOWCASES"
                        title_lamp=VoxelLampTone::Emerald
                    >
                        <div class="max-w-4xl space-y-4">
                            <div class="inline-flex items-center gap-2 px-2.5 py-1 bg-[#121418] border border-[#3f4756] font-mono text-[10px] text-amber-400 uppercase tracking-widest">
                                <span>"FRONTIER DIRECTOR 2.0 • INTERACTIVE ENGINEERING SHOWCASES"</span>
                            </div>
                            <h1 id="experience-hero-title" class="font-pixel text-2xl sm:text-4xl text-white tracking-tight uppercase mc-text-shadow leading-snug">
                                "THE ENGINEERING MISSION BOARD"
                            </h1>
                            <p class="text-xs sm:text-sm font-mono text-zinc-300 leading-relaxed max-w-3xl">
                                "Inspect live engineering simulations, telemetry pipelines, and machine learning models built by Asish Oliver M. Every demonstration features a 60-second guided showcase and an unredacted 6-layer Engineering Proof Inspector backed by verified project source code."
                            </p>
                            <div class="flex flex-wrap items-center gap-3 pt-2">
                                <VoxelButton variant=VoxelButtonVariant::Gold href="/world">
                                    "EXPLORE 3D CAMPUS"
                                </VoxelButton>
                                <VoxelButton variant=VoxelButtonVariant::Emerald href="/recruiter">
                                    "RECRUITER BRIEFING"
                                </VoxelButton>
                            </div>
                        </div>
                    </VoxelPanel>
                </section>

                <section aria-labelledby="showcases-heading" class="space-y-4">
                    <div class="flex flex-wrap items-center justify-between gap-2 border-b-2 border-[#2b303c] pb-3">
                        <h2 id="showcases-heading" class="font-pixel text-sm sm:text-base text-white uppercase">
                            "FLAGSHIP ENGINEERING MISSIONS"
                        </h2>
                        <span class="font-mono text-xs text-zinc-400">
                            {format!("{} DIRECT DEEP ROUTES", experiences.len())}
                        </span>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-3 gap-6">
                        {experiences
                            .iter()
                            .map(|exp| {
                                let id = exp.get("id").and_then(Value::as_str).unwrap_or("");
                                let slug = exp.get("slug").and_then(Value::as_str).unwrap_or(id);
                                let badge = exp.get("badge").and_then(Value::as_str).unwrap_or("MISSION").to_string();
                                let title = exp.get("title").and_then(Value::as_str).unwrap_or("").to_string();
                                let subtitle = exp.get("subtitle").and_then(Value::as_str).unwrap_or("").to_string();
                                let dur = exp.get("estimatedDurationSec").and_then(Value::as_u64).unwrap_or(60);
                                let first_metric = exp
                                    .get("keyMetrics")
                                    .and_then(Value::as_array)
                                    .and_then(|arr| arr.first());
                                let m_label = first_metric.and_then(|m| m.get("label")).and_then(Value::as_str).unwrap_or("Metric").to_string();
                                let m_val = first_metric.and_then(|m| m.get("value")).and_then(Value::as_str).unwrap_or("—").to_string();
                                let mission_href = format!("/experience/{slug}");
                                let proof_href = format!("/experience/{slug}/evidence");
                                let icon_view = match id {
                                    "motorsport" => view! { <VoxelRaceCarIcon size=22 /> }.into_any(),
                                    "ai-ml" => view! { <VoxelAiChipIcon size=22 /> }.into_any(),
                                    "systems" => view! { <VoxelTelemetryTowerIcon size=22 /> }.into_any(),
                                    _ => view! { <VoxelShieldIcon size=22 /> }.into_any(),
                                };
                                view! {
                                    <article class="voxel-panel-deepslate border-3 p-5 sm:p-6 flex flex-col justify-between space-y-5 transition-all hover:border-[#ff8000] shadow-2xl">
                                        <div class="space-y-4">
                                            <div class="flex items-center justify-between pb-3 border-b border-[#252a36] gap-2">
                                                <div class="flex items-center gap-2 min-w-0">
                                                    <div class="w-8 h-8 bg-[#121418] border border-[#384050] flex items-center justify-center shrink-0">
                                                        {icon_view}
                                                    </div>
                                                    <span class="font-pixel text-[8px] text-amber-400 uppercase truncate">{badge}</span>
                                                </div>
                                                <span class="font-mono text-[10px] text-zinc-400 bg-[#121418] px-2 py-0.5 border border-[#2b3340] shrink-0">
                                                    {format!("~{dur}s")}
                                                </span>
                                            </div>

                                            <h3 class="font-pixel text-sm text-white leading-snug">{title}</h3>
                                            <p class="font-mono text-xs text-zinc-300 leading-relaxed">{subtitle}</p>

                                            <div class="mc-slot-box p-3 font-mono space-y-1">
                                                <div class="text-zinc-400 text-[10px] uppercase">{format!("{m_label}:")}</div>
                                                <div class="font-pixel text-sm text-white">{m_val}</div>
                                            </div>
                                        </div>

                                        <div class="space-y-2 pt-3 border-t-2 border-[#202530]">
                                            <VoxelButton variant=VoxelButtonVariant::Red size=VoxelButtonSize::Sm href=mission_href class="w-full justify-center">
                                                "LAUNCH MISSION"
                                            </VoxelButton>
                                            <VoxelButton variant=VoxelButtonVariant::Stone size=VoxelButtonSize::Sm href=proof_href class="w-full justify-center">
                                                "INSPECT 6-LAYER PROOF"
                                            </VoxelButton>
                                        </div>
                                    </article>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>

                <section aria-labelledby="career-heading" class="space-y-4">
                    <div class="flex flex-wrap items-center justify-between gap-2 border-b-2 border-[#2b303c] pb-3">
                        <h2 id="career-heading" class="font-pixel text-sm sm:text-base text-white uppercase">
                            "CAREER TRAJECTORY & INDUSTRIAL ROLES"
                        </h2>
                        <span class="font-mono text-xs text-zinc-400">"STRICT ACCREDITATION"</span>
                    </div>

                    <div class="space-y-4">
                        {EXPERIENCE
                            .iter()
                            .enumerate()
                            .map(|(idx, item)| {
                                let title = format!("ROLE {:02} // {}", idx + 1, item.organization.to_uppercase());
                                view! {
                                    <VoxelPanel material=VoxelPanelMaterial::Iron title=title title_lamp=VoxelLampTone::Amber>
                                        <div class="space-y-3 font-mono">
                                            <div class="flex flex-wrap items-center justify-between gap-2">
                                                <h3 class="font-pixel text-sm text-white">{item.role.clone()}</h3>
                                                <span class="font-mono text-[10px] bg-[#121418] text-amber-400 px-2 py-0.5 border border-[#3a4354]">
                                                    {item.period.clone()}
                                                </span>
                                            </div>
                                            <div class="space-y-1.5 pt-2 border-t border-[#262c36]">
                                                <span class="text-[10px] uppercase text-zinc-400 block font-bold">
                                                    "CORE TECHNICAL FOCUS AREAS:"
                                                </span>
                                                <ul class="space-y-1 text-xs text-zinc-300 pl-4 list-disc font-mono">
                                                    {item.focus.iter().map(|f| view! { <li>{f.clone()}</li> }).collect_view()}
                                                </ul>
                                            </div>
                                        </div>
                                    </VoxelPanel>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>
            </main>

            <PortfolioFooter />
        </div>
    }
}
