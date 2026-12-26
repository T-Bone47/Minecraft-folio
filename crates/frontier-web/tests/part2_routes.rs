use frontier_core::defense::{
    get_default_parameters, get_defense_track, run_counterfactual_comparison,
};
use frontier_core::forge::{
    ForgeEdge, MAX_BLUEPRINT_JSON_BYTES, preset_blueprints, serialize_blueprint,
};
use frontier_core::handoff::{OWNERSHIP_RECORDS, get_handoff_registry_health};
use frontier_core::sourcecore::{
    EventIdentity, adapter_digest, build_proof_report, get_capsule, sha256_hex,
};
use frontier_web::app::App;
use frontier_web::pages::forge::parse_and_validate_blueprint_json;
use frontier_web::pages::roleforge::compile_jd_preview;
use frontier_web::pages::roleforge_subpages::{
    defense_option_value_key, parse_defense_select_value,
};
use frontier_web::pages::sourcecore::preflight_worker_request;
use leptos::prelude::{Owner, RenderHtml, provide_context, view};
use leptos_router::location::RequestUrl;
use serde_json::json;
use std::collections::BTreeMap;

fn render_route(path_and_query: &str) -> String {
    let url = format!("https://asish-engineering-world.vercel.app{path_and_query}");
    Owner::new().with(|| {
        provide_context(RequestUrl::new(&url));
        view! { <App /> }.to_html()
    })
}

fn extract_heading_levels(html: &str) -> Vec<u8> {
    let mut levels = Vec::new();
    let bytes = html.as_bytes();
    let mut i = 0;
    while i + 3 < bytes.len() {
        if bytes[i] == b'<'
            && bytes[i + 1] == b'h'
            && (b'1'..=b'6').contains(&bytes[i + 2])
            && matches!(bytes[i + 3], b' ' | b'>' | b'\n' | b'\t' | b'/')
        {
            levels.push(bytes[i + 2] - b'0');
            i += 3;
        } else {
            i += 1;
        }
    }
    levels
}

fn assert_route_shell(html: &str, route: &str) {
    assert!(
        html.contains("id=\"main-content\""),
        "{route}: missing <main id=\"main-content\">"
    );
    assert!(
        !html.contains("SCAFFOLD //"),
        "{route}: still rendering scaffold placeholder"
    );
    let levels = extract_heading_levels(html);
    assert!(!levels.is_empty(), "{route}: missing headings");
    assert_eq!(
        levels[0], 1,
        "{route}: first heading must be h1, got {levels:?}"
    );
    let h1_count = levels.iter().filter(|&&l| l == 1).count();
    assert_eq!(
        h1_count, 1,
        "{route}: expected exactly one h1, got {levels:?}"
    );
    for pair in levels.windows(2) {
        assert!(
            pair[1] <= pair[0] + 1,
            "{route}: skipped heading level h{} -> h{} in {levels:?}",
            pair[0],
            pair[1]
        );
    }
}

#[test]
fn motorsport_and_silicon_routes_render_workbenches_svgs_and_scroll_wrappers() {
    let garage = render_route("/garage");
    assert_route_shell(&garage, "/garage");
    for track in ["Monza", "Silverstone", "Monaco", "Spa"] {
        assert!(garage.contains(track), "/garage missing circuit {track}");
    }
    assert!(garage.contains("<svg"), "/garage missing speed curve SVG");

    let strategy = render_route("/strategy");
    assert_route_shell(&strategy, "/strategy");
    assert!(
        strategy.contains("Medium"),
        "/strategy missing strategy plan"
    );
    assert!(
        strategy.contains("53"),
        "/strategy missing 53-lap reference"
    );
    assert!(
        strategy.contains("<svg"),
        "/strategy missing distribution SVG"
    );

    let telemetry = render_route("/telemetry");
    assert_route_shell(&telemetry, "/telemetry");
    assert!(
        telemetry.contains("Monza"),
        "/telemetry missing Monza profile"
    );
    assert!(
        telemetry.contains("Silverstone"),
        "/telemetry missing Silverstone profile"
    );
    assert!(
        telemetry.contains("<svg"),
        "/telemetry missing speed trace SVG"
    );

    let chaos = render_route("/chaos");
    assert_route_shell(&chaos, "/chaos");
    for id in [
        "monza-blackout",
        "silverstone-surge",
        "safety-car-jitter",
        "mobile-cpu-stall",
    ] {
        assert!(chaos.contains(id), "/chaos missing scenario {id}");
    }
    assert!(chaos.contains("10,000") || chaos.contains("10000"));

    let silicon = render_route("/silicon");
    assert_route_shell(&silicon, "/silicon");
    for label in ["ABS", "DRS", "Ring", "ALU"] {
        assert!(silicon.contains(label), "/silicon missing circuit {label}");
    }
    assert!(
        silicon.contains("overflow-x-auto max-w-full"),
        "/silicon truth table must be wrapped in overflow-x-auto max-w-full"
    );
    assert!(silicon.contains("<table"), "/silicon missing truth table");
    assert!(silicon.contains("<svg"), "/silicon missing schematic SVG");
    assert!(
        silicon.contains("evaluate_abs_actuation"),
        "/silicon missing C++ firmware view"
    );
}

