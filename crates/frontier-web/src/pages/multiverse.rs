use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelButton, VoxelButtonVariant, VoxelLampTone, VoxelPanel,
    VoxelPanelMaterial, VoxelStatusLamp,
};
use crate::pages::not_found::NotFoundPage;
use frontier_core::handoff::PROJECT_HANDOFFS;
use frontier_core::multiverse::{
    INITIAL_LIVE_F1_DEMO_STATE, INITIAL_RACEMIND_DEMO_STATE, INITIAL_SENTINEL_DEMO_STATE,
    INITIAL_VYAPARPULSE_DEMO_STATE, MultiverseProject, commit_vyapar_transaction,
    evaluate_racemind_strategy, execute_sentinel_remediation, get_all_multiverse_projects,
    get_multiverse_project_by_slug, multiverse_evidence_records,
    parse_natural_language_transaction, reconcile_offline_queue, step_live_f1_replay,
};
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use serde_json::Value;

fn extra_str<'a>(p: &'a MultiverseProject, key: &str) -> &'a str {
    p.extra.get(key).and_then(Value::as_str).unwrap_or("")
}

fn extra_str_list(p: &MultiverseProject, key: &str) -> Vec<String> {
    p.extra
        .get(key)
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn val_str<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("-")
}

fn val_str_list(v: Option<&Value>, key: &str) -> Vec<String> {
    v.and_then(|obj| obj.get(key))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn simple_hash_tag(input: &str) -> String {
    let mut h: u32 = 2166136261;
    for b in input.bytes() {
        h ^= u32::from(b);
        h = h.wrapping_mul(16777619);
    }
    format!("{h:08x}")
}

#[component]
pub fn MultiversePage() -> impl IntoView {
    let projects = get_all_multiverse_projects();

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="PORTALS: 4 ACTIVE"
                location="MULTIVERSE GATEWAY"
                badge_text="4 REPOS"
                badge_label="6-LAYER PROOF"
                badge_href="/sourcecore"
            />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 sm:py-12 space-y-10 min-w-0">
                <section aria-labelledby="multiverse-hero-title">
                    <VoxelPanel
                        material=VoxelPanelMaterial::Standard
                        title="GATEWAY ARCHIVE // FOUR PRODUCTION SYSTEMS"
                        title_lamp=VoxelLampTone::Emerald
                    >
                        <div class="max-w-4xl space-y-4">
                            <div class="flex flex-wrap items-center gap-2">
                                <VoxelBadge tone=VoxelBadgeTone::Gold>
                                    "FRONTIER MULTIVERSE // PRODUCTION SYSTEMS BRIDGE"
                                </VoxelBadge>
                                <VoxelStatusLamp tone=VoxelLampTone::Emerald label="4 PORTALS ACTIVE" />
                            </div>
                            <h1
                                id="multiverse-hero-title"
                                class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase leading-snug"
                            >
                                "THE CONNECTED ENGINEERING UNIVERSE"
                            </h1>
                            <p class="font-mono text-xs sm:text-sm text-zinc-300 leading-relaxed max-w-3xl">
                                "Direct portals into four independent, commit-pinned software systems. Run deterministic Rust/WASM simulation slices, audit 6-layer mathematical evidence manifests, and inspect genuine source commits with zero fabricated metrics."
                            </p>
                            <div class="flex flex-wrap gap-3 pt-1">
                                <VoxelButton variant=VoxelButtonVariant::Gold href="/world">
                                    "EXPLORE IN 3D WORLD"
                                </VoxelButton>
                                <VoxelButton variant=VoxelButtonVariant::Cyan href="/sourcecore">
                                    "SOURCECORE VAULT"
                                </VoxelButton>
                                <VoxelButton variant=VoxelButtonVariant::Stone href="/handoff">
                                    "FRONTIER HANDOFF"
                                </VoxelButton>
                            </div>
                        </div>
                    </VoxelPanel>
                </section>

                <section class="space-y-4" aria-label="Project Portal Terminals">
                    <div class="flex flex-wrap items-center justify-between gap-2 border-b-2 border-[#2b303c] pb-3">
                        <h2 class="font-pixel text-sm sm:text-base text-white uppercase">
                            "VOXEL PROJECT PORTAL TERMINALS"
                        </h2>
                        <span class="font-mono text-xs text-zinc-400">
                            {format!("{} PRODUCTION REPOSITORIES", projects.len())}
                        </span>
                    </div>

                    <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 min-w-0">
                        {projects
                            .iter()
                            .map(|project| {
                                let name = extra_str(project, "name").to_string();
                                let category = extra_str(project, "category").to_uppercase();
                                let domain = extra_str(project, "domain").to_string();
                                let tagline = extra_str(project, "tagline").to_string();
                                let prov = extra_str(project, "provenance").replace('_', " ");
                                let border_style = format!("border-top-color: {};", project.theme_color);
                                let techs = extra_str_list(project, "technologies");
                                let portal_href = format!("/multiverse/{}", project.slug);
                                let eng_href = format!("/multiverse/{}/engineering", project.slug);
                                view! {
                                    <article
                                        class="voxel-panel-deepslate border-2 border-[#384050] p-5 sm:p-6 flex flex-col justify-between space-y-5 min-w-0"
                                        style=border_style
                                    >
                                        <div class="space-y-4 min-w-0">
                                            <div class="flex items-start justify-between gap-3 pb-3 border-b border-[#252a36] min-h-[52px]">
                                                <div class="min-w-0 flex-1">
                                                    <span class="font-pixel text-[9px] text-amber-400 uppercase block">{category}</span>
                                                    <span class="font-mono text-[11px] text-zinc-300 block truncate">{domain}</span>
                                                </div>
                                                <VoxelBadge tone=VoxelBadgeTone::Gold class="shrink-0 whitespace-nowrap">{if prov.is_empty() { "PINNED".to_string() } else { prov }}</VoxelBadge>
                                            </div>
                                            <div class="space-y-1.5">
                                                <h3 class="font-pixel text-sm sm:text-base text-white">{name}</h3>
                                                <p class="font-mono text-xs text-zinc-300 leading-relaxed">{tagline}</p>
                                            </div>
                                            <div class="mc-slot-box p-3 grid grid-cols-2 gap-3">
                                                {project
                                                    .key_metrics
                                                    .iter()
                                                    .take(4)
                                                    .map(|m| {
                                                        let verified = m.get("verified").and_then(Value::as_bool).unwrap_or(false);
                                                        view! {
                                                            <div class="space-y-0.5 min-w-0">
                                                                <div class="font-mono text-[9px] text-zinc-400 uppercase truncate">{val_str(m, "label").to_string()}</div>
                                                                <div class="font-pixel text-xs text-white truncate">{val_str(m, "value").to_string()}</div>
                                                                <div class=if verified {
                                                                    "font-mono text-[8px] text-emerald-300 truncate"
                                                                } else {
                                                                    "font-mono text-[8px] text-amber-300 truncate"
                                                                }>
                                                                    {val_str(m, "detail").to_string()}
                                                                </div>
                                                            </div>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                            <div class="flex flex-wrap gap-1.5">
                                                {techs.into_iter().take(6).map(|tech| view! {
                                                    <span class="mc-item-chip px-2 py-0.5 text-[10px] font-mono text-zinc-300">{tech}</span>
                                                }).collect_view()}
                                            </div>
                                        </div>
                                        <div class="pt-4 border-t border-[#202530] flex flex-wrap items-center justify-between gap-3">
                                            <VoxelButton variant=VoxelButtonVariant::Cyan href=portal_href>
                                                "LAUNCH PORTAL"
                                            </VoxelButton>
                                            <a
                                                href=eng_href
                                                class="font-pixel text-[9px] text-emerald-300 hover:text-amber-300 underline underline-offset-4"
                                            >
                                                "6-LAYER INSPECTOR"
                                            </a>
                                        </div>
                                    </article>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>

                <section aria-labelledby="multiverse-matrix-heading">
                    <VoxelPanel
                        material=VoxelPanelMaterial::Carbon
                        title="CROSS-PROJECT ARCHITECTURAL MATRIX // COMMIT LEVEL"
                        title_lamp=VoxelLampTone::Cyan
                    >
                        <div class="space-y-3 min-w-0">
                            <h2 id="multiverse-matrix-heading" class="font-pixel text-[11px] text-white uppercase">
                                "Pinned Repositories & Verification Targets"
                            </h2>
                            <div class="overflow-x-auto max-w-full">
                                <table class="w-full min-w-[680px] text-left font-mono text-xs border-collapse">
                                    <thead>
                                        <tr class="border-b-2 border-[#262c36] text-amber-400 font-pixel text-[9px]">
                                            <th class="p-3">"SYSTEM"</th>
                                            <th class="p-3">"CORE PROBLEM"</th>
                                            <th class="p-3">"KEY METRIC"</th>
                                            <th class="p-3">"TECHNOLOGIES"</th>
                                            <th class="p-3">"COMMIT SHA"</th>
                                        </tr>
                                    </thead>
                                    <tbody class="divide-y divide-[#1e232b]">
                                        {projects
                                            .iter()
                                            .map(|p| {
                                                let name = extra_str(p, "name").to_string();
                                                let tagline = extra_str(p, "tagline").to_string();
                                                let tech_str = extra_str_list(p, "technologies")
                                                    .into_iter()
                                                    .take(3)
                                                    .collect::<Vec<_>>()
                                                    .join(", ");
                                                let metric_txt = p
                                                    .key_metrics
                                                    .first()
                                                    .map(|m| format!("{}: {}", val_str(m, "label"), val_str(m, "value")))
                                                    .unwrap_or_else(|| "-".to_string());
                                                let short_sha: String = p.commit_sha.chars().take(10).collect();
                                                let commit_href = format!("{}/commit/{}", p.repository_url, p.commit_sha);
                                                let portal_href = format!("/multiverse/{}", p.slug);
                                                view! {
                                                    <tr class="hover:bg-[#141820]">
                                                        <td class="p-3 font-pixel text-[10px] text-white">
                                                            <a href=portal_href class="hover:text-amber-300">{name}</a>
                                                        </td>
                                                        <td class="p-3 text-zinc-300 max-w-xs">{tagline}</td>
                                                        <td class="p-3 text-emerald-300">{metric_txt}</td>
                                                        <td class="p-3 text-zinc-400">{tech_str}</td>
                                                        <td class="p-3 text-amber-300">
                                                            <a href=commit_href target="_blank" rel="noopener noreferrer" class="hover:underline">
                                                                {short_sha}
                                                            </a>
                                                        </td>
                                                    </tr>
                                                }
                                            })
                                            .collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    </VoxelPanel>
                </section>
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn MultiverseProjectPage() -> impl IntoView {
    let params = use_params_map();
    move || {
        let slug = params.get().get("slug").unwrap_or_default();
        let Some(project) = get_multiverse_project_by_slug(&slug) else {
            return view! { <NotFoundPage /> }.into_any();
        };
        let name = extra_str(project, "name").to_string();
        let tagline = extra_str(project, "tagline").to_string();
        let arch = extra_str(project, "architectureSummary").to_string();
        let prov = extra_str(project, "provenance").replace('_', " ");
        let prov_expl = extra_str(project, "provenanceExplanation").to_string();
        let short_sha: String = project.commit_sha.chars().take(10).collect();
        let commit_url = format!("{}/commit/{}", project.repository_url, project.commit_sha);
        let eng_href = format!("/multiverse/{}/engineering", project.slug);
        let pid = project.id.clone();

        view! {
            <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
                <PortfolioNav />
                <RedstoneStatusBar
                    status="PORTAL: ACTIVE"
                    location=name.clone()
                    badge_text=short_sha.clone()
                    badge_label="6-LAYER PROOF"
                    badge_href=eng_href.clone()
                />
                <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 space-y-6 min-w-0">
                    <nav class="flex flex-wrap items-center gap-3 font-mono text-xs text-zinc-400">
                        <a href="/multiverse" class="hover:text-amber-300">"<- All Portals"</a>
                        <span>"/"</span>
                        <span class="text-white">{name.clone()}</span>
                        <a href=eng_href.clone() class="ml-auto text-emerald-300 hover:underline">"Inspect 6-Layer Evidence ->"</a>
                    </nav>

                    <header class="space-y-3">
                        <div class="flex flex-wrap items-center gap-2">
                            <VoxelBadge tone=VoxelBadgeTone::Gold>{prov}</VoxelBadge>
                            <a href=commit_url target="_blank" rel="noopener noreferrer" class="font-mono text-[10px] text-cyan-300 border border-cyan-500/40 px-2 py-0.5 hover:underline">
                                {format!("commit {short_sha}")}
                            </a>
                        </div>
                        <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">{name}</h1>
                        <p class="font-mono text-xs sm:text-sm text-zinc-200 max-w-3xl">{tagline}</p>
                        <p class="font-mono text-xs text-zinc-400 max-w-3xl bg-black/40 p-3 border-l-2 border-amber-400">
                            {format!("{prov_expl} Architecture: {arch}")}
                        </p>
                    </header>

                    {match pid.as_str() {
                        "racemind" => view! { <RaceMindDemo /> }.into_any(),
                        "live-f1" => view! { <LiveF1Demo /> }.into_any(),
                        "sentinel" => view! { <SentinelDemo /> }.into_any(),
                        _ => view! { <VyaparPulseDemo /> }.into_any(),
                    }}

                    <div class="flex flex-wrap gap-3">
                        <VoxelButton variant=VoxelButtonVariant::Cyan href=eng_href>
                            "OPEN 6-LAYER INSPECTOR"
                        </VoxelButton>
                        <VoxelButton variant=VoxelButtonVariant::Stone href="/sourcecore">
                            "CHECK SOURCECORE VAULT"
                        </VoxelButton>
                        {match PROJECT_HANDOFFS
                            .iter()
                            .find(|h| h.project_id.as_str() == pid)
                        {
                            Some(_) => view! {
                                <VoxelButton variant=VoxelButtonVariant::Gold href=format!("/handoff/{pid}")>
                                    "PROJECT HANDOVER"
                                </VoxelButton>
                            }
                            .into_any(),
                            None => view! {
                                <VoxelButton variant=VoxelButtonVariant::Stone href="/handoff">
                                    "HANDOFF HUB (NO PACK FOR THIS REPO YET)"
                                </VoxelButton>
                            }
                            .into_any(),
                        }}
                    </div>
                </main>
                <PortfolioFooter />
            </div>
        }.into_any()
    }
}

#[component]
fn RaceMindDemo() -> impl IntoView {
    let state = RwSignal::new(INITIAL_RACEMIND_DEMO_STATE.clone());
    let evaluated = Memo::new(move |_| evaluate_racemind_strategy(&state.get()));

    view! {
        <VoxelPanel material=VoxelPanelMaterial::Carbon title="INTERACTIVE RACEMIND STRATEGY SLICE" title_lamp=VoxelLampTone::Redstone>
            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 font-mono text-xs min-w-0">
                <div class="lg:col-span-5 space-y-3 min-w-0">
                    <h2 class="font-pixel text-[11px] text-amber-300 uppercase">"Pit-Wall Parameters"</h2>
                    <label class="block space-y-1">
                        <span class="flex justify-between text-zinc-300">
                            <span>"Current Lap"</span>
                            <span class="text-cyan-300">{move || format!("{} / {}", state.get().current_lap, state.get().total_laps)}</span>
                        </span>
                        <input type="range" min="1" max="51" step="1" class="w-full accent-red-500"
                            prop:value=move || state.get().current_lap.to_string()
                            on:input=move |ev| {
                                if let Ok(v) = event_target_value(&ev).parse::<u32>() {
                                    let _ = state.try_update(|s| s.current_lap = v);
                                }
                            }
                        />
                    </label>
                    <label class="block space-y-1">
                        <span class="flex justify-between text-zinc-300">
                            <span>"Tyre Age (laps)"</span>
                            <span class="text-cyan-300">{move || state.get().current_tyre_age}</span>
                        </span>
                        <input type="range" min="1" max="45" step="1" class="w-full accent-amber-400"
                            prop:value=move || state.get().current_tyre_age.to_string()
                            on:input=move |ev| {
                                if let Ok(v) = event_target_value(&ev).parse::<u32>() {
                                    let _ = state.try_update(|s| s.current_tyre_age = v);
                                }
                            }
                        />
                    </label>
                    <label class="block space-y-1">
                        <span class="flex justify-between text-zinc-300">
                            <span>"Gap to P2 (sec)"</span>
                            <span class="text-cyan-300">{move || format!("{:.1}s", state.get().gap_to_p2)}</span>
                        </span>
                        <input type="range" min="0" max="28" step="0.2" class="w-full accent-cyan-400"
                            prop:value=move || state.get().gap_to_p2.to_string()
                            on:input=move |ev| {
                                if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                    let _ = state.try_update(|s| s.gap_to_p2 = v);
                                }
                            }
                        />
                    </label>
                    <label class="block space-y-1">
                        <span class="text-zinc-300">"Safety Car State"</span>
                        <select class="w-full bg-[#101216] border border-[#3f4756] p-1.5 text-zinc-100"
                            prop:value=move || state.get().safety_car_status.clone()
                            on:change=move |ev| {
                                let v = event_target_value(&ev);
                                let _ = state.try_update(|s| s.safety_car_status = v);
                            }
                        >
                            <option value="FULL_SAFETY_CAR">"FULL SAFETY CAR (12.5s loss)"</option>
                            <option value="VSC">"VSC (16.0s loss)"</option>
                            <option value="GREEN">"GREEN FLAG (22.0s loss)"</option>
                        </select>
                    </label>
                    <label class="block space-y-1">
                        <span class="text-zinc-300">"Candidate Strategy"</span>
                        <select class="w-full bg-[#101216] border border-[#3f4756] p-1.5 text-zinc-100"
                            prop:value=move || state.get().candidate_strategy.clone()
                            on:change=move |ev| {
                                let v = event_target_value(&ev);
                                let _ = state.try_update(|s| s.candidate_strategy = v);
                            }
                        >
                            <option value="BOX_FOR_SOFTS">"BOX FOR SOFTS"</option>
                            <option value="BOX_FOR_MEDIUMS">"BOX FOR MEDIUMS"</option>
                            <option value="BOX_FOR_HARDS">"BOX FOR HARDS"</option>
                            <option value="STAY_OUT">"STAY OUT"</option>
                        </select>
                    </label>
                </div>
                <div class="lg:col-span-7 space-y-4 min-w-0">
                    <h2 class="font-pixel text-[11px] text-emerald-300 uppercase">"Strategy Solver Verdict"</h2>
                    {move || {
                        let ev = evaluated.get();
                        view! {
                            <div class="space-y-3">
                                <div class="p-3 bg-[#121418] border-l-4 border-amber-400 text-amber-200 font-bold" data-testid="racemind-verdict">
                                    {ev.recommended_action}
                                </div>
                                <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
                                    <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                        <div class="text-[9px] text-zinc-400">"NET DELTA"</div>
                                        <div class="font-pixel text-sm text-emerald-300 mt-1">{format!("{:+.1}s", ev.net_race_time_delta_sec)}</div>
                                    </div>
                                    <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                        <div class="text-[9px] text-zinc-400">"PIT LOSS"</div>
                                        <div class="font-pixel text-sm text-cyan-300 mt-1">{format!("{:.1}s", ev.pit_loss_delta_sec)}</div>
                                    </div>
                                    <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                        <div class="text-[9px] text-zinc-400">"RE-ENTRY"</div>
                                        <div class="font-pixel text-sm text-white mt-1">{format!("P{} ({:+.1}s)", ev.reentry_position, ev.reentry_gap_sec)}</div>
                                    </div>
                                    <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                        <div class="text-[9px] text-zinc-400">"OVERTAKE %"</div>
                                        <div class="font-pixel text-sm text-amber-300 mt-1">{format!("{}%", ev.overtake_probability_percent)}</div>
                                    </div>
                                </div>
                                <p class="text-[11px] text-zinc-400">
                                    "Note: browser strategy slice uses simplified deterministic wear polynomials. For original pinned Python undercut.py execution, visit /sourcecore/racemind-undercut."
                                </p>
                            </div>
                        }
                    }}
                </div>
            </div>
        </VoxelPanel>
    }
}

#[component]
fn LiveF1Demo() -> impl IntoView {
    let state = RwSignal::new(INITIAL_LIVE_F1_DEMO_STATE.clone());
    let tick_seed = RwSignal::new(42_u32);

    view! {
        <VoxelPanel material=VoxelPanelMaterial::Carbon title="INTERACTIVE LIVE F1 REPLAY CONSOLE" title_lamp=VoxelLampTone::Cyan>
            <div class="space-y-4 font-mono text-xs min-w-0">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <h2 class="font-pixel text-[11px] text-cyan-300 uppercase">"Canonical Event Stream Replay"</h2>
                    <div class="flex flex-wrap gap-2">
                        <button
                            type="button"
                            on:click=move |_| {
                                let seed = tick_seed.get_untracked().wrapping_add(17);
                                let _ = tick_seed.try_set(seed);
                                let _ = state.try_update(|s| {
                                    s.is_playing = true;
                                    *s = step_live_f1_replay(s, 1.0, seed);
                                });
                            }
                            class="voxel-btn voxel-btn-cyan px-3 py-1.5 text-[10px] font-pixel"
                        >
                            "STEP +1S REPLAY"
                        </button>
                        <button
                            type="button"
                            on:click=move |_| {
                                let _ = state.try_update(|s| s.is_playing = !s.is_playing);
                            }
                            class="voxel-btn px-3 py-1.5 text-[10px] font-pixel"
                        >
                            {move || if state.get().is_playing { "PAUSE" } else { "RESUME" }}
                        </button>
                    </div>
                </div>
                {move || {
                    let s = state.get();
                    let pct = (s.current_event_index as f64 / s.total_canonical_events.max(1) as f64 * 100.0).clamp(0.0, 100.0);
                    view! {
                        <div class="space-y-3">
                            <div class="flex flex-wrap justify-between text-[11px] text-zinc-300">
                                <span>{format!("Event {} / {} ({:.1}%)", s.current_event_index, s.total_canonical_events, pct)}</span>
                                <span class="text-emerald-300">{format!("Stream rate: {:.0} ev/s", s.telemetry_stream_rate)}</span>
                            </div>
                            <div class="w-full h-2 bg-[#1a1e26] border border-[#3f4756]">
                                <div class="h-full bg-cyan-400" style=format!("width:{pct:.1}%")></div>
                            </div>
                            <div class="overflow-x-auto max-w-full">
                                <table class="w-full min-w-[480px] text-left border-collapse">
                                    <thead>
                                        <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px] uppercase">
                                            <th class="py-2 pr-3">"Pos"</th>
                                            <th class="py-2 pr-3">"Driver"</th>
                                            <th class="py-2 pr-3">"Gap"</th>
                                            <th class="py-2 pr-3">"Speed Trap"</th>
                                            <th class="py-2">"Event Latency"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {s.drivers.into_iter().map(|d| view! {
                                            <tr class="border-b border-[#222730]">
                                                <td class="py-1.5 pr-3 text-amber-300">{format!("P{}", d.position)}</td>
                                                <td class="py-1.5 pr-3 text-white font-bold">{d.driver_id}</td>
                                                <td class="py-1.5 pr-3 text-zinc-300">{format!("+{:.2}s", d.gap_to_leader)}</td>
                                                <td class="py-1.5 pr-3 text-cyan-300">{format!("{:.1} km/h", d.speed_trap_km_h)}</td>
                                                <td class="py-1.5 text-emerald-300">{format!("{:.2} ms", d.last_event_latency_ms)}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    }
                }}
            </div>
        </VoxelPanel>
    }
}

#[component]
fn SentinelDemo() -> impl IntoView {
    let state = RwSignal::new(INITIAL_SENTINEL_DEMO_STATE.clone());
    let step_seq = RwSignal::new(1_u32);

    view! {
        <VoxelPanel material=VoxelPanelMaterial::Carbon title="INTERACTIVE SENTINEL GOVERNANCE CONSOLE" title_lamp=VoxelLampTone::Amber>
            {move || {
                let s = state.get();
                view! {
                    <div class="space-y-4 font-mono text-xs min-w-0">
                        <div class="flex flex-wrap items-center justify-between gap-2">
                            <h2 class="font-pixel text-[11px] text-amber-300 uppercase">"Active Compliance Controls"</h2>
                            <span class="font-pixel text-sm text-emerald-300">{format!("SCORE: {:.1}%", s.governance_score)}</span>
                        </div>
                        <div class="grid grid-cols-1 md:grid-cols-3 gap-3">
                            {s.active_incidents.into_iter().map(|inc| {
                                let id = inc.id.clone();
                                let remediated = inc.status == "REMEDIATED";
                                view! {
                                    <div class="p-3 bg-[#121418] border border-[#2d333d] space-y-2 flex flex-col justify-between min-w-0">
                                        <div class="space-y-1">
                                            <div class="flex items-center justify-between gap-2">
                                                <span class="font-pixel text-[10px] text-white">{inc.id}</span>
                                                <span class=if remediated { "text-[9px] text-emerald-300" } else { "text-[9px] text-amber-300" }>{inc.status}</span>
                                            </div>
                                            <div class="text-[10px] text-cyan-300 break-all">{inc.control_code}</div>
                                            <p class="text-[11px] text-zinc-400">{inc.recommended_remediation}</p>
                                        </div>
                                        <button
                                            type="button"
                                            disabled=remediated
                                            on:click=move |_| {
                                                let n = step_seq.get_untracked();
                                                let _ = step_seq.try_set(n + 1);
                                                let ts = format!("03:10:{:02}", (n * 7) % 60);
                                                let _ = state.try_update(|cur| {
                                                    *cur = execute_sentinel_remediation(cur, &id, &ts);
                                                });
                                            }
                                            class=if remediated {
                                                "px-3 py-1.5 border border-emerald-600/40 bg-emerald-950/20 text-emerald-300 font-pixel text-[9px] opacity-70"
                                            } else {
                                                "voxel-btn voxel-btn-gold px-3 py-1.5 text-[9px] font-pixel"
                                            }
                                        >
                                            {if remediated { "CONTAINED" } else { "APPLY REMEDIATION" }}
                                        </button>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                        <div class="bg-[#0b0d12] border border-[#2d333d] p-3 space-y-1 text-[11px] text-emerald-300">
                            <h3 class="font-pixel text-[9px] text-zinc-400 uppercase">"Audit Log"</h3>
                            {s.remediation_audit_log.into_iter().map(|line| view! { <div class="break-words">{line}</div> }).collect_view()}
                        </div>
                    </div>
                }
            }}
        </VoxelPanel>
    }
}

#[component]
fn VyaparPulseDemo() -> impl IntoView {
    let state = RwSignal::new(INITIAL_VYAPARPULSE_DEMO_STATE.clone());
    let phrase = RwSignal::new(String::from("Sold 50 kg sugar to Sharma Traders at 44"));

    view! {
        <VoxelPanel material=VoxelPanelMaterial::Carbon title="INTERACTIVE OFFLINE-FIRST LEDGER DEMO" title_lamp=VoxelLampTone::Emerald>
            <div class="space-y-4 font-mono text-xs min-w-0">
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <h2 class="font-pixel text-[11px] text-emerald-300 uppercase">"Natural-Language Entry & Sync Queue"</h2>
                    <div class="flex flex-wrap gap-2">
                        <button
                            type="button"
                            on:click=move |_| {
                                let _ = state.try_update(|s| s.is_network_online = !s.is_network_online);
                            }
                            class="voxel-btn px-3 py-1.5 text-[10px] font-pixel"
                        >
                            {move || if state.get().is_network_online { "GO OFFLINE" } else { "GO ONLINE" }}
                        </button>
                        <button
                            type="button"
                            on:click=move |_| {
                                let _ = state.try_update(|s| *s = reconcile_offline_queue(s));
                            }
                            class="voxel-btn voxel-btn-emerald px-3 py-1.5 text-[10px] font-pixel"
                        >
                            "RECONCILE QUEUE"
                        </button>
                    </div>
                </div>
                <div class="flex flex-col sm:flex-row gap-2">
                    <input
                        type="text"
                        aria-label="Ledger entry description"
                        class="flex-1 min-w-0 bg-[#0b0d12] border border-[#3f4756] p-2 text-zinc-100"
                        prop:value=move || phrase.get()
                        on:input=move |ev| { let _ = phrase.try_set(event_target_value(&ev)); }
                    />
                    <button
                        type="button"
                        on:click=move |_| {
                            let text = phrase.get_untracked();
                            let parsed = parse_natural_language_transaction(&text);
                            let hash = simple_hash_tag(&text);
                            let _ = state.try_update(|s| {
                                *s = commit_vyapar_transaction(s, &parsed, "12:00:00", &hash);
                            });
                        }
                        class="voxel-btn voxel-btn-gold px-4 py-2 text-[10px] font-pixel shrink-0"
                    >
                        "PARSE & COMMIT"
                    </button>
                </div>
                {move || {
                    let s = state.get();
                    view! {
                        <div class="space-y-3">
                            <div class="flex flex-wrap gap-4 text-[11px]">
                                <span class=if s.is_network_online { "text-emerald-300" } else { "text-amber-300" }>
                                    {if s.is_network_online { "NETWORK: ONLINE" } else { "NETWORK: OFFLINE (QUEUING LOCALLY)" }}
                                </span>
                                <span class="text-cyan-300">{format!("Offline queue: {}", s.offline_queue_count)}</span>
                                <span class="text-zinc-300">{format!("Reconciled: {}", s.reconciled_count)}</span>
                            </div>
                            <div class="overflow-x-auto max-w-full">
                                <table class="w-full min-w-[540px] text-left border-collapse">
                                    <thead>
                                        <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px] uppercase">
                                            <th class="py-1.5 pr-2">"ID"</th>
                                            <th class="py-1.5 pr-2">"Type"</th>
                                            <th class="py-1.5 pr-2">"Entity"</th>
                                            <th class="py-1.5 pr-2">"Item"</th>
                                            <th class="py-1.5 pr-2">"Total"</th>
                                            <th class="py-1.5">"Sync"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {s.ledger_entries.into_iter().map(|e| view! {
                                            <tr class="border-b border-[#222730]">
                                                <td class="py-1.5 pr-2 text-amber-300">{e.id.unwrap_or_default()}</td>
                                                <td class="py-1.5 pr-2 text-zinc-300">{e.entry_type.unwrap_or_default()}</td>
                                                <td class="py-1.5 pr-2 text-white">{e.entity.unwrap_or_default()}</td>
                                                <td class="py-1.5 pr-2 text-zinc-300">{e.item.unwrap_or_default()}</td>
                                                <td class="py-1.5 pr-2 text-cyan-300">{format!("{:.2}", e.total_amount.unwrap_or(0.0))}</td>
                                                <td class="py-1.5 text-emerald-300">{e.sync_status.unwrap_or_default()}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    }
                }}
            </div>
        </VoxelPanel>
    }
}

#[component]
pub fn MultiverseEngineeringPage() -> impl IntoView {
    let params = use_params_map();
    let active_tab = RwSignal::new(String::from("problem"));

    move || {
        let slug = params.get().get("slug").unwrap_or_default();
        let Some(project) = get_multiverse_project_by_slug(&slug) else {
            return view! { <NotFoundPage /> }.into_any();
        };
        let Some(ev) = multiverse_evidence_records().get(&project.id) else {
            return view! { <NotFoundPage /> }.into_any();
        };
        let name = extra_str(project, "name").to_string();
        let tabs = [
            ("problem", "1. Problem"),
            ("architecture", "2. Architecture"),
            ("algorithms", "3. Algorithms"),
            ("benchmarks", "4. Benchmarks"),
            ("tradeoffs", "5. Trade-offs"),
            ("sourceFiles", "6. Source Files"),
        ];

        view! {
            <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
                <PortfolioNav />
                <RedstoneStatusBar
                    status="INSPECTOR: 6 LAYERS"
                    location=name.clone()
                    badge_text="AUDIT"
                    badge_label="RETURN PORTAL"
                    badge_href=format!("/multiverse/{}", project.slug)
                />
                <main id="main-content" class="flex-1 w-full max-w-6xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                    <nav class="flex flex-wrap items-center gap-3 font-mono text-xs text-zinc-400">
                        <a href="/multiverse" class="hover:text-amber-300">"<- Multiverse"</a>
                        <span>"/"</span>
                        <a href=format!("/multiverse/{}", project.slug) class="hover:text-cyan-300">{name.clone()}</a>
                        <span>"/"</span>
                        <span class="text-emerald-300">"6-Layer Engineering Inspector"</span>
                    </nav>
                    <header class="space-y-2">
                        <VoxelBadge tone=VoxelBadgeTone::Emerald>"6-LAYER MATHEMATICAL EVIDENCE"</VoxelBadge>
                        <h1 class="font-pixel text-xl sm:text-2xl text-white mc-text-shadow uppercase">{format!("{name} // ENGINEERING")}</h1>
                    </header>
                    <div class="flex flex-wrap gap-2">
                        {tabs.into_iter().map(|(tid, label)| {
                            let tid_set = tid.to_string();
                            let tid_cmp = tid.to_string();
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| { let _ = active_tab.try_set(tid_set.clone()); }
                                    class=move || if active_tab.get() == tid_cmp {
                                        "voxel-btn voxel-btn-gold px-3 py-1.5 text-[10px] font-pixel"
                                    } else {
                                        "voxel-btn px-3 py-1.5 text-[10px] font-pixel"
                                    }
                                >
                                    {label}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                    {move || {
                        let tab = active_tab.get();
                        let section = ev.get(&tab);
                        let stitle = section.and_then(|s| s.get("title")).and_then(Value::as_str).unwrap_or("Evidence Layer").to_string();
                        let body = match tab.as_str() {
                            "problem" => {
                                let obj = section.and_then(|s| s.get("objective")).and_then(Value::as_str).unwrap_or("").to_string();
                                let constraints = val_str_list(section, "engineeringConstraints");
                                let invariants = val_str_list(section, "invariants");
                                view! {
                                    <div class="space-y-4 font-mono text-xs">
                                        <p class="text-zinc-200 leading-relaxed">{obj}</p>
                                        <div>
                                            <h3 class="font-pixel text-[10px] text-amber-300 uppercase mb-2">"Engineering Constraints"</h3>
                                            <ul class="list-disc pl-5 space-y-1 text-zinc-300">
                                                {constraints.into_iter().map(|c| view! { <li>{c}</li> }).collect_view()}
                                            </ul>
                                        </div>
                                        <div>
                                            <h3 class="font-pixel text-[10px] text-emerald-300 uppercase mb-2">"System Invariants"</h3>
                                            <ul class="list-disc pl-5 space-y-1 text-emerald-200">
                                                {invariants.into_iter().map(|c| view! { <li>{c}</li> }).collect_view()}
                                            </ul>
                                        </div>
                                    </div>
                                }.into_any()
                            }
                            "architecture" => {
                                let ascii = section.and_then(|s| s.get("asciiDiagram")).and_then(Value::as_str).unwrap_or("").to_string();
                                let flow = val_str_list(section, "dataFlow");
                                view! {
                                    <div class="space-y-4 font-mono text-xs">
                                        <pre class="bg-[#0b0d12] border border-[#2d333d] p-3 text-[10px] text-cyan-200 overflow-x-auto max-w-full">{ascii}</pre>
                                        <ol class="list-decimal pl-5 space-y-1 text-zinc-300">
                                            {flow.into_iter().map(|f| view! { <li>{f}</li> }).collect_view()}
                                        </ol>
                                    </div>
                                }.into_any()
                            }
                            "algorithms" => {
                                let desc = section.and_then(|s| s.get("description")).and_then(Value::as_str).unwrap_or("").to_string();
                                let formula = section.and_then(|s| s.get("mathFormulaLatex")).and_then(Value::as_str).unwrap_or("").to_string();
                                let code = section.and_then(|s| s.get("codeSnippet")).and_then(|c| c.get("code")).and_then(Value::as_str).unwrap_or("").to_string();
                                view! {
                                    <div class="space-y-4 font-mono text-xs">
                                        <p class="text-zinc-200">{desc}</p>
                                        <div class="p-3 bg-[#101216] border border-amber-500/40 text-amber-200 break-words">{formula}</div>
                                        <pre class="bg-[#0b0d12] border border-[#2d333d] p-3 text-[11px] text-emerald-200 overflow-x-auto max-w-full whitespace-pre-wrap break-words">{code}</pre>
                                    </div>
                                }.into_any()
                            }
                            "benchmarks" => {
                                let summary = section.and_then(|s| s.get("benchmarkSummary")).and_then(Value::as_str).unwrap_or("").to_string();
                                let metrics = section.and_then(|s| s.get("metrics")).and_then(Value::as_array).cloned().unwrap_or_default();
                                view! {
                                    <div class="space-y-4 font-mono text-xs">
                                        <p class="text-zinc-200">{summary}</p>
                                        <div class="overflow-x-auto max-w-full">
                                            <table class="w-full min-w-[460px] text-left border-collapse">
                                                <thead>
                                                    <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px]">
                                                        <th class="py-2 pr-2">"Metric"</th>
                                                        <th class="py-2 pr-2">"Target"</th>
                                                        <th class="py-2 pr-2">"Measured"</th>
                                                        <th class="py-2">"Status"</th>
                                                    </tr>
                                                </thead>
                                                <tbody>
                                                    {metrics.into_iter().map(|m| view! {
                                                        <tr class="border-b border-[#222730]">
                                                            <td class="py-2 pr-2 text-white">{val_str(&m, "name").to_string()}</td>
                                                            <td class="py-2 pr-2 text-zinc-400">{val_str(&m, "target").to_string()}</td>
                                                            <td class="py-2 pr-2 text-cyan-300">{val_str(&m, "measured").to_string()}</td>
                                                            <td class="py-2 text-emerald-300">{val_str(&m, "status").to_string()}</td>
                                                        </tr>
                                                    }).collect_view()}
                                                </tbody>
                                            </table>
                                        </div>
                                    </div>
                                }.into_any()
                            }
                            _ => {
                                let raw = serde_json::to_string_pretty(section.unwrap_or(&Value::Null)).unwrap_or_default();
                                view! {
                                    <pre class="bg-[#0b0d12] border border-[#2d333d] p-3 font-mono text-[11px] text-zinc-200 overflow-x-auto max-w-full whitespace-pre-wrap break-words">{raw}</pre>
                                }.into_any()
                            }
                        };
                        view! {
                            <VoxelPanel material=VoxelPanelMaterial::Carbon title=stitle.clone() title_lamp=VoxelLampTone::Cyan>
                                <div class="space-y-3 min-w-0">
                                    <h2 class="font-pixel text-xs text-white uppercase">{stitle}</h2>
                                    {body}
                                </div>
                            </VoxelPanel>
                        }
                    }}
                </main>
                <PortfolioFooter />
            </div>
        }.into_any()
    }
}
