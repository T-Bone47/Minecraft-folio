use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelLampTone, VoxelPanel, VoxelPanelMaterial,
};
use crate::pages::not_found::NotFoundPage;
use frontier_core::sourcecore::{
    CandidateReactor, CapsuleId, EventIdentity, ProofReport, SourceCapsuleManifest,
    candidate_reactors, coerce_parameters, get_candidate, get_capsule, source_capsules,
    source_permalink, validate_events, verify_capsule_integrity,
};
#[cfg(target_arch = "wasm32")]
use frontier_core::sourcecore::{adapter_digest, build_proof_report};
#[cfg(target_arch = "wasm32")]
use frontier_data::sourcecore_data::reference_vectors;
use frontier_data::sourcecore_data::sourcecore_fixtures;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use serde_json::Value;
use std::collections::BTreeMap;

/// Validated worker dispatch payload produced strictly AFTER Rust allowlist,
/// SHA-256 manifest digest, fixture allowlist, parameter bounds, and event checks pass.
#[derive(Debug, Clone, PartialEq)]
pub struct PreflightWorkerPayload {
    pub capsule_id: String,
    pub fixture_id: String,
    pub params: BTreeMap<String, f64>,
    pub events: Vec<EventIdentity>,
    /// True only when params & events match the approved fixture defaults verbatim.
    /// Custom user-edited runs must NOT be compared against an unmodified reference vector.
    pub is_reference_input: bool,
    pub expected_digest: String,
}

/// Returns true iff `params` and `events` match the approved fixture defaults verbatim.
pub fn params_match_fixture_defaults(
    capsule_id: &str,
    fixture_id: &str,
    params: &BTreeMap<String, f64>,
    events: &[EventIdentity],
) -> bool {
    let fixtures = sourcecore_fixtures();
    if capsule_id == "livef1-dedup" {
        let Some(f) = fixtures.livef1_dedup.iter().find(|f| f.id == fixture_id) else {
            return false;
        };
        let cap_ok = params
            .get("capacity")
            .is_some_and(|v| (*v - f.params.capacity as f64).abs() <= 1e-9);
        let evs_ok = events.len() == f.events.len()
            && events.iter().zip(f.events.iter()).all(|(a, b)| {
                a.session_id == b.session_id
                    && a.event_type == b.event_type
                    && a.identity == b.identity
            });
        cap_ok && evs_ok
    } else if capsule_id == "racemind-undercut" {
        let Some(f) = fixtures
            .racemind_undercut
            .iter()
            .find(|f| f.id == fixture_id)
        else {
            return false;
        };
        let gap_ok = params
            .get("gap_to_rival_s")
            .is_some_and(|v| (*v - f.params.gap_to_rival_s).abs() <= 1e-9);
        let adv_ok = params
            .get("fresh_tyre_advantage_s_per_lap")
            .is_some_and(|v| (*v - f.params.fresh_tyre_advantage_s_per_lap).abs() <= 1e-9);
        let laps_ok = params
            .get("assumed_laps_until_rival_pits")
            .is_some_and(|v| (*v - f.params.assumed_laps_until_rival_pits as f64).abs() <= 1e-9);
        gap_ok && adv_ok && laps_ok && events.is_empty()
    } else {
        false
    }
}