#[test]
fn forge_route_and_json_validator_block_cycles_unknown_blocks_and_oversized_payloads() {
    let html = render_route("/forge");
    assert_route_shell(&html, "/forge");
    assert!(html.contains("<svg"), "/forge missing graph editor SVG");
    assert!(
        html.contains("deterministic") || html.contains("browser simulation"),
        "/forge must clearly state executions are deterministic browser simulations"
    );
    assert!(
        html.contains("overflow-x-auto max-w-full"),
        "/forge must wrap table views in overflow-x-auto max-w-full"
    );

    let preset = preset_blueprints()
        .values()
        .next()
        .expect("at least one forge preset");
    let valid_json = serialize_blueprint(preset).expect("preset serializes");
    let (bp, val) = parse_and_validate_blueprint_json(&valid_json).expect("preset valid");
    assert!(val.valid, "preset blueprint should validate cleanly");
    assert!(!bp.nodes.is_empty());

    // Inject a directed cycle between the first two nodes.
    let mut cyclic = preset.clone();
    let n0 = cyclic.nodes[0].id.clone();
    let n1 = cyclic.nodes[1].id.clone();
    cyclic.edges.push(ForgeEdge {
        id: "cycle-back-edge".to_string(),
        source_node_id: n1,
        source_port_id: "out".to_string(),
        target_node_id: n0,
        target_port_id: "in".to_string(),
    });
    let cyclic_json = serialize_blueprint(&cyclic).expect("cyclic serializes");
    let err = parse_and_validate_blueprint_json(&cyclic_json).unwrap_err();
    assert!(
        err.contains("CYCLE_DETECTED"),
        "expected CYCLE_DETECTED in error, got: {err}"
    );

    let mut bad_block = preset.clone();
    bad_block.nodes[0].block_type = "evil_exec_shell".to_string();
    let bad_block_json = serialize_blueprint(&bad_block).expect("bad block serializes");
    let block_err = parse_and_validate_blueprint_json(&bad_block_json).unwrap_err();
    assert!(
        block_err.contains("UNKNOWN_BLOCK_TYPE"),
        "expected UNKNOWN_BLOCK_TYPE in error, got: {block_err}"
    );

    let oversized = " ".repeat(MAX_BLUEPRINT_JSON_BYTES + 1);
    let size_err = parse_and_validate_blueprint_json(&oversized).unwrap_err();
    assert!(
        size_err.contains("byte limit") || size_err.contains("exceeds"),
        "expected size limit error, got: {size_err}"
    );
}

#[test]
fn proofcast_observatory_multiverse_and_handoff_routes_enforce_honest_provenance() {
    for route in [
        "/proofcast",
        "/proofcast/motorsport",
        "/observatory",
        "/multiverse",
        "/multiverse/racemind",
        "/multiverse/live-f1",
        "/multiverse/sentinel",
        "/multiverse/vyaparpulse",
        "/multiverse/racemind/engineering",
        "/handoff",
        "/handoff/ownership",
        "/handoff/decisions",
        "/handoff/reviews",
        "/handoff/walkthroughs",
        "/handoff/tasks",
        "/handoff/feedback",
        "/handoff/racemind",
    ] {
        let html = render_route(route);
        assert_route_shell(&html, route);
    }

    let proofcast = render_route("/proofcast/motorsport");
    assert!(proofcast.contains("60s") && proofcast.contains("3m"));
    assert!(proofcast.contains("Director"));

    let obs = render_route("/observatory");
    assert!(obs.contains("2026-11-13T09:00:00Z"));
    assert!(obs.contains("build_snapshot") || obs.contains("STATIC SNAPSHOT"));
    assert!(obs.contains("overflow-x-auto max-w-full"));

    let ownership = render_route("/handoff/ownership");
    let health = get_handoff_registry_health();
    assert_eq!(
        health.ownership_withheld, 5,
        "expected 5 withheld ownership claims"
    );
    assert!(ownership.contains("WITHHELD"));
    for rec in OWNERSHIP_RECORDS.iter() {
        assert!(
            ownership.contains(&rec.title),
            "/handoff/ownership missing claim {}",
            rec.title
        );
    }

    let bad_multiverse = render_route("/multiverse/does-not-exist");
    assert!(bad_multiverse.contains("SYSTEM NOT FOUND"));
    let bad_handoff = render_route("/handoff/does-not-exist");
    assert!(bad_handoff.contains("SYSTEM NOT FOUND"));
}

