use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelLampTone, VoxelPanel, VoxelPanelMaterial,
};
use crate::pages::not_found::NotFoundPage;
use frontier_core::proofcast::{
    PresentationMode, ProofCastRole, compile_proofcast_story, get_available_proofcast_roles,
};
use frontier_core::roleforge::analyse_job_description;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

fn parse_role(slug: &str) -> Option<ProofCastRole> {
    match slug {
        "motorsport" => Some(ProofCastRole::Motorsport),
        "backend" => Some(ProofCastRole::Backend),
        "aiml" => Some(ProofCastRole::Aiml),
        "data" => Some(ProofCastRole::Data),
        "software" => Some(ProofCastRole::Software),
        _ => None,
    }
}

fn mode_label(mode: PresentationMode) -> &'static str {
    match mode {
        PresentationMode::Recruiter60s => "60s Recruiter Cut",
        PresentationMode::Showcase3m => "3m Showcase",
        PresentationMode::DirectorsCut => "Director's Cut",
    }
}

#[component]
pub fn ProofCastPage() -> impl IntoView {
    view! { <ProofCastPlayer role=ProofCastRole::Motorsport /> }
}

#[component]
pub fn ProofCastRolePage() -> impl IntoView {
    let params = use_params_map();
    move || {
        let role_slug = params.get().get("role").unwrap_or_default();
        match parse_role(&role_slug) {
            Some(role) => view! { <ProofCastPlayer role=role /> }.into_any(),
            None => view! { <NotFoundPage /> }.into_any(),
        }
    }
}

