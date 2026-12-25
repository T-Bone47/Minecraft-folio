use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    IconArrowUpRight, IconChevronRight, VoxelBadge, VoxelBadgeTone, VoxelButton,
    VoxelButtonVariant, VoxelLampTone, VoxelPanel, VoxelPanelMaterial,
};
use crate::pages::not_found::NotFoundPage;
use frontier_core::frontier_director::{get_evidence_record, get_experience_by_id};
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use serde_json::Value;

#[component]
pub fn ExperienceDetailPage() -> impl IntoView {
    let params = use_params_map();

    move || {
        let slug = params.get().get("slug").unwrap_or_default();
        let Some(exp) = get_experience_by_id(&slug) else {
            return view! { <NotFoundPage /> }.into_any();
        };

        let badge = exp
            .get("badge")
            .and_then(Value::as_str)
            .unwrap_or("MISSION")
            .to_string();
        let slug_btn = slug.clone();
        let title = exp
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let subtitle = exp
            .get("subtitle")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let facility_id = exp
            .get("primaryFacilityId")
            .and_then(Value::as_str)
            .unwrap_or("world")
            .to_uppercase();
        let dur = exp
            .get("estimatedDurationSec")
            .and_then(Value::as_u64)
            .unwrap_or(60);
        let takeaway = exp
            .get("recruiterTakeaway")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let ev_id = exp
            .get("evidenceRecordId")
            .and_then(Value::as_str)
            .unwrap_or("");
        let metrics = exp
            .get("keyMetrics")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let steps = exp
            .get("presentationSteps")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let verified_files = get_evidence_record(ev_id)
            .and_then(|r| r.get("layers"))
            .and_then(|l| l.get("source"))
            .and_then(|s| s.get("verifiedFiles"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        view! {
            <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 font-sans selection:bg-[#ff8000] selection:text-white">
                <PortfolioNav />
                <RedstoneStatusBar
                    status=format!("MISSION: {}", badge.to_uppercase())
                    location=format!("FACILITY ANCHOR: {facility_id}")
                    badge_text="PROOF"
                    badge_label="6-LAYER INSPECTOR"
                    badge_href=format!("/experience/{slug}/evidence")
                />

                <main id="main-content" class="flex-1 max-w-6xl w-full mx-auto px-3 sm:px-6 py-8 sm:py-10 space-y-8">
                    <div class="flex flex-wrap items-center justify-between gap-2 text-xs font-mono text-zinc-400">
                        <div class="flex flex-wrap items-center gap-2">
                            <a href="/experience" class="hover:text-amber-400">"EXPERIENCE BOARD"</a>
                            <span>"/"</span>
                            <span class="text-amber-400 font-bold uppercase">{badge.clone()}</span>
                        </div>
                        <div class="text-zinc-500 text-[10px]">
                            "FACILITY ANCHOR: "
                            <strong class="text-cyan-400 uppercase">{facility_id}</strong>
                        </div>
                    </div>

                    <VoxelPanel
                        material=VoxelPanelMaterial::Iron
                        title=format!("ENGINEERING MISSION // {}", badge.to_uppercase())
                        title_lamp=VoxelLampTone::Emerald
                    >
                        <div class="space-y-5">
                            <div class="flex flex-wrap items-center gap-2 pb-3 border-b border-[#252a36]">
                                <span class="font-pixel text-[8px] bg-[#d71d35] text-white px-2.5 py-0.5 uppercase">{badge.clone()}</span>
                                <span class="text-[11px] font-mono text-zinc-400 bg-[#121418] px-2 py-0.5 border border-[#2b3340]">
                                    {format!("{dur}s Guided Experience")}
                                </span>
                            </div>

                            <div class="space-y-2">
                                <h1 class="font-pixel text-xl sm:text-3xl text-white tracking-tight uppercase mc-text-shadow leading-snug">
                                    {title}
                                </h1>
                                <p class="text-xs sm:text-sm font-mono text-zinc-300 leading-relaxed max-w-4xl">{subtitle}</p>
                            </div>

                            <div class="mc-slot-box p-3 grid grid-cols-2 sm:grid-cols-4 gap-3 font-mono">
                                {metrics
                                    .into_iter()
                                    .map(|m| {
                                        let ml = m.get("label").and_then(Value::as_str).unwrap_or("").to_string();
                                        let mv = m.get("value").and_then(Value::as_str).unwrap_or("").to_string();
                                        let mp = m.get("provenance").and_then(Value::as_str).unwrap_or("").to_string();
                                        view! {
                                            <div class="space-y-0.5">
                                                <div class="text-[9px] text-zinc-400 uppercase truncate">{ml}</div>
                                                <div class="font-pixel text-xs sm:text-sm text-white">{mv}</div>
                                                <div class="text-[8px] text-emerald-400 truncate">{mp}</div>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </div>

                            <div class="bg-[#121418] border-l-3 border-[#d71d35] p-3 text-xs text-zinc-200 font-mono space-y-1">
                                <div class="text-[#d71d35] font-bold text-[10px] uppercase font-pixel">"RECRUITER EVALUATION:"</div>
                                <p class="leading-relaxed text-zinc-300">{takeaway}</p>
                            </div>

                            <div class="flex flex-wrap items-center gap-3 pt-2">
                                <VoxelButton variant=VoxelButtonVariant::Red href="/world">
                                    "LAUNCH 3D SHOWCASE"
                                </VoxelButton>
                                <VoxelButton variant=VoxelButtonVariant::Cyan href=format!("/experience/{slug_btn}/evidence")>
                                    "INSPECT 6-LAYER PROOF"
                                </VoxelButton>
                            </div>
                        </div>
                    </VoxelPanel>

                    <section aria-labelledby="steps-heading" class="space-y-4">
                        <div class="flex flex-wrap items-center justify-between gap-2 border-b-2 border-[#2b303c] pb-3">
                            <h2 id="steps-heading" class="font-pixel text-sm text-white uppercase">
                                "PRESENTATION SEQUENCE & PHASES"
                            </h2>
                            <span class="font-mono text-xs text-zinc-400">{format!("{} STRUCTURED STAGES", steps.len())}</span>
                        </div>

                        <div class="space-y-3">
                            {steps
                                .into_iter()
                                .map(|step| {
                                    let idx = step.get("index").and_then(Value::as_u64).unwrap_or(0);
                                    let phase = step.get("phase").and_then(Value::as_str).unwrap_or("").to_uppercase();
                                    let s_title = step.get("title").and_then(Value::as_str).unwrap_or("").to_string();
                                    let s_dur = step.get("durationSec").and_then(Value::as_u64).unwrap_or(15);
                                    let narrative = step.get("narrative").and_then(Value::as_str).unwrap_or("").to_string();
                                    let layer = step.get("associatedEvidenceLayer").and_then(Value::as_str).unwrap_or("problem").to_string();
                                    let details = step
                                        .get("technicalDetails")
                                        .and_then(Value::as_array)
                                        .map(|arr| arr.iter().filter_map(Value::as_str).map(ToString::to_string).collect::<Vec<_>>())
                                        .unwrap_or_default();
                                    let layer_href = format!("/experience/{slug}/evidence?layer={layer}");
                                    view! {
                                        <div class="voxel-panel-deepslate border-2 p-4 sm:p-5 space-y-3">
                                            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2 border-b border-[#252a36] pb-2">
                                                <div class="flex flex-wrap items-center gap-2">
                                                    <span class="font-pixel text-[9px] text-[#d71d35]">{format!("STEP {} •", idx + 1)}</span>
                                                    <span class="font-mono text-[9px] px-2 py-0.5 bg-[#121418] text-zinc-300 uppercase border border-[#2b3340]">{phase}</span>
                                                    <h3 class="font-pixel text-xs text-white">{s_title}</h3>
                                                </div>
                                                <span class="font-mono text-[10px] text-zinc-400">{format!("Duration: ~{s_dur}s")}</span>
                                            </div>
                                            <p class="text-xs font-mono text-zinc-300 leading-relaxed">{narrative}</p>
                                            <div class="grid grid-cols-1 md:grid-cols-3 gap-2 pt-1">
                                                {details
                                                    .into_iter()
                                                    .map(|d| {
                                                        view! {
                                                            <div class="mc-slot-box p-2 text-[11px] font-mono text-zinc-300 flex items-start gap-1.5">
                                                                <span class="text-cyan-400">">"</span>
                                                                <span>{d}</span>
                                                            </div>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                            <div class="pt-2 flex items-center justify-end">
                                                <a href=layer_href class="inline-flex items-center gap-1 font-mono text-xs text-cyan-400 hover:text-amber-400">
                                                    <span>{format!("View Layer Proof: {}", layer.to_uppercase())}</span>
                                                    <IconChevronRight class="w-3.5 h-3.5" />
                                                </a>
                                            </div>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </section>

                    {(!verified_files.is_empty()).then(|| {
                        view! {
                            <VoxelPanel material=VoxelPanelMaterial::Iron title="AUDITED SOURCE REPOSITORIES // VERIFIED COMMITS" title_lamp=VoxelLampTone::Emerald>
                                <div class="space-y-3">
                                    <VoxelBadge tone=VoxelBadgeTone::Emerald>"100% REPRODUCIBLE"</VoxelBadge>
                                    <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
                                        {verified_files
                                            .into_iter()
                                            .map(|f| {
                                                let file_name = f.get("fileName").and_then(Value::as_str).unwrap_or("").to_string();
                                                let repo_url = f.get("repoUrl").and_then(Value::as_str).unwrap_or("https://github.com/T-Bone47").to_string();
                                                let rel = f.get("relativePath").and_then(Value::as_str).unwrap_or("").to_string();
                                                let lines = f.get("lines").and_then(Value::as_str).unwrap_or("").to_string();
                                                let purpose = f.get("purpose").and_then(Value::as_str).unwrap_or("").to_string();
                                                view! {
                                                    <div class="mc-slot-box p-3 space-y-1">
                                                        <div class="flex items-center justify-between font-mono text-xs gap-2">
                                                            <span class="font-pixel text-[10px] text-white break-all">{file_name}</span>
                                                            <a href=repo_url target="_blank" rel="noopener noreferrer" class="text-cyan-400 hover:underline inline-flex items-center gap-1 text-[11px] shrink-0">
                                                                <span>"GitHub"</span>
                                                                <IconArrowUpRight class="w-3 h-3" />
                                                            </a>
                                                        </div>
                                                        <div class="text-[10px] font-mono text-zinc-400 break-all">{format!("{rel} ({lines})")}</div>
                                                        <p class="text-xs font-mono text-zinc-300 pt-0.5">{purpose}</p>
                                                    </div>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                </div>
                            </VoxelPanel>
                        }
                    })}
                </main>

                <PortfolioFooter />
            </div>
        }
        .into_any()
    }
}
