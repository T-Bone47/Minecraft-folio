use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelLampTone, VoxelPanel, VoxelPanelMaterial,
};
use frontier_core::live_pulse::get_live_pulse_snapshot;
use leptos::prelude::*;
use serde_json::Value;

fn field_str<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("-")
}

#[component]
pub fn ObservatoryPage() -> impl IntoView {
    let snap = get_live_pulse_snapshot();

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="SNAPSHOT: STATIC"
                location="REPOSITORY OBSERVATORY"
                badge_text="BUILD SNAPSHOT"
                badge_label=snap.fetched_at.clone()
                badge_href="/sourcecore"
            />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap items-center gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Cyan>"TELEMETRY // OBSERVATORY"</VoxelBadge>
                        <VoxelBadge tone=VoxelBadgeTone::Amber>{format!("SOURCE: {}", snap.source)}</VoxelBadge>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "REPOSITORY OBSERVATORY"
                    </h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300 max-w-3xl bg-black/40 p-3 border-l-2 border-cyan-400">
                        {format!(
                            "STATIC SNAPSHOT captured at {}. Displays {} tracked repositories and {} recorded passing tests. Zero uncached client-side GitHub API polling is performed at runtime. Note: the Minecraft-folio entry reflects the upstream main TypeScript baseline snapshot prior to this Rust branch.",
                            snap.fetched_at, snap.total_repositories, snap.total_passing_tests
                        )}
                    </p>
                </header>

                <div class="grid grid-cols-2 sm:grid-cols-4 gap-3 font-mono">
                    <div class="p-3 bg-[#121418] border border-[#2d333d]">
                        <div class="text-[9px] text-zinc-400 uppercase">"REPOSITORIES"</div>
                        <div class="font-pixel text-lg text-cyan-300 mt-1">{snap.total_repositories}</div>
                    </div>
                    <div class="p-3 bg-[#121418] border border-[#2d333d]">
                        <div class="text-[9px] text-zinc-400 uppercase">"SNAPSHOT TESTS"</div>
                        <div class="font-pixel text-lg text-emerald-300 mt-1">{snap.total_passing_tests}</div>
                    </div>
                    <div class="p-3 bg-[#121418] border border-[#2d333d]">
                        <div class="text-[9px] text-zinc-400 uppercase">"TIMELINE EVENTS"</div>
                        <div class="font-pixel text-lg text-amber-300 mt-1">{snap.recent_events.len()}</div>
                    </div>
                    <div class="p-3 bg-[#121418] border border-[#2d333d]">
                        <div class="text-[9px] text-zinc-400 uppercase">"INCIDENTS LOGGED"</div>
                        <div class="font-pixel text-lg text-white mt-1">{snap.incident_log.len()}</div>
                    </div>
                </div>

                <VoxelPanel
                    material=VoxelPanelMaterial::Carbon
                    title="TRACKED REPOSITORIES (STATIC SNAPSHOT)"
                    title_lamp=VoxelLampTone::Cyan
                >
                    <div class="space-y-3">
                        <h2 class="font-pixel text-[11px] text-white uppercase">
                            {format!("{} Repositories · Last Checked {}", snap.total_repositories, snap.fetched_at)}
                        </h2>
                        <div class="hidden md:block overflow-x-auto max-w-full">
                            <table class="w-full min-w-[640px] text-left font-mono text-xs border-collapse">
                                <thead>
                                    <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px] uppercase">
                                        <th class="py-2 pr-3">"Repository"</th>
                                        <th class="py-2 pr-3">"Language"</th>
                                        <th class="py-2 pr-3">"CI"</th>
                                        <th class="py-2 pr-3">"Latest Commit"</th>
                                        <th class="py-2">"Benchmark"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {snap.repositories.iter().map(|repo| {
                                        let name = field_str(repo, "fullName").to_string();
                                        let url = field_str(repo, "url").to_string();
                                        let lang = field_str(repo, "primaryLanguage").to_string();
                                        let ci = field_str(repo, "ciStatus").to_string();
                                        let sha = repo.get("lastCommit").and_then(|c| c.get("sha")).and_then(Value::as_str).unwrap_or("-").to_string();
                                        let bench = repo.get("verifiedBenchmark").and_then(|b| b.get("value")).and_then(Value::as_str).unwrap_or("-").to_string();
                                        view! {
                                            <tr class="border-b border-[#222730]">
                                                <td class="py-2 pr-3">
                                                    <a href=url target="_blank" rel="noopener noreferrer" class="text-cyan-300 hover:underline">{name}</a>
                                                </td>
                                                <td class="py-2 pr-3 text-zinc-300">{lang}</td>
                                                <td class="py-2 pr-3 text-emerald-300 uppercase">{ci}</td>
                                                <td class="py-2 pr-3 text-amber-300">{sha}</td>
                                                <td class="py-2 text-zinc-300">{bench}</td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                        <div class="md:hidden space-y-2.5 font-mono text-xs">
                            {snap.repositories.into_iter().map(|repo| {
                                let name = field_str(&repo, "fullName").to_string();
                                let url = field_str(&repo, "url").to_string();
                                let lang = field_str(&repo, "primaryLanguage").to_string();
                                let ci = field_str(&repo, "ciStatus").to_string();
                                let sha = repo.get("lastCommit").and_then(|c| c.get("sha")).and_then(Value::as_str).unwrap_or("-").to_string();
                                let bench = repo.get("verifiedBenchmark").and_then(|b| b.get("value")).and_then(Value::as_str).unwrap_or("-").to_string();
                                view! {
                                    <article class="p-3 bg-[#121418] border border-[#2d333d] space-y-2">
                                        <div class="flex flex-wrap items-center justify-between gap-2">
                                            <a href=url target="_blank" rel="noopener noreferrer" class="text-cyan-300 font-bold break-all hover:underline">{name}</a>
                                            <span class="px-1.5 py-0.5 border border-emerald-500/40 bg-emerald-950/40 text-emerald-300 text-[10px] uppercase shrink-0">{ci}</span>
                                        </div>
                                        <dl class="grid grid-cols-2 gap-x-3 gap-y-1.5 text-[11px]">
                                            <div>
                                                <dt class="text-[10px] text-zinc-400 uppercase">"Language"</dt>
                                                <dd class="text-zinc-200">{lang}</dd>
                                            </div>
                                            <div>
                                                <dt class="text-[10px] text-zinc-400 uppercase">"Latest Commit"</dt>
                                                <dd class="text-amber-300">{sha}</dd>
                                            </div>
                                            <div class="col-span-2">
                                                <dt class="text-[10px] text-zinc-400 uppercase">"Benchmark"</dt>
                                                <dd class="text-zinc-200 break-words">{bench}</dd>
                                            </div>
                                        </dl>
                                    </article>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </VoxelPanel>

                <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 min-w-0">
                    <VoxelPanel material=VoxelPanelMaterial::Deepslate title="RECENT ACTIVITY" title_lamp=VoxelLampTone::Emerald>
                        <div class="space-y-2 font-mono text-xs">
                            <h2 class="font-pixel text-[10px] text-white uppercase">"Snapshot Event Timeline"</h2>
                            {snap.recent_events.into_iter().map(|ev| {
                                let title = field_str(&ev, "title").to_string();
                                let repo = field_str(&ev, "repoName").to_string();
                                let ts = field_str(&ev, "timestamp").to_string();
                                view! {
                                    <div class="p-2.5 bg-[#121418] border border-[#2d333d] space-y-1">
                                        <div class="flex justify-between gap-2 text-[10px] text-zinc-400">
                                            <span class="text-cyan-300">{repo}</span>
                                            <span>{ts}</span>
                                        </div>
                                        <div class="text-zinc-200">{title}</div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    </VoxelPanel>

                    <VoxelPanel material=VoxelPanelMaterial::Deepslate title="INCIDENT TIMELINE" title_lamp=VoxelLampTone::Amber>
                        <div class="space-y-2 font-mono text-xs">
                            <h2 class="font-pixel text-[10px] text-white uppercase">"Recorded Incident Responses"</h2>
                            {snap.incident_log.into_iter().map(|inc| {
                                let title = field_str(&inc, "title").to_string();
                                let repo = field_str(&inc, "repo").to_string();
                                let date = field_str(&inc, "date").to_string();
                                let root_cause = field_str(&inc, "rootCause").to_string();
                                let exact_fix = field_str(&inc, "exactFix").to_string();
                                let mins = inc.get("resolutionTimeMinutes").and_then(Value::as_u64);
                                let verified = inc.get("verifiedInCi").and_then(Value::as_bool).unwrap_or(false);
                                let badge = match (verified, mins) {
                                    (true, Some(m)) => format!("VERIFIED · {m}m"),
                                    (true, None) => "VERIFIED".to_string(),
                                    (false, Some(m)) => format!("RECORDED · {m}m"),
                                    (false, None) => "RECORDED".to_string(),
                                };
                                view! {
                                    <div class="p-2.5 bg-[#121418] border border-[#2d333d] space-y-1.5">
                                        <div class="flex flex-wrap items-center justify-between gap-2 text-[10px] text-zinc-400">
                                            <span class="text-cyan-300">{format!("{repo} · {date}")}</span>
                                            <span class="text-emerald-300 uppercase">{badge}</span>
                                        </div>
                                        <div class="text-amber-300 font-bold">{title}</div>
                                        <div class="text-zinc-300 text-[11px] leading-snug">
                                            <strong class="text-zinc-400">"Cause: "</strong>{root_cause}
                                        </div>
                                        <div class="text-zinc-400 text-[11px] leading-snug">
                                            <strong class="text-emerald-400">"Fix: "</strong>{exact_fix}
                                        </div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    </VoxelPanel>
                </div>
            </main>
            <PortfolioFooter />
        </div>
    }
}