/// Strictly validates a SourceCore capsule request BEFORE instantiating any Web Worker.
pub fn preflight_worker_request(
    capsule: &SourceCapsuleManifest,
    fixture_id: &str,
    raw_params: &BTreeMap<String, Value>,
    events: Option<&[EventIdentity]>,
) -> Result<PreflightWorkerPayload, String> {
    let cid = CapsuleId::parse_allowlisted(&capsule.id).ok_or_else(|| {
        format!(
            "Capsule '{}' is not in the SourceCore allowlist. Worker dispatch refused.",
            capsule.id
        )
    })?;

    let integrity = verify_capsule_integrity(capsule);
    if !integrity.passed {
        return Err(format!(
            "SHA-256 digest verification failed against manifest: {}",
            integrity.statement
        ));
    }

    if !capsule.fixture_ids.iter().any(|f| f == fixture_id) {
        return Err(format!(
            "Fixture '{fixture_id}' is not approved for capsule '{}'.",
            capsule.id
        ));
    }

    let coerced = coerce_parameters(capsule, raw_params)?;

    let validated_events = if cid == CapsuleId::LiveF1Dedup {
        if let Some(err) = validate_events(events) {
            return Err(err);
        }
        events.unwrap_or(&[]).to_vec()
    } else {
        events.unwrap_or(&[]).to_vec()
    };

    let is_reference_input =
        params_match_fixture_defaults(&capsule.id, fixture_id, &coerced, &validated_events);
    let expected_digest = capsule
        .source_paths
        .first()
        .and_then(|p| capsule.source_digests.get(p))
        .cloned()
        .unwrap_or_default();

    Ok(PreflightWorkerPayload {
        capsule_id: capsule.id.clone(),
        fixture_id: fixture_id.to_string(),
        params: coerced,
        events: validated_events,
        is_reference_input,
        expected_digest,
    })
}

fn fixture_defaults(capsule_id: &str) -> (String, BTreeMap<String, Value>, Vec<EventIdentity>) {
    let fixtures = sourcecore_fixtures();
    if capsule_id == "livef1-dedup" {
        if let Some(f) = fixtures.livef1_dedup.first() {
            let mut p = BTreeMap::new();
            p.insert("capacity".to_string(), serde_json::json!(f.params.capacity));
            let evs = f
                .events
                .iter()
                .map(|e| EventIdentity {
                    session_id: e.session_id.clone(),
                    event_type: e.event_type.clone(),
                    identity: e.identity.clone(),
                })
                .collect();
            return (f.id.clone(), p, evs);
        }
    } else if let Some(f) = fixtures.racemind_undercut.first() {
        let mut p = BTreeMap::new();
        p.insert(
            "gap_to_rival_s".to_string(),
            serde_json::json!(f.params.gap_to_rival_s),
        );
        p.insert(
            "fresh_tyre_advantage_s_per_lap".to_string(),
            serde_json::json!(f.params.fresh_tyre_advantage_s_per_lap),
        );
        p.insert(
            "assumed_laps_until_rival_pits".to_string(),
            serde_json::json!(f.params.assumed_laps_until_rival_pits),
        );
        return (f.id.clone(), p, Vec::new());
    }
    (String::new(), BTreeMap::new(), Vec::new())
}

struct FixtureOption {
    id: String,
    label: String,
    params: BTreeMap<String, Value>,
    events: Vec<EventIdentity>,
}

fn fixture_options(capsule_id: &str) -> Vec<FixtureOption> {
    let fixtures = sourcecore_fixtures();
    if capsule_id == "livef1-dedup" {
        fixtures
            .livef1_dedup
            .iter()
            .map(|f| {
                let mut p = BTreeMap::new();
                p.insert("capacity".to_string(), serde_json::json!(f.params.capacity));
                let evs = f
                    .events
                    .iter()
                    .map(|e| EventIdentity {
                        session_id: e.session_id.clone(),
                        event_type: e.event_type.clone(),
                        identity: e.identity.clone(),
                    })
                    .collect();
                FixtureOption {
                    id: f.id.clone(),
                    label: f.label.clone(),
                    params: p,
                    events: evs,
                }
            })
            .collect()
    } else {
        fixtures
            .racemind_undercut
            .iter()
            .map(|f| {
                let mut p = BTreeMap::new();
                p.insert(
                    "gap_to_rival_s".to_string(),
                    serde_json::json!(f.params.gap_to_rival_s),
                );
                p.insert(
                    "fresh_tyre_advantage_s_per_lap".to_string(),
                    serde_json::json!(f.params.fresh_tyre_advantage_s_per_lap),
                );
                p.insert(
                    "assumed_laps_until_rival_pits".to_string(),
                    serde_json::json!(f.params.assumed_laps_until_rival_pits),
                );
                FixtureOption {
                    id: f.id.clone(),
                    label: f.label.clone(),
                    params: p,
                    events: Vec::new(),
                }
            })
            .collect()
    }
}