#[test]
fn roleforge_engineering_and_cli_routes_render_and_sanitize_jds() {
    for route in [
        "/roleforge",
        "/roleforge/defense",
        "/roleforge/defense/systems-reliability",
        "/roleforge/mission/default",
        "/roleforge/role/motorsport-software",
        "/roleforge/passport",
        "/roleforge/review",
        "/engineering",
        "/engineering/xray",
        "/engineering/lab",
        "/engineering/history",
        "/cli",
    ] {
        let html = render_route(route);
        assert_route_shell(&html, route);
    }

    let eng = render_route("/engineering");
    for doc_id in [
        "GAMEPLAY_ARCHITECTURE",
        "PLAYER_AND_CAMERA_SYSTEM",
        "VEHICLE_SIMULATION",
        "TELEMETRY_SCHEMA",
        "MISSION_FRAMEWORK",
        "ML_PLAYGROUND",
        "PIPELINE_SIMULATION",
        "PROJECT_EVIDENCE",
    ] {
        assert!(
            eng.contains(doc_id),
            "/engineering missing embedded doc {doc_id}"
        );
    }

    let cli = render_route("/cli");
    assert!(cli.contains("QUAKE CLI"));

    let preview = compile_jd_preview(
        "<script>alert(1)</script> Required: TypeScript telemetry pipelines and FastAPI. Do not include Docker.",
    );
    assert!(
        !preview.sanitized_text.to_lowercase().contains("<script"),
        "script tags must be stripped"
    );
    assert!(
        !preview.sanitized_text.to_lowercase().contains("alert(1)"),
        "script contents must be stripped"
    );
    assert!(
        preview
            .requirements
            .iter()
            .any(|r| r.canonical_skill_id == "lang-typescript"),
        "expected TypeScript requirement to be parsed"
    );
    assert!(
        !preview
            .requirements
            .iter()
            .any(|r| r.canonical_skill_id == "be-docker"),
        "negated skill must not be parsed as required"
    );
}