#[component]
fn ProofCastPlayer(role: ProofCastRole) -> impl IntoView {
    let active_role = RwSignal::new(role);
    let active_mode = RwSignal::new(PresentationMode::Recruiter60s);
    let is_playing = RwSignal::new(false);
    let current_time = RwSignal::new(0.0_f64);
    let is_inspecting = RwSignal::new(false);
    let jd_text = RwSignal::new(String::from(
        "Required: Python, FastAPI, TimescaleDB, telemetry streaming, and deterministic testing.",
    ));

    let story = Memo::new(move |_| compile_proofcast_story(active_role.get(), active_mode.get()));

    #[cfg(target_arch = "wasm32")]
    {
        use leptos::prelude::set_interval_with_handle;
        use std::time::Duration;
        if let Ok(handle) = set_interval_with_handle(
            move || {
                if !is_playing.try_get_untracked().unwrap_or(false) {
                    return;
                }
                let max_t = story
                    .try_get_untracked()
                    .map(|s| s.total_duration_seconds)
                    .unwrap_or(60.0);
                let _ = current_time.try_update(|t| {
                    let next = *t + 0.5;
                    if next >= max_t {
                        *t = max_t;
                        let _ = is_playing.try_set(false);
                    } else {
                        *t = next;
                    }
                });
            },
            Duration::from_millis(500),
        ) {
            on_cleanup(move || handle.clear());
        }
    }

    let jd_report = Memo::new(move |_| analyse_job_description(&jd_text.get()));

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="PROOFCAST: STANDBY"
                location="INTERACTIVE DOCUMENTARY PLAYER"
                badge_text="60S / 3M / DC"
                badge_label="SOURCE INSPECTOR"
                badge_href="/roleforge"
            />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap items-center gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Red>"DOCUMENTARY // PROOFCAST"</VoxelBadge>
                        <VoxelBadge tone=VoxelBadgeTone::Cyan>"PAUSE-TO-INSPECT SOURCE"</VoxelBadge>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "PROOFCAST DOCUMENTARY"
                    </h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300 max-w-3xl bg-black/40 p-3 border-l-2 border-red-500">
                        "Role-tailored engineering walkthroughs in 60s, 3m, and Director's Cut pacing. Pause on any chapter beat to inspect the underlying code snippet and repository commit reference."
                    </p>
                </header>

                <section class="flex flex-wrap gap-2">
                    <h2 class="sr-only">"Role Tracks and Modes"</h2>
                    {get_available_proofcast_roles()
                        .into_iter()
                        .map(|info| {
                            let r = info.role;
                            view! {
                                <a
                                    href=format!("/proofcast/{}", r.as_str())
                                    on:click=move |_| {
                                        let _ = active_role.try_set(r);
                                        let _ = current_time.try_set(0.0);
                                        let _ = is_playing.try_set(false);
                                    }
                                    class=move || if active_role.get() == r {
                                        "voxel-btn voxel-btn-gold px-3 py-1.5 text-[10px] font-pixel"
                                    } else {
                                        "voxel-btn px-3 py-1.5 text-[10px] font-pixel"
                                    }
                                >
                                    {info.label}
                                </a>
                            }
                        })
                        .collect_view()}
                </section>

                <div class="flex flex-wrap gap-2">
                    {[
                        PresentationMode::Recruiter60s,
                        PresentationMode::Showcase3m,
                        PresentationMode::DirectorsCut,
                    ]
                    .into_iter()
                    .map(|m| {
                        view! {
                            <button
                                type="button"
                                on:click=move |_| {
                                    let _ = active_mode.try_set(m);
                                    let _ = current_time.try_set(0.0);
                                    let _ = is_playing.try_set(false);
                                }
                                class=move || if active_mode.get() == m {
                                    "voxel-btn voxel-btn-cyan px-3 py-1.5 text-[10px] font-pixel"
                                } else {
                                    "voxel-btn px-3 py-1.5 text-[10px] font-pixel"
                                }
                            >
                                {mode_label(m)}
                            </button>
                        }
                    })
                    .collect_view()}
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 min-w-0">
                    {move || {
                        let st = story.get();
                        let t = current_time.get();
                        let active_idx = st
                            .beats
                            .iter()
                            .position(|b| t >= b.timestamp_start && t < b.timestamp_start + b.duration)
                            .unwrap_or_else(|| st.beats.len().saturating_sub(1));
                        let beat = st.beats.get(active_idx).cloned();
                        let story_title = st
                            .extra
                            .get("title")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("ProofCast Story")
                            .to_string();
                        let pct = if st.total_duration_seconds > 0.0 {
                            (t / st.total_duration_seconds * 100.0).clamp(0.0, 100.0)
                        } else {
                            0.0
                        };

                        view! {
                            <VoxelPanel
                                material=VoxelPanelMaterial::Carbon
                                title=story_title.clone()
                                title_lamp=VoxelLampTone::Emerald
                                class="lg:col-span-8 min-w-0"
                            >
                                <div class="space-y-4 font-mono">
                                    {beat.map(|b| {
                                        let btitle = b.extra.get("title").and_then(serde_json::Value::as_str).unwrap_or(&b.id).to_string();
                                        let narrative = b.extra.get("narrative").and_then(serde_json::Value::as_str).unwrap_or("").to_string();
                                        let proof_path = b.extra.get("evidenceProof").and_then(|p| p.get("filePath")).and_then(serde_json::Value::as_str).unwrap_or("").to_string();
                                        let proof_code = b.extra.get("evidenceProof").and_then(|p| p.get("codeSnippet")).and_then(serde_json::Value::as_str).unwrap_or("").to_string();
                                        view! {
                                            <div class="space-y-3">
                                                <div class="flex flex-wrap items-center justify-between gap-2">
                                                    <h2 class="font-pixel text-xs sm:text-sm text-amber-300 uppercase">{btitle}</h2>
                                                    <span class="text-[10px] text-cyan-300">{format!("Beat {} / {}", active_idx + 1, st.beats.len())}</span>
                                                </div>
                                                <p class="text-xs sm:text-sm text-zinc-200 leading-relaxed">{narrative}</p>
                                                <div class="w-full bg-[#1a1e26] h-2 border border-[#3f4756]">
                                                    <div class="bg-emerald-400 h-full" style=format!("width:{pct:.1}%")></div>
                                                </div>
                                                <div class="flex flex-wrap items-center gap-2">
                                                    <button
                                                        type="button"
                                                        data-testid="proofcast-play-btn"
                                                        on:click=move |_| {
                                                            let now = is_playing.get_untracked();
                                                            let _ = is_playing.try_set(!now);
                                                            if !now { let _ = is_inspecting.try_set(false); }
                                                        }
                                                        class="voxel-btn voxel-btn-emerald px-4 py-1.5 text-[10px] font-pixel"
                                                    >
                                                        {move || if is_playing.get() { "PAUSE" } else { "PLAY" }}
                                                    </button>
                                                    <button
                                                        type="button"
                                                        data-testid="proofcast-inspect-btn"
                                                        on:click=move |_| {
                                                            let _ = is_playing.try_set(false);
                                                            let _ = is_inspecting.try_update(|v| *v = !*v);
                                                        }
                                                        class="voxel-btn voxel-btn-cyan px-4 py-1.5 text-[10px] font-pixel"
                                                    >
                                                        "INSPECT SOURCE"
                                                    </button>
                                                    <span class="text-[10px] text-zinc-400" data-testid="proofcast-time">{format!("{t:.1}s / {:.0}s", st.total_duration_seconds)}</span>
                                                </div>
                                                {move || is_inspecting.get().then(|| view! {
                                                    <div class="p-3 bg-[#0b0d12] border border-cyan-500/50 space-y-2" data-testid="proofcast-source-panel">
                                                        <h3 class="font-pixel text-[10px] text-cyan-300 uppercase">{format!("Source Evidence: {proof_path}")}</h3>
                                                        <pre class="text-[11px] text-emerald-200 overflow-x-auto max-w-full whitespace-pre-wrap break-words">{proof_code.clone()}</pre>
                                                    </div>
                                                })}
                                            </div>
                                        }
                                    })}
                                    <div class="grid grid-cols-2 sm:grid-cols-3 gap-2 pt-2 border-t border-[#2d333d]">
                                        {st.beats.iter().enumerate().map(|(i, b)| {
                                            let start = b.timestamp_start;
                                            let title = b.extra.get("title").and_then(serde_json::Value::as_str).unwrap_or(&b.id).to_string();
                                            view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| {
                                                        let _ = current_time.try_set(start);
                                                        let _ = is_playing.try_set(false);
                                                    }
                                                    class=if i == active_idx {
                                                        "p-2 border border-amber-400 bg-amber-950/20 text-left text-[10px] text-white"
                                                    } else {
                                                        "p-2 border border-[#2d333d] bg-[#121418] text-left text-[10px] text-zinc-400 hover:text-white"
                                                    }
                                                >
                                                    <span class="block truncate">{format!("{}. {title}", i + 1)}</span>
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            </VoxelPanel>
                        }
                    }}

                    <VoxelPanel
                        material=VoxelPanelMaterial::Deepslate
                        title="JD EVIDENCE MATCHER"
                        title_lamp=VoxelLampTone::Amber
                        class="lg:col-span-4 min-w-0"
                    >
                        <div class="space-y-3 font-mono text-xs">
                            <h2 class="font-pixel text-[10px] text-white uppercase">"Quick Match"</h2>
                            <textarea
                                rows="5"
                                data-testid="proofcast-jd-input"
                                aria-label="Job description snippet"
                                class="w-full bg-[#0b0d12] border border-[#3f4756] p-2 text-zinc-200 text-[11px]"
                                prop:value=move || jd_text.get()
                                on:input=move |ev| { let _ = jd_text.try_set(event_target_value(&ev)); }
                            ></textarea>
                            {move || {
                                let rep = jd_report.get();
                                view! {
                                    <div class="space-y-2 text-[11px]">
                                        <div class="text-emerald-300">{format!("Direct: {} · Adjacent: {} · Gaps: {}", rep.direct.len(), rep.adjacent.len(), rep.gaps.len())}</div>
                                        <div class="text-zinc-400">{rep.limitation}</div>
                                    </div>
                                }
                            }}
                        </div>
                    </VoxelPanel>
                </div>
            </main>
            <PortfolioFooter />
        </div>
    }
}
