use frontier_core::forge::{
    ForgeEdge, MAX_BLUEPRINT_JSON_BYTES, preset_blueprints, serialize_blueprint,
};
use frontier_core::handoff::{OWNERSHIP_RECORDS, get_handoff_registry_health};
use frontier_core::sourcecore::{EventIdentity, get_capsule};
use frontier_web::app::App;
use frontier_web::pages::forge::parse_and_validate_blueprint_json;
use frontier_web::pages::roleforge::compile_jd_preview;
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