#[test]
fn sourcecore_routes_and_preflight_enforce_allowlist_and_sha256_before_worker_dispatch() {
    for route in [
        "/sourcecore",
        "/sourcecore/racemind-undercut",
        "/sourcecore/livef1-dedup",
        "/sourcecore/sentinel-rules",
        "/sourcecore/vyaparpulse-metrics",
    ] {
        let html = render_route(route);
        assert_route_shell(&html, route);
    }

    let sentinel = render_route("/sourcecore/sentinel-rules");
    assert!(sentinel.contains("SOURCE_ONLY"));
    assert!(
        !sentinel.contains("data-testid=\"sourcecore-run-btn\""),
        "SOURCE_ONLY candidate reactor must never expose a runnable execute button"
    );

    let rm_capsule = get_capsule("racemind-undercut").expect("racemind capsule");
    let mut rm_params = BTreeMap::new();
    rm_params.insert("gap_to_rival_s".to_string(), json!(2.4));
    rm_params.insert("fresh_tyre_advantage_s_per_lap".to_string(), json!(0.6));
    rm_params.insert("assumed_laps_until_rival_pits".to_string(), json!(5));
    let ok = preflight_worker_request(rm_capsule, "rm-baseline", &rm_params, None);
    assert!(
        ok.is_ok(),
        "authentic capsule should pass preflight: {ok:?}"
    );

    // Forged digest MUST fail BEFORE worker dispatch.
    let mut forged = rm_capsule.clone();
    forged
        .source_digests
        .insert("backend/strategy/undercut.py".to_string(), "0".repeat(64));
    let forged_err =
        preflight_worker_request(&forged, "rm-baseline", &rm_params, None).unwrap_err();
    assert!(
        forged_err.contains("digest") || forged_err.contains("manifest"),
        "expected digest refusal, got: {forged_err}"
    );

    // Non-allowlisted ID MUST fail BEFORE worker dispatch.
    let mut non_allowlisted = rm_capsule.clone();
    non_allowlisted.id = "sentinel-rules".to_string();
    let allow_err =
        preflight_worker_request(&non_allowlisted, "rm-baseline", &rm_params, None).unwrap_err();
    assert!(
        allow_err.contains("allowlist"),
        "expected allowlist refusal, got: {allow_err}"
    );

    // Out-of-bounds parameter MUST fail BEFORE worker dispatch.
    let mut bad_params = rm_params.clone();
    bad_params.insert("gap_to_rival_s".to_string(), json!(999.0));
    assert!(preflight_worker_request(rm_capsule, "rm-baseline", &bad_params, None).is_err());

    // Invalid events MUST fail BEFORE worker dispatch for livef1-dedup.
    let lfd_capsule = get_capsule("livef1-dedup").expect("livef1 capsule");
    let mut lfd_params = BTreeMap::new();
    lfd_params.insert("capacity".to_string(), json!(3));
    let bad_events = vec![EventIdentity {
        session_id: "bad|pipe".to_string(),
        event_type: "LAP".to_string(),
        identity: "1".to_string(),
    }];
    assert!(
        preflight_worker_request(lfd_capsule, "lfd-basic", &lfd_params, Some(&bad_events)).is_err()
    );

    let bad_route = render_route("/sourcecore/unknown-capsule");
    assert!(bad_route.contains("SYSTEM NOT FOUND"));
}

fn extract_js_string_literal(haystack: &str, marker: &str) -> String {
    let start = haystack
        .find(marker)
        .unwrap_or_else(|| panic!("missing marker {marker}"))
        + marker.len();
    let rest = &haystack[start..];
    assert!(
        rest.starts_with('"'),
        "expected JSON-quoted string literal after {marker}"
    );
    let mut escaped = false;
    let mut end_idx = None;
    for (idx, ch) in rest.char_indices().skip(1) {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '"' => {
                end_idx = Some(idx + 1);
                break;
            }
            _ => {}
        }
    }
    let end = end_idx.unwrap_or_else(|| panic!("unterminated string literal after {marker}"));
    serde_json::from_str::<String>(&rest[..end])
        .unwrap_or_else(|e| panic!("invalid JSON string literal after {marker}: {e}"))
}

#[test]
fn sourcecore_worker_js_embedded_bytes_match_packaged_sources_sha256() {
    let worker_js = std::fs::read_to_string("../../static-bridge/sourcecore-python.worker.js")
        .expect("read worker js");
    assert!(
        worker_js.contains("crypto.subtle.digest"),
        "worker must hash packaged bytes at runtime via WebCrypto"
    );
    let pkg_raw = std::fs::read_to_string("../frontier-core/data/sourcecore_packaged_sources.json")
        .expect("read packaged sources json");
    let pkg: serde_json::Value = serde_json::from_str(&pkg_raw).expect("parse packaged json");

    let expected_adapter = adapter_digest();
    assert_eq!(
        pkg.get("adapterDigest").and_then(|v| v.as_str()),
        Some(expected_adapter)
    );
    let worker_adapter_const =
        extract_js_string_literal(&worker_js, "const EXPECTED_ADAPTER_DIGEST = ");
    assert_eq!(worker_adapter_const, expected_adapter);
    let worker_adapter_src = extract_js_string_literal(&worker_js, "const ADAPTER_SOURCE = ");
    assert_eq!(sha256_hex(&worker_adapter_src), expected_adapter);

    let sources = pkg
        .get("sources")
        .and_then(|v| v.as_array())
        .expect("packaged sources array");
    for entry in sources {
        let cid = entry
            .get("capsuleId")
            .and_then(|v| v.as_str())
            .expect("capsuleId");
        let digest = entry
            .get("digest")
            .and_then(|v| v.as_str())
            .expect("digest");
        let section_marker = format!("\"{cid}\":");
        let sec_start = worker_js
            .find(&section_marker)
            .unwrap_or_else(|| panic!("worker missing capsule {cid}"));
        let section = &worker_js[sec_start..];
        let worker_digest = extract_js_string_literal(section, "digest: ");
        let worker_source = extract_js_string_literal(section, "source: ");
        assert_eq!(worker_digest, digest, "{cid}: worker digest field mismatch");
        assert_eq!(
            sha256_hex(&worker_source),
            digest,
            "{cid}: worker embedded source bytes SHA-256 mismatch"
        );
    }
}

