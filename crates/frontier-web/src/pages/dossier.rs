use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use frontier_core::dossier::{DossierProfile, dossier_profiles, get_candidate_dossier};
use frontier_data::{EDUCATION, HIRING_FACTS};
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use serde_json::Value;

const TRACK_OPTIONS: &[(&str, &str)] = &[
    ("motorsport", "MOTORSPORT / SIMULATION"),
    ("systems", "DISTRIBUTED SYSTEMS"),
    ("aiml", "APPLIED AI / ML EVAL"),
    ("architect", "STAFF SYSTEMS ARCHITECT"),
];

fn normalize_track(raw: Option<&str>) -> String {
    let profiles = dossier_profiles();
    if let Some(t) = raw.map(str::trim)
        && profiles.contains_key(t)
    {
        return t.to_string();
    }
    "motorsport".to_string()
}

fn json_str_list(obj: &serde_json::Map<String, Value>, key: &str) -> Vec<String> {
    obj.get(key)
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn json_nested_str_list(profile: &DossierProfile, parent: &str, child: &str) -> Vec<String> {
    profile
        .extra
        .get(parent)
        .and_then(Value::as_object)
        .map(|obj| json_str_list(obj, child))
        .unwrap_or_default()
}

fn json_nested_str(profile: &DossierProfile, parent: &str, child: &str) -> String {
    profile
        .extra
        .get(parent)
        .and_then(Value::as_object)
        .and_then(|obj| obj.get(child))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

#[component]
pub fn DossierPage() -> impl IntoView {
    let query = use_query_map();
    let initial = normalize_track(query.get_untracked().get("track").as_deref());
    let active_track = RwSignal::new(initial);
    let copied = RwSignal::new(false);

    #[cfg(target_arch = "wasm32")]
    {
        Effect::new(move |_| {
            let q = query.get();
            if let Some(raw) = q.get("track") {
                let norm = normalize_track(Some(&raw));
                if active_track.try_get_untracked().as_deref() != Some(norm.as_str()) {
                    let _ = active_track.try_set(norm);
                }
            }
        });
    }

    let education = &*EDUCATION;
    let location = HIRING_FACTS
        .iter()
        .find(|f| f.label == "Based in")
        .map(|f| f.value.as_str())
        .unwrap_or("Trichy, Tamil Nadu, India");

    let on_print = move |_| {
        #[cfg(target_arch = "wasm32")]
        crate::pages::trigger_print();
    };

    let on_copy_blurb = move |_| {
        let track = active_track.get_untracked();
        let dossier = get_candidate_dossier(Some(&track));
        let profile = &dossier.profile;
        let metrics_text = profile
            .key_metrics
            .iter()
            .map(|m| {
                format!(
                    "• {}: {} ({}) [{}]",
                    m.label, m.value, m.subtext, m.verification_level
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let projects_text = profile
            .featured_projects
            .iter()
            .map(|p| {
                format!(
                    "• {} [Commit: {}]: Invariants: {}",
                    p.name,
                    p.commit_sha,
                    p.key_invariants.join(", ")
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let blurb = format!(
            "=== HIRING COMMITTEE EXECUTIVE BRIEFING ===\nCandidate: {}\nTarget Role: {}\nCanonical: {}\nGitHub: {}\n\nEXECUTIVE SUMMARY:\n{}\n\nMETRICS:\n{metrics_text}\n\nPROJECTS:\n{projects_text}",
            dossier.candidate_name,
            profile.title,
            dossier.canonical_origin,
            dossier.github_profile,
            profile.executive_summary
        );

        #[cfg(target_arch = "wasm32")]
        {
            wasm_bindgen_futures::spawn_local(async move {
                if crate::pages::copy_text_to_clipboard(&blurb).await {
                    let _ = copied.try_set(true);
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (&blurb, &copied);
    };

    let on_download_json = move |_| {
        let track = active_track.get_untracked();
        let dossier = get_candidate_dossier(Some(&track));
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            if let Ok(json_str) = serde_json::to_string_pretty(&dossier)
                && let Some(doc) = web_sys::window().and_then(|w| w.document())
                && let Ok(el) = doc.create_element("a")
                && let Ok(anchor) = el.dyn_into::<web_sys::HtmlAnchorElement>()
            {
                let encoded = js_sys::encode_uri_component(&json_str);
                anchor.set_href(&format!("data:text/json;charset=utf-8,{encoded}"));
                anchor.set_download(&format!("Asish_Oliver_M_Hiring_Dossier_{track}.json"));
                if let Some(body) = doc.body() {
                    let _ = body.append_child(&anchor);
                    anchor.click();
                    anchor.remove();
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = &dossier;
    };

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-[#f4f4f5] font-sans selection:bg-[#ff8000] selection:text-black print:bg-white print:text-black">
            <div class="print:hidden">
                <PortfolioNav />
                <RedstoneStatusBar
                    status="DOSSIER: HIRING COMMITTEE BRIEFING ACTIVE"
                    location="EXECUTIVE 2-PAGE PACKET"
                    badge_text="RECRUITER"
                    badge_label="FAST TRACK"
                    badge_href="/recruiter"
                />
            </div>

            <main id="main-content" class="flex-1 max-w-5xl w-full mx-auto px-4 sm:px-6 py-8 sm:py-12 print:p-0 print:m-0 print:max-w-none min-w-0 max-w-full overflow-x-hidden">
                <div class="space-y-8 font-mono print:space-y-0 print:p-0 min-w-0 max-w-full overflow-x-hidden">
                    <div class="print:hidden bg-[#18191E] border-4 border-[#262A31] p-4 sm:p-6 shadow-[0_6px_0_#0D0E12] space-y-4">
                        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b-2 border-[#262A31] pb-4">
                            <div class="min-w-0">
                                <div class="inline-flex items-center gap-2 px-2.5 py-1 bg-emerald-950 border border-emerald-500 text-emerald-400 font-pixel text-[9px] uppercase mc-text-shadow">
                                    <span>"RECRUITER & HIRING COMMITTEE TOOLKIT"</span>
                                </div>
                                <h1 class="font-pixel text-xl sm:text-2xl text-white uppercase tracking-wide mt-2 break-words">
                                    "1-CLICK EXECUTIVE DOSSIER"
                                </h1>
                                <p class="text-xs text-zinc-400 mt-1 max-w-2xl">
                                    "Print or export an authoritative, 2-page candidate briefing packet containing production metrics, commit-level verification, mathematical derivations, and committee recommendations."
                                </p>
                            </div>

                            <div class="flex flex-wrap items-center gap-2 shrink-0">
                                <button type="button" on:click=on_print class="voxel-btn voxel-btn-gold px-4 py-2.5 text-xs shadow-lg">
                                    "PRINT / SAVE PDF"
                                </button>
                                <button type="button" on:click=on_copy_blurb class="voxel-btn px-3 py-2.5 text-xs">
                                    {move || if copied.get() { "COPIED BLURB" } else { "COPY ATS BLURB" }}
                                </button>
                                <button type="button" on:click=on_download_json class="voxel-btn px-3 py-2.5 text-xs">
                                    "JSON"
                                </button>
                            </div>
                        </div>

                        <div class="space-y-2">
                            <span class="font-pixel text-[10px] text-zinc-400 uppercase tracking-wider block">
                                "SELECT COMMITTEE TARGET ROLE:"
                            </span>
                            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2">
                                {TRACK_OPTIONS
                                    .iter()
                                    .map(|(id, label)| {
                                        let id_click = (*id).to_string();
                                        let id_cls = (*id).to_string();
                                        let id_aria = (*id).to_string();
                                        view! {
                                            <button
                                                type="button"
                                                data-track-btn=*id
                                                aria-pressed=move || if active_track.get() == id_aria { "true" } else { "false" }
                                                on:click=move |_| {
                                                    let next = id_click.clone();
                                                    active_track.set(next.clone());
                                                    copied.set(false);
                                                    #[cfg(target_arch = "wasm32")]
                                                    crate::pages::replace_query_param("track", &next);
                                                }
                                                class=move || {
                                                    if active_track.get() == id_cls {
                                                        "p-2.5 text-left border-2 transition-all bg-[#252830] border-[#00d2be] text-white shadow-[0_2px_0_#00d2be]"
                                                    } else {
                                                        "p-2.5 text-left border-2 transition-all bg-[#141519] border-[#2B2E37] text-zinc-400 hover:text-zinc-200 hover:border-zinc-500"
                                                    }
                                                }
                                            >
                                                <div class="font-pixel text-[10px] text-zinc-400">"TRACK"</div>
                                                <div class="font-pixel text-[11px] text-white uppercase mt-0.5 break-words">{*label}</div>
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                    </div>

                    {move || {
                        let track = active_track.get();
                        let dossier = get_candidate_dossier(Some(&track));
                        let profile = dossier.profile;
                        let primary_stack = json_nested_str_list(&profile, "coreCompetencies", "primaryStack");
                        let systems_arch = json_nested_str_list(&profile, "coreCompetencies", "systemsArchitecture");
                        let domain_math = json_nested_str_list(&profile, "coreCompetencies", "mathematicalModeling");
                        let reliability_qa = json_nested_str_list(&profile, "coreCompetencies", "reliabilityAndQA");
                        let rec_level = json_nested_str(&profile, "hiringCommitteeRationale", "recommendedLevel");
                        let tech_mat = json_nested_str(&profile, "hiringCommitteeRationale", "technicalMaturity");
                        let exec_speed = json_nested_str(&profile, "hiringCommitteeRationale", "executionSpeed");
                        let diff = json_nested_str(&profile, "hiringCommitteeRationale", "domainDifferentiation");
                        let invariants = profile
                            .extra
                            .get("architecturalInvariants")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();

                        view! {
                            <div class="dossier-document max-w-4xl mx-auto space-y-8 print:space-y-0 print:max-w-none min-w-0">
                                // Page 1
                                <section class="dossier-page page-1 bg-[#101115] border-4 border-[#262A31] p-4 sm:p-8 space-y-6 shadow-2xl print:bg-white print:text-black print:border-2 print:border-black print:shadow-none print:p-6 print:m-0 min-w-0 max-w-full overflow-x-hidden">
                                    <div class="flex flex-col sm:flex-row sm:items-start justify-between gap-4 border-b-2 border-[#262A31] print:border-black pb-4 min-w-0">
                                        <div class="min-w-0">
                                            <div class="inline-flex items-center gap-1.5 px-2 py-0.5 bg-black text-[#00d2be] border border-[#00d2be] print:border-black print:text-black print:bg-transparent font-pixel text-[9px] uppercase max-w-full">
                                                <span class="truncate">"CONFIDENTIAL CANDIDATE DOSSIER · V2.0"</span>
                                            </div>
                                            <h2 class="font-pixel text-xl sm:text-3xl text-white print:text-black uppercase tracking-wide mt-2 break-words">
                                                {dossier.candidate_name.clone()}
                                            </h2>
                                            <div class="font-pixel text-xs text-yellow-400 print:text-black uppercase mt-0.5 break-words">
                                                {profile.title.clone()}
                                            </div>
                                            <div class="text-[11px] text-zinc-400 print:text-zinc-700 mt-1 break-words">
                                                {format!("{} — {} • {}", education.program, education.institution, location)}
                                            </div>
                                        </div>

                                        <div class="text-left sm:text-right text-[10px] space-y-1 min-w-0 sm:shrink-0">
                                            <div class="font-pixel text-[9px] text-emerald-400 print:text-black uppercase">
                                                "AUTHORITATIVE STATUS: VERIFIED"
                                            </div>
                                            <div class="text-zinc-400 print:text-black break-all">
                                                "GitHub: "
                                                <a href=dossier.github_profile.clone() target="_blank" rel="noopener noreferrer" class="text-[#00d2be] print:text-black underline">
                                                    {dossier.github_profile.clone()}
                                                </a>
                                            </div>
                                            <div class="text-zinc-400 print:text-black break-all">
                                                {format!("Canonical: {}", dossier.canonical_origin)}
                                            </div>
                                        </div>
                                    </div>

                                    <div class="space-y-2">
                                        <span class="font-pixel text-[10px] text-zinc-400 print:text-black uppercase tracking-wider block">
                                            "EXECUTIVE HIRING SUMMARY"
                                        </span>
                                        <p class="text-xs text-zinc-300 print:text-black leading-relaxed bg-[#15161A] print:bg-zinc-100 p-3.5 border border-[#2B2E37] print:border-black break-words">
                                            {profile.executive_summary.clone()}
                                        </p>
                                    </div>

                                    <div class="space-y-2">
                                        <span class="font-pixel text-[10px] text-zinc-400 print:text-black uppercase tracking-wider block">
                                            "VERIFIED PRODUCTION METRICS & BOUNDS"
                                        </span>
                                        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2.5">
                                            {profile
                                                .key_metrics
                                                .into_iter()
                                                .map(|m| {
                                                    view! {
                                                        <div class="bg-[#15161A] print:bg-white border-2 border-[#262A31] print:border-black p-3 space-y-1 min-w-0">
                                                            <span class="text-zinc-500 print:text-zinc-700 block text-[9px] font-pixel uppercase break-words">{m.label}</span>
                                                            <div class="font-pixel text-sm sm:text-base text-yellow-400 print:text-black break-words">{m.value}</div>
                                                            <div class="text-[10px] text-zinc-400 print:text-zinc-600 leading-tight break-words">{m.subtext}</div>
                                                            <div class="text-[8px] font-pixel text-cyan-300 print:text-black pt-0.5 break-all">{m.verification_level}</div>
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    </div>

                                    <div class="space-y-2">
                                        <span class="font-pixel text-[10px] text-zinc-400 print:text-black uppercase tracking-wider block">
                                            "CANONICAL DELIVERABLES & REPOSITORY AUDIT"
                                        </span>
                                        <div class="space-y-2.5">
                                            {profile
                                                .featured_projects
                                                .into_iter()
                                                .map(|p| {
                                                    let role_sum = p.extra.get("roleSummary").and_then(Value::as_str).unwrap_or("").to_string();
                                                    let impact = json_str_list(&p.extra, "impactMetrics").join(" • ");
                                                    let invs = p.key_invariants.join(" • ");
                                                    view! {
                                                        <div class="bg-[#15161A] print:bg-white border border-[#2B2E37] print:border-black p-3 space-y-1.5 min-w-0">
                                                            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2 min-w-0">
                                                                <div class="flex flex-wrap items-center gap-2 min-w-0">
                                                                    <span class="font-pixel text-xs text-white print:text-black uppercase break-words">{p.name}</span>
                                                                    <span class="text-[9px] font-pixel text-sky-400 print:text-black px-1.5 py-0.5 bg-sky-950/60 print:bg-zinc-200 border border-sky-600 print:border-black shrink-0">
                                                                        {format!("{}-LAYER EVIDENCE", p.evidence_layer_count)}
                                                                    </span>
                                                                </div>
                                                                <span class="text-[9px] font-mono text-zinc-400 print:text-black break-all min-w-0">
                                                                    "SHA: "
                                                                    <code>{p.commit_sha}</code>
                                                                </span>
                                                            </div>
                                                            <p class="text-[11px] text-zinc-300 print:text-black leading-snug break-words">{role_sum}</p>
                                                            <div class="flex flex-col sm:flex-row sm:flex-wrap gap-x-4 gap-y-1 text-[10px] text-zinc-400 print:text-zinc-700 pt-1 border-t border-[#22242B] print:border-zinc-300 min-w-0">
                                                                <div class="break-words"><strong class="text-zinc-500 print:text-black">"Metrics: "</strong>{impact}</div>
                                                                <div class="break-words"><strong class="text-zinc-500 print:text-black">"Invariants: "</strong>{invs}</div>
                                                            </div>
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    </div>

                                    <div class="space-y-2">
                                        <span class="font-pixel text-[10px] text-zinc-400 print:text-black uppercase tracking-wider block">
                                            "TECHNICAL COMPETENCY INVENTORY"
                                        </span>
                                        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2 text-[11px]">
                                            <div class="bg-[#15161A] print:bg-white border border-[#2B2E37] print:border-black p-2.5 space-y-1 min-w-0">
                                                <span class="font-pixel text-[9px] text-[#00d2be] print:text-black uppercase block">"PRIMARY STACK"</span>
                                                <div class="space-y-0.5 text-zinc-300 print:text-black text-[10px] break-words">
                                                    {primary_stack.into_iter().map(|s| view! { <div>{format!("• {s}")}</div> }).collect_view()}
                                                </div>
                                            </div>
                                            <div class="bg-[#15161A] print:bg-white border border-[#2B2E37] print:border-black p-2.5 space-y-1 min-w-0">
                                                <span class="font-pixel text-[9px] text-yellow-400 print:text-black uppercase block">"SYSTEMS ARCH"</span>
                                                <div class="space-y-0.5 text-zinc-300 print:text-black text-[10px] break-words">
                                                    {systems_arch.into_iter().map(|s| view! { <div>{format!("• {s}")}</div> }).collect_view()}
                                                </div>
                                            </div>
                                            <div class="bg-[#15161A] print:bg-white border border-[#2B2E37] print:border-black p-2.5 space-y-1 min-w-0">
                                                <span class="font-pixel text-[9px] text-[#ff8000] print:text-black uppercase block">"DOMAIN MATH"</span>
                                                <div class="space-y-0.5 text-zinc-300 print:text-black text-[10px] break-words">
                                                    {domain_math.into_iter().map(|s| view! { <div>{format!("• {s}")}</div> }).collect_view()}
                                                </div>
                                            </div>
                                            <div class="bg-[#15161A] print:bg-white border border-[#2B2E37] print:border-black p-2.5 space-y-1 min-w-0">
                                                <span class="font-pixel text-[9px] text-emerald-400 print:text-black uppercase block">"RELIABILITY / QA"</span>
                                                <div class="space-y-0.5 text-zinc-300 print:text-black text-[10px] break-words">
                                                    {reliability_qa.into_iter().map(|s| view! { <div>{format!("• {s}")}</div> }).collect_view()}
                                                </div>
                                            </div>
                                        </div>
                                    </div>

                                    <div class="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-1 pt-2 border-t border-[#262A31] print:border-black text-[9px] text-zinc-500 print:text-zinc-600">
                                        <span>{format!("{} — HIRING COMMITTEE DOSSIER (PAGE 1 OF 2)", dossier.candidate_name)}</span>
                                        <span class="break-all">"VERIFICATION CANONICAL: ASISH-ENGINEERING-WORLD.VERCEL.APP"</span>
                                    </div>
                                </section>

                                // Page 2
                                <section class="dossier-page page-2 bg-[#101115] border-4 border-[#262A31] p-4 sm:p-8 space-y-6 shadow-2xl print:bg-white print:text-black print:border-2 print:border-black print:shadow-none print:p-6 print:m-0 print:break-before-page min-w-0 max-w-full overflow-x-hidden">
                                    <div class="flex flex-col sm:flex-row sm:items-start justify-between gap-2 border-b-2 border-[#262A31] print:border-black pb-3 min-w-0">
                                        <div class="min-w-0">
                                            <span class="font-pixel text-[9px] text-sky-400 print:text-black uppercase tracking-wider block">
                                                "PART II: MATHEMATICAL INVARIANTS & COMMITTEE EVALUATION"
                                            </span>
                                            <h3 class="font-pixel text-lg sm:text-2xl text-white print:text-black uppercase tracking-wide mt-1 break-words">
                                                "ARCHITECTURAL DEFENSE EVIDENCE"
                                            </h3>
                                        </div>
                                        <div class="text-left sm:text-right text-[10px] text-zinc-400 print:text-black shrink-0">
                                            {format!("CANDIDATE: {}", dossier.candidate_name)}
                                        </div>
                                    </div>

                                    <div class="space-y-3 min-w-0">
                                        <span class="font-pixel text-[10px] text-zinc-400 print:text-black uppercase tracking-wider block">
                                            "FORMAL MATHEMATICAL SPECIFICATIONS & INVARIANTS"
                                        </span>
                                        {invariants
                                            .into_iter()
                                            .enumerate()
                                            .map(|(idx, inv)| {
                                                let name = inv.get("name").and_then(Value::as_str).unwrap_or("").to_string();
                                                let domain = inv.get("domain").and_then(Value::as_str).unwrap_or("").to_uppercase();
                                                let latex = inv.get("formulationLatex").and_then(Value::as_str).unwrap_or("").to_string();
                                                let explanation = inv.get("explanation").and_then(Value::as_str).unwrap_or("").to_string();
                                                let test_suite = inv.get("testSuite").and_then(Value::as_str).unwrap_or("").to_string();
                                                let code_loc = inv.get("codeLocation").and_then(Value::as_str).unwrap_or("").to_string();
                                                view! {
                                                    <div class="bg-[#15161A] print:bg-zinc-50 border border-[#2B2E37] print:border-black p-3.5 space-y-2 min-w-0">
                                                        <div class="flex flex-wrap items-center justify-between gap-1 min-w-0">
                                                            <span class="font-pixel text-xs text-white print:text-black uppercase break-words">
                                                                {format!("{}. {name}", idx + 1)}
                                                            </span>
                                                            <span class="text-[9px] font-pixel text-emerald-400 print:text-black shrink-0">
                                                                {format!("[{domain}]")}
                                                            </span>
                                                        </div>
                                                        <div class="bg-[#090A0D] print:bg-white border border-[#22242B] print:border-zinc-400 p-2 text-center text-xs font-mono text-yellow-300 print:text-black overflow-x-auto max-w-full">
                                                            <code class="break-all whitespace-pre-wrap">{latex}</code>
                                                        </div>
                                                        <p class="text-[11px] text-zinc-300 print:text-black leading-snug break-words">{explanation}</p>
                                                        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-1 text-[9px] text-zinc-500 print:text-zinc-600 pt-1 border-t border-[#22242B] print:border-zinc-300 min-w-0">
                                                            <span class="break-all">{format!("Verified in: {test_suite}")}</span>
                                                            <span class="break-all">{format!("Source: {code_loc}")}</span>
                                                        </div>
                                                    </div>
                                                }
                                            })
                                            .collect_view()}
                                    </div>

                                    <div class="space-y-2">
                                        <span class="font-pixel text-[10px] text-zinc-400 print:text-black uppercase tracking-wider block">
                                            "6-LAYER RIGOROUS EVIDENCE FRAMEWORK"
                                        </span>
                                        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-2 text-[10px]">
                                            <div class="bg-[#15161A] print:bg-white border border-[#2B2E37] print:border-black p-2.5 space-y-1 min-w-0">
                                                <div class="font-pixel text-[9px] text-[#00d2be] print:text-black uppercase">"L1: Code Provenance"</div>
                                                <div class="text-zinc-400 print:text-zinc-700">"Verifiable Git commit SHAs, line-number citations, repo metadata."</div>
                                            </div>
                                            <div class="bg-[#15161A] print:bg-white border border-[#2B2E37] print:border-black p-2.5 space-y-1 min-w-0">
                                                <div class="font-pixel text-[9px] text-[#00d2be] print:text-black uppercase">"L2: Math Derivations"</div>
                                                <div class="text-zinc-400 print:text-zinc-700">"Mathematical equations, physics lemmas, ODE solvers."</div>
                                            </div>
                                            <div class="bg-[#15161A] print:bg-white border border-[#2B2E37] print:border-black p-2.5 space-y-1 min-w-0">
                                                <div class="font-pixel text-[9px] text-[#00d2be] print:text-black uppercase">"L3: Benchmark Audits"</div>
                                                <div class="text-zinc-400 print:text-zinc-700">"Real throughput, latency distributions, P99 guarantees."</div>
                                            </div>
                                            <div class="bg-[#15161A] print:bg-white border border-[#2B2E37] print:border-black p-2.5 space-y-1 min-w-0">
                                                <div class="font-pixel text-[9px] text-[#00d2be] print:text-black uppercase">"L4: Architectural Invariants"</div>
                                                <div class="text-zinc-400 print:text-zinc-700">"Non-recovering wear, monotonic time, energy conservation."</div>
                                            </div>
                                            <div class="bg-[#15161A] print:bg-white border border-[#2B2E37] print:border-black p-2.5 space-y-1 min-w-0">
                                                <div class="font-pixel text-[9px] text-[#00d2be] print:text-black uppercase">"L5: Trade-Off Analysis"</div>
                                                <div class="text-zinc-400 print:text-zinc-700">"Chosen methodology defended against 2+ discarded alternatives."</div>
                                            </div>
                                            <div class="bg-[#15161A] print:bg-white border border-[#2B2E37] print:border-black p-2.5 space-y-1 min-w-0">
                                                <div class="font-pixel text-[9px] text-[#00d2be] print:text-black uppercase">"L6: Interactive Proof Lab"</div>
                                                <div class="text-zinc-400 print:text-zinc-700">"Push-to-prove browser labs, counterfactuals, live execution."</div>
                                            </div>
                                        </div>
                                    </div>

                                    <div class="bg-[#15161A] print:bg-zinc-100 border-2 border-yellow-500/50 print:border-black p-4 space-y-3 min-w-0">
                                        <div class="flex flex-wrap items-center justify-between gap-2 border-b border-[#262A31] print:border-black pb-2">
                                            <span class="font-pixel text-xs text-yellow-400 print:text-black uppercase">
                                                "HIRING COMMITTEE DELIBERATION & RECOMMENDATION"
                                            </span>
                                            <span class="font-pixel text-[10px] text-white print:text-black bg-yellow-950/80 print:bg-transparent border border-yellow-500 print:border-black px-2 py-0.5 break-words">
                                                {format!("TIER: {rec_level}")}
                                            </span>
                                        </div>
                                        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3 text-[11px]">
                                            <div class="space-y-1 min-w-0">
                                                <span class="font-pixel text-[9px] text-zinc-400 print:text-black uppercase block">"TECHNICAL MATURITY"</span>
                                                <p class="text-zinc-300 print:text-black leading-snug break-words">{tech_mat}</p>
                                            </div>
                                            <div class="space-y-1 min-w-0">
                                                <span class="font-pixel text-[9px] text-zinc-400 print:text-black uppercase block">"EXECUTION SPEED"</span>
                                                <p class="text-zinc-300 print:text-black leading-snug break-words">{exec_speed}</p>
                                            </div>
                                            <div class="space-y-1 min-w-0">
                                                <span class="font-pixel text-[9px] text-zinc-400 print:text-black uppercase block">"DIFFERENTIATION"</span>
                                                <p class="text-zinc-300 print:text-black leading-snug break-words">{diff}</p>
                                            </div>
                                        </div>
                                    </div>

                                    <div class="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-3 pt-3 border-t-2 border-[#262A31] print:border-black text-[10px] min-w-0">
                                        <div class="text-zinc-400 print:text-black space-y-0.5 break-all min-w-0">
                                            <div><strong>"Direct Verification: "</strong>{format!("{}/roleforge", dossier.canonical_origin)}</div>
                                            <div><strong>"Digital Twin & Telemetry: "</strong>{format!("{}/world", dossier.canonical_origin)}</div>
                                        </div>
                                        <div class="font-pixel text-[10px] text-emerald-400 print:text-black sm:text-right">
                                            <div>"STATUS: READY FOR INTERVIEW"</div>
                                            <div class="text-zinc-500 print:text-zinc-600 text-[8px]">"SIGNATURE: AUTHOR-VERIFIED CANDIDATE"</div>
                                        </div>
                                    </div>
                                </section>
                            </div>
                        }
                    }}
                </div>
            </main>

            <div class="print:hidden">
                <PortfolioFooter />
            </div>
        </div>
    }
}