#[cfg(target_arch = "wasm32")]
struct ActiveSourceCoreWorker {
    worker: web_sys::Worker,
    _on_msg: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::MessageEvent)>,
    _on_err: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::Event)>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for ActiveSourceCoreWorker {
    fn drop(&mut self) {
        self.worker.set_onmessage(None);
        self.worker.set_onerror(None);
        self.worker.terminate();
    }
}

#[cfg(target_arch = "wasm32")]
fn spawn_sourcecore_worker(
    payload: &PreflightWorkerPayload,
    generation: u64,
    worker_generation: RwSignal<u64>,
    phase: RwSignal<String>,
    detail: RwSignal<String>,
    running: RwSignal<bool>,
    error_msg: RwSignal<Option<String>>,
    proof_report: RwSignal<Option<ProofReport>>,
    worker_slot: StoredValue<Option<ActiveSourceCoreWorker>, LocalStorage>,
) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    worker_slot.update_value(|slot| {
        let _ = slot.take();
    });

    let worker = match web_sys::Worker::new("/static-bridge/sourcecore-python.worker.js") {
        Ok(w) => w,
        Err(err) => {
            let _ = error_msg.try_set(Some(format!("Worker spawn failed: {err:?}")));
            let _ = phase.try_set(String::from("error"));
            let _ = running.try_set(false);
            return;
        }
    };

    let cap_id = payload.capsule_id.clone();
    let fix_id = payload.fixture_id.clone();
    let is_ref_input = payload.is_reference_input;
    let on_msg = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(
        move |ev: web_sys::MessageEvent| {
            if worker_generation.try_get_untracked() != Some(generation) {
                return;
            }
            let Ok(json_str) = js_sys::JSON::stringify(&ev.data()) else {
                return;
            };
            let Some(text) = json_str.as_string() else {
                return;
            };
            let Ok(msg) = serde_json::from_str::<Value>(&text) else {
                return;
            };
            match msg.get("type").and_then(Value::as_str).unwrap_or("") {
                "runtime-status" => {
                    if let Some(p) = msg.get("phase").and_then(Value::as_str) {
                        let _ = phase.try_set(p.to_string());
                    }
                    if let Some(d) = msg.get("detail").and_then(Value::as_str) {
                        let _ = detail.try_set(d.to_string());
                    }
                }
                "result" => {
                    let status = msg.get("status").and_then(Value::as_str).unwrap_or("ERROR");
                    if status == "SUCCESS" {
                        let output = msg.get("output").cloned().unwrap_or(Value::Null);
                        let expected = if is_ref_input {
                            reference_vectors().index.get(&fix_id).map(|v| &v.output)
                        } else {
                            None
                        };
                        match build_proof_report(&cap_id, &fix_id, &output, expected) {
                            Ok(rep) => {
                                let conf = rep.comparison.status.clone();
                                let _ = proof_report.try_set(Some(rep));
                                let msg_text = if is_ref_input {
                                    format!("Worker finished · conformance {conf}")
                                } else {
                                    "Worker finished · custom parameters (NOT_VERIFIED against fixture reference)".to_string()
                                };
                                let _ = detail.try_set(msg_text);
                                let _ = phase.try_set(String::from("ready"));
                            }
                            Err(e) => {
                                let _ = error_msg.try_set(Some(e));
                                let _ = phase.try_set(String::from("error"));
                            }
                        }
                    } else {
                        let errs = msg
                            .get("errors")
                            .and_then(Value::as_array)
                            .map(|a| {
                                a.iter()
                                    .filter_map(Value::as_str)
                                    .collect::<Vec<_>>()
                                    .join("; ")
                            })
                            .unwrap_or_else(|| "Worker reported Python error".to_string());
                        let _ = error_msg.try_set(Some(errs));
                        let _ = phase.try_set(String::from("error"));
                    }
                    let _ = running.try_set(false);
                }
                "error" => {
                    let m = msg
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("Worker execution error")
                        .to_string();
                    let _ = error_msg.try_set(Some(m));
                    let _ = phase.try_set(String::from("error"));
                    let _ = running.try_set(false);
                }
                _ => {}
            }
        },
    );

    let on_err = Closure::<dyn FnMut(web_sys::Event)>::new(move |_ev: web_sys::Event| {
        if worker_generation.try_get_untracked() != Some(generation) {
            return;
        }
        let _ = error_msg.try_set(Some(
            "Worker runtime crashed or blocked by browser policy.".to_string(),
        ));
        let _ = phase.try_set(String::from("error"));
        let _ = running.try_set(false);
    });

    worker.set_onmessage(Some(on_msg.as_ref().unchecked_ref()));
    worker.set_onerror(Some(on_err.as_ref().unchecked_ref()));

    let events_json: Vec<Value> = payload
        .events
        .iter()
        .map(|e| {
            serde_json::json!({
                "sessionId": e.session_id,
                "eventType": e.event_type,
                "identity": e.identity,
            })
        })
        .collect();
    let req_val = serde_json::json!({
        "type": "run",
        "protocol": 1,
        "requestId": format!("req-{}-{generation}", payload.fixture_id),
        "capsuleId": payload.capsule_id,
        "expectedDigest": payload.expected_digest,
        "expectedAdapterDigest": adapter_digest(),
        "params": payload.params,
        "events": events_json,
    });
    let posted = serde_json::to_string(&req_val)
        .ok()
        .and_then(|s| js_sys::JSON::parse(&s).ok())
        .is_some_and(|js_obj| worker.post_message(&js_obj).is_ok());

    if !posted {
        worker.set_onmessage(None);
        worker.set_onerror(None);
        worker.terminate();
        let _ = error_msg.try_set(Some(
            "Failed to post message to SourceCore worker.".to_string(),
        ));
        let _ = phase.try_set(String::from("error"));
        let _ = running.try_set(false);
        return;
    }

    worker_slot.set_value(Some(ActiveSourceCoreWorker {
        worker,
        _on_msg: on_msg,
        _on_err: on_err,
    }));
}