#[test]
fn sourcecore_custom_params_mark_reference_false_and_report_not_verified() {
    let rm = get_capsule("racemind-undercut").expect("racemind capsule");
    let mut exact = BTreeMap::new();
    exact.insert("gap_to_rival_s".to_string(), json!(2.4));
    exact.insert("fresh_tyre_advantage_s_per_lap".to_string(), json!(0.6));
    exact.insert("assumed_laps_until_rival_pits".to_string(), json!(5));
    let exact_payload =
        preflight_worker_request(rm, "rm-baseline", &exact, None).expect("exact ok");
    assert!(exact_payload.is_reference_input);

    let mut custom = exact.clone();
    custom.insert("gap_to_rival_s".to_string(), json!(3.1));
    let custom_payload =
        preflight_worker_request(rm, "rm-baseline", &custom, None).expect("custom ok");
    assert!(!custom_payload.is_reference_input);

    let rep = build_proof_report(
        "racemind-undercut",
        "rm-baseline",
        &json!({ "is_viable": false, "projected_gain_s": 3.0, "margin_s": -0.1 }),
        None,
    )
    .expect("proof report");
    assert_eq!(rep.comparison.status, "NOT_VERIFIED");
}

#[test]
fn defense_numeric_select_options_preserve_json_numbers_and_affect_simulation() {
    let track = get_defense_track("motorsport-lap-delta").expect("motorsport defense track");
    let param = track
        .parameters
        .iter()
        .find(|p| p.id == "samplingResolutionMeters")
        .expect("samplingResolutionMeters param");
    let opts = param
        .extra
        .get("options")
        .and_then(|v| v.as_array())
        .expect("options array");
    let keys: Vec<String> = opts
        .iter()
        .map(|o| defense_option_value_key(o.get("value").expect("option value")))
        .collect();
    assert_eq!(keys, vec!["2", "5", "10", "25", "50"]);

    let v2 = parse_defense_select_value(opts, "2");
    let v50 = parse_defense_select_value(opts, "50");
    assert!(v2.is_number() && v2.as_f64() == Some(2.0));
    assert!(v50.is_number() && v50.as_f64() == Some(50.0));

    let base = get_default_parameters("motorsport-lap-delta");
    let mut cf2 = base.clone();
    cf2.as_object_mut()
        .expect("object")
        .insert("samplingResolutionMeters".to_string(), v2);
    let mut cf50 = base.clone();
    cf50.as_object_mut()
        .expect("object")
        .insert("samplingResolutionMeters".to_string(), v50);
    let r2 = run_counterfactual_comparison("motorsport-lap-delta", &base, &cf2, None);
    let r50 = run_counterfactual_comparison("motorsport-lap-delta", &base, &cf50, None);
    assert_ne!(
        r2.metric_deltas, r50.metric_deltas,
        "2m vs 50m resolution must produce distinct counterfactual deltas"
    );
}

#[test]
fn proofcast_multiverse_and_mission_routes_avoid_silent_fallbacks_and_wrong_links() {
    let bad_proofcast = render_route("/proofcast/nonexistent-role");
    assert!(
        bad_proofcast.contains("SYSTEM NOT FOUND"),
        "/proofcast/nonexistent-role must render NotFoundPage"
    );
    let bad_mission = render_route("/roleforge/mission/nonexistent-mission");
    assert!(
        bad_mission.contains("SYSTEM NOT FOUND"),
        "/roleforge/mission/nonexistent-mission must render NotFoundPage"
    );

    let live_f1 = render_route("/multiverse/live-f1");
    assert!(
        !live_f1.contains("href=\"/handoff/racemind\""),
        "/multiverse/live-f1 must not mislink to /handoff/racemind"
    );
    let vyapar = render_route("/multiverse/vyaparpulse");
    assert!(
        !vyapar.contains("href=\"/handoff/ea-fc\""),
        "/multiverse/vyaparpulse must not mislink to /handoff/ea-fc"
    );
    let racemind = render_route("/multiverse/racemind");
    assert!(
        racemind.contains("href=\"/handoff/racemind\""),
        "/multiverse/racemind should link to its real handover pack"
    );
}