#[component]
pub fn SourceCorePage() -> impl IntoView {
    view! {
        <SourceCoreVault initial_capsule_id="racemind-undercut".to_string() />
    }
}

#[component]
pub fn SourceCoreCapsulePage() -> impl IntoView {
    let params = use_params_map();
    move || {
        let slug = params.get().get("capsule").unwrap_or_default();
        if let Some(capsule) = get_capsule(&slug) {
            return view! { <SourceCoreVault initial_capsule_id=capsule.id.clone() /> }.into_any();
        }
        if let Some(cand) = get_candidate(&slug) {
            return view! { <SourceOnlyCandidatePage candidate=cand.clone() /> }.into_any();
        }
        view! { <NotFoundPage /> }.into_any()
    }
}

#[component]
fn SourceOnlyCandidatePage(candidate: CandidateReactor) -> impl IntoView {
    let permalink = format!(
        "{}/blob/{}/{}",
        candidate.repository, candidate.source_commit, candidate.candidate_path
    );
    let short_sha: String = candidate.source_commit.chars().take(10).collect();

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="REACTOR: SOURCE_ONLY"
                location=candidate.short_title.clone()
                badge_text="NOT PROMOTED"
                badge_label="ALL REACTORS"
                badge_href="/sourcecore"
            />
            <main id="main-content" class="flex-1 w-full max-w-5xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                <a href="/sourcecore" class="font-mono text-xs text-zinc-400 hover:text-cyan-300">
                    "<- All SourceCore Reactors"
                </a>
                <header class="space-y-3">
                    <div class="flex flex-wrap gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Amber>"SOURCE_ONLY"</VoxelBadge>
                        <VoxelBadge tone=VoxelBadgeTone::Red>{candidate.verification_state.clone()}</VoxelBadge>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        {candidate.title}
                    </h1>
                </header>
                <VoxelPanel material=VoxelPanelMaterial::Carbon title="INSPECTION ONLY — EXECUTION DISABLED" title_lamp=VoxelLampTone::Amber>
                    <div class="space-y-4 font-mono text-xs">
                        <h2 class="font-pixel text-[11px] text-amber-300 uppercase">"Why This Candidate Is Not Runnable"</h2>
                        <p class="text-zinc-200 leading-relaxed">{candidate.reason}</p>
                        <p class="text-cyan-200 border-l-2 border-cyan-400 pl-3">{format!("Next step: {}", candidate.next_step)}</p>
                        <div class="p-3 bg-[#0b0d12] border border-[#2d333d] text-zinc-400 break-all">
                            {format!("Pinned path: {} @ {short_sha}", candidate.candidate_path)}
                        </div>
                        <a href=permalink target="_blank" rel="noopener noreferrer" class="voxel-btn voxel-btn-cyan px-3 py-1.5 text-[10px] font-pixel inline-block">
                            "INSPECT PINNED SOURCE ON GITHUB"
                        </a>
                    </div>
                </VoxelPanel>
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
fn SourceCoreVault(initial_capsule_id: String) -> impl IntoView {
    let selected_id = RwSignal::new(initial_capsule_id.clone());
    let (def_fix, def_params, def_events) = fixture_defaults(&initial_capsule_id);
    let fixture_id = RwSignal::new(def_fix);
    let params_map = RwSignal::new(def_params);
    let events_list = RwSignal::new(def_events);
    let phase = RwSignal::new(String::from("idle"));
    let detail = RwSignal::new(String::from(
        "No Python downloaded yet. Pyodide 0.28.3 loads only on verified Execute.",
    ));
    let running = RwSignal::new(false);
    let error_msg = RwSignal::new(None::<String>);
    let proof_report = RwSignal::new(None::<ProofReport>);
    let worker_generation = RwSignal::new(0_u64);

    #[cfg(target_arch = "wasm32")]
    let worker_slot: StoredValue<Option<ActiveSourceCoreWorker>, LocalStorage> =
        StoredValue::new_local(None);
    #[cfg(target_arch = "wasm32")]
    {
        on_cleanup(move || {
            let _ = worker_slot.try_update_value(|slot| {
                let _ = slot.take();
            });
        });
    }

    let reset_worker = move || {
        let _ = worker_generation.try_update(|g| *g = g.wrapping_add(1));
        #[cfg(target_arch = "wasm32")]
        {
            let _ = worker_slot.try_update_value(|slot| {
                let _ = slot.take();
            });
        }
        let _ = running.try_set(false);
        let _ = phase.try_set(String::from("idle"));
        let _ = detail.try_set(String::from(
            "No Python downloaded yet. Pyodide 0.28.3 loads only on verified Execute.",
        ));
        let _ = error_msg.try_set(None);
        let _ = proof_report.try_set(None);
    };

    let capsules = source_capsules();
    let candidates = candidate_reactors();

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="VAULT: SHA-256 LOCKED"
                location="SOURCECORE REACTOR VAULT"
                badge_text="PYODIDE 0.28.3"
                badge_label="STDLIB ONLY"
                badge_href="/handoff"
            />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Red>"SOURCECORE // EXECUTABLE PROOF VAULT"</VoxelBadge>
                        <VoxelBadge tone=VoxelBadgeTone::Emerald>"RUST SHA-256 PREFLIGHT"</VoxelBadge>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "THE SOURCE REACTOR VAULT"
                    </h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300 max-w-3xl bg-black/40 p-3 border-l-2 border-red-500">
                        "Run pinned, audited Python modules inside a WebAssembly Python worker (Pyodide 0.28.3 stdlib-only). Rust verifies allowlist membership, SHA-256 manifest digest, fixture ID, bounds, and event hygiene BEFORE spawning any Worker. Arbitrary Python execution is refused."
                    </p>
                </header>

                <section class="space-y-3">
                    <h2 class="font-pixel text-xs text-amber-300 uppercase">"Reactor Bays"</h2>
                    <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
                        {capsules
                            .iter()
                            .map(|c| {
                                let cid = c.id.clone();
                                let cid_cmp = c.id.clone();
                                view! {
                                    <button
                                        type="button"
                                        data-testid=format!("sourcecore-select-{}", c.id)
                                        on:click=move |_| {
                                            reset_worker();
                                            let (f, p, evs) = fixture_defaults(&cid);
                                            let _ = selected_id.try_set(cid.clone());
                                            let _ = fixture_id.try_set(f);
                                            let _ = params_map.try_set(p);
                                            let _ = events_list.try_set(evs);
                                        }
                                        class=move || if selected_id.get() == cid_cmp {
                                            "text-left p-3 border-2 border-emerald-400 bg-[#0d2418] min-w-0"
                                        } else {
                                            "text-left p-3 border-2 border-[#3f4756] bg-[#16181e] hover:border-zinc-400 min-w-0"
                                        }
                                    >
                                        <div class="font-pixel text-[10px] text-white uppercase">{c.short_title.clone()}</div>
                                        <div class="font-mono text-[9px] text-emerald-300 mt-1">{c.execution_mode.clone()}</div>
                                    </button>
                                }
                            })
                            .collect_view()}
                        {candidates
                            .iter()
                            .map(|cand| view! {
                                <a
                                    href=format!("/sourcecore/{}", cand.id)
                                    class="text-left p-3 border-2 border-[#3f4756] bg-[#141419] hover:border-amber-400 min-w-0 block"
                                >
                                    <div class="font-pixel text-[10px] text-zinc-200 uppercase">{cand.short_title.clone()}</div>
                                    <div class="font-mono text-[9px] text-amber-300 mt-1">{cand.execution_mode.clone()}</div>
                                </a>
                            })
                            .collect_view()}
                    </div>
                </section>

                {move || {
                    let cid = selected_id.get();
                    let Some(capsule) = get_capsule(&cid) else {
                        return view! { <div class="text-red-300 font-mono text-xs">"Capsule unavailable"</div> }.into_any();
                    };
                    let integrity = verify_capsule_integrity(capsule);
                    let opts = fixture_options(&cid);
                    let opts_lookup: Vec<FixtureOption> = opts
                        .iter()
                        .map(|o| FixtureOption {
                            id: o.id.clone(),
                            label: o.label.clone(),
                            params: o.params.clone(),
                            events: o.events.clone(),
                        })
                        .collect();
                    let cap_for_run = capsule.clone();
                    let short_sha: String = capsule.source_commit.chars().take(10).collect();
                    let src_links: Vec<_> = capsule
                        .source_paths
                        .iter()
                        .map(|p| (p.clone(), source_permalink(capsule, p)))
                        .collect();

                    view! {
                        <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 min-w-0">
                            <VoxelPanel material=VoxelPanelMaterial::Deepslate title="CONFIGURE & PREFLIGHT" title_lamp=VoxelLampTone::Cyan class="lg:col-span-5 min-w-0">
                                <div class="space-y-4 font-mono text-xs">
                                    <h2 class="font-pixel text-[10px] text-white uppercase">{capsule.title.clone()}</h2>
                                    <label class="block space-y-1">
                                        <span class="text-zinc-300">"Approved Fixture"</span>
                                        <select
                                            class="w-full bg-[#0b0d12] border border-[#3f4756] p-1.5 text-zinc-100"
                                            prop:value=move || fixture_id.get()
                                            on:change=move |ev| {
                                                reset_worker();
                                                let fid = event_target_value(&ev);
                                                let _ = fixture_id.try_set(fid.clone());
                                                if let Some(opt) = opts_lookup.iter().find(|o| o.id == fid) {
                                                    let _ = params_map.try_set(opt.params.clone());
                                                    let _ = events_list.try_set(opt.events.clone());
                                                }
                                            }
                                        >
                                            {opts.into_iter().map(|opt| view! {
                                                <option value=opt.id>{opt.label}</option>
                                            }).collect_view()}
                                        </select>
                                    </label>
                                    {capsule.parameters.iter().map(|spec| {
                                        let pname = spec.name.clone();
                                        let pname_val = spec.name.clone();
                                        let pname_input = spec.name.clone();
                                        let min_v = spec.min;
                                        let max_v = spec.max;
                                        let step_v = spec.step;
                                        let label = spec.label.clone();
                                        let unit = spec.unit.clone().unwrap_or_default();
                                        let def_val = spec.default_value;
                                        view! {
                                            <label class="block space-y-1">
                                                <span class="flex justify-between text-zinc-300">
                                                    <span>{label}</span>
                                                    <span class="text-cyan-300">{move || format!("{} {unit}", params_map.get().get(&pname_val).and_then(Value::as_f64).unwrap_or(def_val))}</span>
                                                </span>
                                                <input
                                                    type="range"
                                                    min=min_v.to_string() max=max_v.to_string() step=step_v.to_string()
                                                    class="w-full accent-emerald-400"
                                                    prop:value=move || params_map.get().get(&pname_input).and_then(Value::as_f64).unwrap_or(def_val).to_string()
                                                    on:input=move |ev| {
                                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                                            let _ = params_map.try_update(|m| { m.insert(pname.clone(), serde_json::json!(v)); });
                                                        }
                                                    }
                                                />
                                            </label>
                                        }
                                    }).collect_view()}
                                    <div class=if integrity.passed {
                                        "p-2.5 border border-emerald-500/50 bg-emerald-950/20 text-emerald-200 text-[11px]"
                                    } else {
                                        "p-2.5 border border-red-500/50 bg-red-950/20 text-red-200 text-[11px]"
                                    }>
                                        <div class="font-bold">{if integrity.passed { "SHA-256 INTEGRITY: PASS" } else { "SHA-256 INTEGRITY: FAIL" }}</div>
                                        <div>{integrity.statement}</div>
                                    </div>
                                    <button
                                        type="button"
                                        data-testid="sourcecore-run-btn"
                                        disabled=move || running.get() || !integrity.passed
                                        on:click=move |_| {
                                            let fid = fixture_id.get_untracked();
                                            let raw_p = params_map.get_untracked();
                                            let evs = events_list.get_untracked();
                                            let ev_opt = if cap_for_run.id == "livef1-dedup" {
                                                Some(evs.as_slice())
                                            } else {
                                                None
                                            };
                                            match preflight_worker_request(&cap_for_run, &fid, &raw_p, ev_opt) {
                                                Err(e) => {
                                                    let _ = error_msg.try_set(Some(e));
                                                    let _ = phase.try_set(String::from("refused"));
                                                }
                                                Ok(payload) => {
                                                    let next_gen = worker_generation.get_untracked().wrapping_add(1);
                                                    let _ = worker_generation.try_set(next_gen);
                                                    let _ = error_msg.try_set(None);
                                                    let _ = proof_report.try_set(None);
                                                    let _ = running.try_set(true);
                                                    let _ = phase.try_set(String::from("dispatching"));
                                                    let _ = detail.try_set(String::from("Preflight passed. Launching Pyodide 0.28.3 worker..."));
                                                    #[cfg(target_arch = "wasm32")]
                                                    spawn_sourcecore_worker(
                                                        &payload,
                                                        next_gen,
                                                        worker_generation,
                                                        phase,
                                                        detail,
                                                        running,
                                                        error_msg,
                                                        proof_report,
                                                        worker_slot,
                                                    );
                                                    #[cfg(not(target_arch = "wasm32"))]
                                                    {
                                                        let _ = payload;
                                                        let _ = running.try_set(false);
                                                    }
                                                }
                                            }
                                        }
                                        class="voxel-btn voxel-btn-emerald w-full py-2.5 text-[10px] font-pixel"
                                    >
                                        {move || if running.get() { "EXECUTING..." } else { "VERIFY & RUN IN PYODIDE WORKER" }}
                                    </button>
                                    <div class="text-[10px] text-zinc-400">
                                        {move || format!("Phase: {} · {}", phase.get(), detail.get())}
                                    </div>
                                    {move || error_msg.get().map(|e| view! {
                                        <div class="p-2.5 border border-red-500/60 bg-red-950/30 text-red-200 text-[11px]">{e}</div>
                                    })}
                                </div>
                            </VoxelPanel>

                            <VoxelPanel material=VoxelPanelMaterial::Carbon title="CONTRACT, DIGESTS & CONFORMANCE" title_lamp=VoxelLampTone::Emerald class="lg:col-span-7 min-w-0">
                                <div class="space-y-4 font-mono text-xs min-w-0">
                                    <h2 class="font-pixel text-[10px] text-cyan-300 uppercase">
                                        {format!("{} @ {short_sha}", capsule.entry_point)}
                                    </h2>
                                    <p class="text-zinc-300 leading-relaxed">{capsule.summary.clone()}</p>
                                    <div class="overflow-x-auto max-w-full">
                                        <table class="w-full min-w-[460px] text-left border-collapse">
                                            <thead>
                                                <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px]">
                                                    <th class="py-1.5 pr-2">"Source Path"</th>
                                                    <th class="py-1.5 pr-2">"SHA-256 Digest"</th>
                                                    <th class="py-1.5">"Check"</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {integrity.checks.into_iter().map(|ck| view! {
                                                    <tr class="border-b border-[#222730]">
                                                        <td class="py-1.5 pr-2 text-cyan-300 break-all">{ck.path}</td>
                                                        <td class="py-1.5 pr-2 text-[10px] text-zinc-400 break-all">{ck.expected}</td>
                                                        <td class=if ck.passed { "py-1.5 text-emerald-300" } else { "py-1.5 text-red-300" }>
                                                            {if ck.passed { "MATCH" } else { "FAIL" }}
                                                        </td>
                                                    </tr>
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                    <div class="flex flex-wrap gap-2">
                                        {src_links.into_iter().map(|(label, href)| view! {
                                            <a href=href target="_blank" rel="noopener noreferrer" class="voxel-btn px-3 py-1 text-[10px] font-mono text-cyan-300">
                                                {format!("GitHub: {label}")}
                                            </a>
                                        }).collect_view()}
                                    </div>
                                    {move || proof_report.get().map(|rep| view! {
                                        <div class="p-3 border border-emerald-500/40 bg-[#0b0d12] space-y-2" data-testid="sourcecore-proof-report">
                                            <div class="font-pixel text-[10px] text-emerald-300 uppercase">
                                                {format!("PROOF REPORT · CONFORMANCE: {}", rep.comparison.status)}
                                            </div>
                                            <div class="text-[11px] text-zinc-300">{rep.comparison.note}</div>
                                            <pre class="text-[10px] text-cyan-200 overflow-x-auto max-w-full whitespace-pre-wrap break-words">
                                                {serde_json::to_string_pretty(&rep.output).unwrap_or_default()}
                                            </pre>
                                        </div>
                                    })}
                                    <div class="space-y-1 text-[11px] text-zinc-400 border-t border-[#2d333d] pt-3">
                                        <h3 class="font-pixel text-[9px] text-amber-300 uppercase">"Known Limitations"</h3>
                                        <ul class="list-disc pl-5 space-y-1">
                                            {capsule.limitations.iter().map(|l| view! { <li>{l.clone()}</li> }).collect_view()}
                                        </ul>
                                    </div>
                                </div>
                            </VoxelPanel>
                        </div>
                    }.into_any()
                }}

                <section class="grid gap-4 md:grid-cols-3" aria-label="Scope of claim">
                    <div class="border-2 border-[#2d333d] bg-[#101115] p-4 font-mono text-xs">
                        <h2 class="font-pixel text-[10px] text-emerald-300 uppercase">"WHAT IS PROVEN"</h2>
                        <p class="mt-1.5 text-zinc-300">"Packaged bytes match the audited SHA-256 digest before worker dispatch, and Pyodide output is checked field by field against native reference vectors."</p>
                    </div>
                    <div class="border-2 border-[#2d333d] bg-[#101115] p-4 font-mono text-xs">
                        <h2 class="font-pixel text-[10px] text-amber-300 uppercase">"WHAT IS NOT PROVEN"</h2>
                        <p class="mt-1.5 text-zinc-300">"One isolated module does not prove the entire parent repository, and SOURCE_ONLY bays intentionally withhold execution."</p>
                    </div>
                    <div class="border-2 border-[#2d333d] bg-[#101115] p-4 font-mono text-xs">
                        <h2 class="font-pixel text-[10px] text-red-300 uppercase">"WHAT IS NEVER DONE"</h2>
                        <p class="mt-1.5 text-zinc-300">"No arbitrary Python strings, no micropip installs, no remote repo fetch, and no silent fallback to JavaScript re-implementations."</p>
                    </div>
                </section>
            </main>
            <PortfolioFooter />
        </div>
    }
}
