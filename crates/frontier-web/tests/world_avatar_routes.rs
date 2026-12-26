use frontier_web::components::world::avatar_fallback::AvatarFallback;
use frontier_web::components::world::bridge::{
    CockpitCameraConfig, InboundCommand, PerspectiveMode, QualityTier, TimeOfDay, TouchInputState,
    WorldBridgeTelemetry, WorldQueryParams, WorldUiState,
};
use frontier_web::components::world::fallback_2d::WorldFallback;
use frontier_web::components::world::hotbar::HOTBAR_ITEMS;
use frontier_web::components::world::hud::WorldHUD;
use frontier_web::pages::avatar::AvatarPage;
use frontier_web::pages::world::WorldPage;
use frontier_web::state::{AppState, MemoryStorage, SafeStorage};
use leptos::prelude::*;
use leptos_router::components::Router;
use leptos_router::location::RequestUrl;
use std::fs;
use std::path::Path;

fn render_ssr<F, V>(view_fn: F) -> String
where
    F: FnOnce() -> V + Send + 'static,
    V: IntoView + 'static,
{
    let owner = Owner::new();
    owner.with(|| {
        let local = SafeStorage::new(Box::new(MemoryStorage::default()));
        provide_context(AppState::new_with_storage(&local));
        provide_context(RequestUrl::new(
            "https://asish-engineering-world.vercel.app/world",
        ));
        view! {
            <Router>
                {view_fn()}
            </Router>
        }
        .to_html()
    })
}

fn collect_rs_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_rs_files(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path);
            }
        }
    }
}

#[test]
fn world_route_ssr_exposes_mount_status_canvas_boot_and_hotbar() {
    let html = render_ssr(WorldPage);
    assert!(
        html.contains("data-testid=\"world-mount-status\""),
        "missing world-mount-status testid"
    );
    assert!(
        html.contains("data-world-ready=\"false\""),
        "initial world-mount-status must start false"
    );
    assert!(
        html.contains("id=\"frontier-world-canvas\""),
        "missing canonical #frontier-world-canvas"
    );
    assert!(html.contains("href=\"/\""), "missing visible home link");
    assert!(html.contains("ENTER"), "missing Boot ENTER CTA");

    let hud_html = render_ssr(|| {
        let ui = WorldUiState::new(WorldQueryParams::parse("?quality=low"));
        ui.show_boot.set(false);
        provide_context(ui);
        view! { <WorldHUD ui=ui /> }
    });
    assert!(hud_html.contains("XYZ:"), "missing XYZ telemetry readout");
    assert!(
        hud_html.contains("FIRST-PERSON"),
        "missing default FIRST-PERSON perspective indicator"
    );
    assert!(
        hud_html.contains("frontier-hotbar"),
        "missing .frontier-hotbar"
    );
    assert!(
        hud_html.contains("frontier-audio"),
        "missing .frontier-audio controls"
    );
    assert_eq!(HOTBAR_ITEMS.len(), 8, "hotbar must have exactly 8 items");
}

#[test]
fn avatar_route_ssr_exposes_controls_preview_and_links() {
    let html = render_ssr(AvatarPage);
    assert!(html.contains("ASISH Race Engineer"));
    assert!(html.contains("href=\"/world\""));
    assert!(html.contains("href=\"/recruiter\""));
    assert!(html.contains("data-testid=\"avatar-preview\""));
    assert!(html.contains("data-angle=\"0\""));
    assert!(html.contains("id=\"frontier-avatar-canvas\""));
    assert!(html.contains("Front"));
    assert!(html.contains("Side"));
    assert!(html.contains("Back"));
}

#[test]
fn fallback_components_render_accessible_2d_map_and_portrait() {
    let world_fb = render_ssr(WorldFallback);
    assert!(world_fb.contains("2D ENGINEERING WORLD MAP ACTIVE"));
    assert!(world_fb.contains("ALL 7 FACILITIES OPERATIONAL"));
    assert!(world_fb.contains("/Asish_Oliver_M_Resume.pdf"));
    assert!(world_fb.contains("<svg"));

    let avatar_fb = render_ssr(AvatarFallback);
    assert!(avatar_fb.contains("3D preview unavailable"));
    assert!(avatar_fb.contains("/world/avatar/asish-race-engineer.png"));
}

#[test]
fn world_query_params_parse_all_supported_flags() {
    let parsed = WorldQueryParams::parse(
        "?quality=low&experience=motorsport&mode=showcase&layer=algorithm&roleforge=true&preset=monza",
    );
    assert_eq!(parsed.quality, QualityTier::Low);
    assert_eq!(parsed.experience.as_deref(), Some("motorsport"));
    assert_eq!(parsed.mode.as_deref(), Some("showcase"));
    assert_eq!(parsed.layer.as_deref(), Some("algorithm"));
    assert!(parsed.roleforge);
    assert_eq!(parsed.preset.as_deref(), Some("monza"));

    let default_parsed = WorldQueryParams::parse("");
    assert_eq!(default_parsed.quality, QualityTier::Medium);
    assert!(default_parsed.experience.is_none());
    assert!(!default_parsed.roleforge);

    let high_parsed = WorldQueryParams::parse("?quality=high&mode=proof&layer=evidence");
    assert_eq!(high_parsed.quality, QualityTier::High);
    assert_eq!(high_parsed.mode.as_deref(), Some("proof"));
    assert_eq!(high_parsed.layer.as_deref(), Some("evidence"));
}

#[test]
fn inbound_command_json_matches_frontier_world_bridge_contract() {
    let block = serde_json::to_value(InboundCommand::SetGameplayBlocked(true)).unwrap();
    assert_eq!(
        block,
        serde_json::json!({ "type": "setGameplayBlocked", "payload": true })
    );

    let persp =
        serde_json::to_value(InboundCommand::SetPerspective(PerspectiveMode::ThirdPerson)).unwrap();
    assert_eq!(
        persp,
        serde_json::json!({ "type": "setPerspective", "payload": "third-person" })
    );

    let toggle = serde_json::to_value(InboundCommand::TogglePerspective).unwrap();
    assert_eq!(toggle, serde_json::json!({ "type": "togglePerspective" }));

    let quality = serde_json::to_value(InboundCommand::SetQuality(QualityTier::Low)).unwrap();
    assert_eq!(
        quality,
        serde_json::json!({ "type": "setQuality", "payload": "low" })
    );

    let tod = serde_json::to_value(InboundCommand::SetTimeOfDay(TimeOfDay::Night)).unwrap();
    assert_eq!(
        tod,
        serde_json::json!({ "type": "setTimeOfDay", "payload": "night" })
    );

    let touch = serde_json::to_value(InboundCommand::SetTouchInput(TouchInputState {
        forward: true,
        ..Default::default()
    }))
    .unwrap();
    assert_eq!(touch["type"], "setTouchInput");
    assert_eq!(touch["payload"]["forward"], true);
    assert_eq!(touch["payload"]["backward"], false);

    let cockpit = serde_json::to_value(InboundCommand::SetCockpitCamera(CockpitCameraConfig {
        fov: 72.0,
        seat_height: 0.04,
    }))
    .unwrap();
    assert_eq!(cockpit["type"], "setCockpitCamera");
    assert_eq!(cockpit["payload"]["fov"], 72.0);

    let snap_json = serde_json::json!({
        "mode": "explore",
        "x": -12.0,
        "y": 0.5,
        "z": 7.2,
        "yaw": 0.0,
        "pitch": 0.0,
        "perspective": "first-person",
        "quality": "low",
        "audioMuted": true,
        "droneTourActive": false,
        "cockpitMode": false,
        "avatarAngle": 0.0,
        "timeOfDay": "day",
        "fps": 60.0,
        "frameTimeMs": 16.6,
        "entityCount": 120,
        "contextLost": false,
        "lastEngineGain": 0.0,
        "lastEngineFreq": 65.0,
        "lastEngineCutoff": 300.0,
        "stationPrompt": null,
        "drive": {
            "active": false,
            "speedMps": 0.0,
            "speedKmh": 0.0,
            "throttle": 0.0,
            "brake": 0.0,
            "steering": 0.0,
            "yaw": 0.0,
            "x": -45.0,
            "z": 0.0,
            "lapProgress": 0.0,
            "lapTimeS": 0.0,
            "sector": 1,
            "collisions": 0,
            "completed": false,
            "wallContact": false,
            "valid": true
        },
        "tick": 10
    });
    let snap: WorldBridgeTelemetry = serde_json::from_value(snap_json).unwrap();
    assert_eq!(snap.x, -12.0);
    assert_eq!(snap.perspective, PerspectiveMode::FirstPerson);
    assert_eq!(snap.quality, QualityTier::Low);
}

#[test]
fn gameplay_blocked_and_escape_priority_work_deterministically() {
    let owner = Owner::new();
    owner.with(|| {
        let local = SafeStorage::new(Box::new(MemoryStorage::default()));
        let app_state = AppState::new_with_storage(&local);
        let ui = WorldUiState::new(WorldQueryParams::parse("?quality=low"));

        // Boot screen blocks gameplay initially.
        assert!(ui.is_gameplay_blocked_untracked(&app_state));
        ui.show_boot.set(false);
        assert!(!ui.is_gameplay_blocked_untracked(&app_state));

        // WebGL context loss and active Director showcase block gameplay cleanly.
        ui.context_lost.set(true);
        assert!(ui.is_gameplay_blocked_untracked(&app_state));
        assert!(ui.is_gameplay_blocked_tracked(&app_state));
        ui.context_lost.set(false);
        ui.showcase_active.set(true);
        assert!(ui.is_gameplay_blocked_untracked(&app_state));
        assert!(ui.is_gameplay_blocked_tracked(&app_state));
        ui.showcase_active.set(false);
        assert!(!ui.is_gameplay_blocked_untracked(&app_state));

        // Opening CLI, Map, or Directory each blocks gameplay consistently.
        app_state.cli_open.set(true);
        assert!(ui.is_gameplay_blocked_untracked(&app_state));
        app_state.cli_open.set(false);
        assert!(!ui.is_gameplay_blocked_untracked(&app_state));

        app_state.minimap_open.set(true);
        assert!(ui.is_gameplay_blocked_untracked(&app_state));
        app_state.minimap_open.set(false);

        app_state.directory_open.set(true);
        assert!(ui.is_gameplay_blocked_untracked(&app_state));
        app_state.directory_open.set(false);
        assert!(!ui.is_gameplay_blocked_untracked(&app_state));

        // Layered overlays close strictly one at a time via Escape.
        app_state.minimap_open.set(true);
        ui.active_station_modal.set(Some("f1_car_inspect".into()));
        ui.experience_modal_open.set(true);
        ui.inspector_open.set(true);
        assert!(ui.is_gameplay_blocked_untracked(&app_state));

        assert!(ui.close_top_overlay(&app_state));
        assert!(!ui.inspector_open.get_untracked());
        assert!(ui.experience_modal_open.get_untracked());

        assert!(ui.close_top_overlay(&app_state));
        assert!(!ui.experience_modal_open.get_untracked());
        assert!(ui.active_station_modal.get_untracked().is_some());

        assert!(ui.close_top_overlay(&app_state));
        assert!(ui.active_station_modal.get_untracked().is_none());
        assert!(app_state.minimap_open.get_untracked());

        assert!(ui.close_top_overlay(&app_state));
        assert!(!app_state.minimap_open.get_untracked());
        assert!(!ui.is_gameplay_blocked_untracked(&app_state));
        assert!(!ui.close_top_overlay(&app_state));
    });
}

#[test]
fn director_evidence_lookup_and_lap_simulator_use_canonical_core() {
    assert!(
        frontier_core::frontier_director::get_evidence_record("ev-motorsport").is_some(),
        "default evidence record key ev-motorsport must exist"
    );
    assert!(
        frontier_core::garage::SETUP_PRESETS
            .iter()
            .any(|p| p.id == "monza_skinny_wing"),
        "monza_skinny_wing preset missing"
    );
    assert!(
        frontier_core::garage::SETUP_PRESETS
            .iter()
            .any(|p| p.id == "monaco_max_downforce"),
        "monaco_max_downforce preset missing"
    );

    let circuit = &frontier_core::garage::GARAGE_CIRCUITS[0];
    let low = frontier_web::components::world::station_modal::resolve_lap_sim_setup("low");
    let med = frontier_web::components::world::station_modal::resolve_lap_sim_setup("med");
    let high = frontier_web::components::world::station_modal::resolve_lap_sim_setup("high");

    assert_ne!(
        low.front_wing_angle_deg, high.front_wing_angle_deg,
        "low and high aero presets must resolve distinct front wing angles"
    );
    assert_eq!(
        high.front_wing_angle_deg,
        frontier_core::garage::SETUP_PRESETS
            .iter()
            .find(|p| p.id == "monaco_max_downforce")
            .unwrap()
            .setup
            .front_wing_angle_deg
    );

    let t_low = frontier_core::garage::simulate_vehicle_setup(&low, circuit).simulated_lap_time_sec;
    let t_med = frontier_core::garage::simulate_vehicle_setup(&med, circuit).simulated_lap_time_sec;
    let t_high =
        frontier_core::garage::simulate_vehicle_setup(&high, circuit).simulated_lap_time_sec;
    assert!(t_low > 60.0 && t_low < 120.0);
    assert!(t_med > 60.0 && t_med < 120.0);
    assert!(t_high > 60.0 && t_high < 120.0);
    assert_ne!(t_low, t_high, "low and high aero lap times must differ");
    assert_ne!(t_low, t_med, "low and balanced lap times must differ");
    assert_ne!(t_high, t_med, "high and balanced lap times must differ");
    assert!(
        frontier_core::strategy::TireCompound::Soft
            .physics()
            .pace_offset_sec
            < 0.0
    );
    assert!(
        frontier_core::strategy::TireCompound::Hard
            .physics()
            .pace_offset_sec
            > 0.0
    );
}

#[test]
fn ambient_fx_omits_canvas_on_3d_routes_and_preserves_markers_on_home() {
    let home_html = Owner::new().with(|| {
        provide_context(RequestUrl::new(
            "https://asish-engineering-world.vercel.app/",
        ));
        view! { <frontier_web::app::App /> }.to_html()
    });
    assert!(home_html.contains("data-ambient=\"minecraft-atmosphere\""));
    assert!(home_html.contains("data-ambient=\"cursor-telemetry-fx\""));
    assert_eq!(
        home_html.matches("<canvas").count(),
        2,
        "home route should mount both ambient <canvas> layers"
    );

    for route in ["/world", "/avatar"] {
        let html = Owner::new().with(|| {
            provide_context(RequestUrl::new(&format!(
                "https://asish-engineering-world.vercel.app{route}"
            )));
            view! { <frontier_web::app::App /> }.to_html()
        });
        assert!(
            html.contains("data-ambient=\"minecraft-atmosphere\"")
                && html.contains("data-ambient=\"cursor-telemetry-fx\""),
            "{route} must keep ambient wrapper markers"
        );
        let canvas_count = html.matches("<canvas").count();
        let expected_id = if route == "/world" {
            "id=\"frontier-world-canvas\""
        } else {
            "id=\"frontier-avatar-canvas\""
        };
        assert_eq!(
            canvas_count, 1,
            "{route} must render only its 3D <canvas>, found {canvas_count}"
        );
        assert!(
            html.contains(expected_id),
            "{route} missing expected {expected_id}"
        );
    }
}

#[test]
fn hygiene_zero_unsafe_inner_html_or_unwrap_in_frontier_web_src() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src_dir = manifest_dir.join("src");
    let mut files = Vec::new();
    collect_rs_files(&src_dir, &mut files);
    assert!(!files.is_empty());

    let mut violations = Vec::new();
    for file in files {
        let content = fs::read_to_string(&file).unwrap();
        let prod_code = content.split("#[cfg(test)]").next().unwrap_or(&content);
        for (idx, line) in prod_code.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            if trimmed.contains("unsafe ") || trimmed.contains("unsafe{") {
                violations.push(format!("{}:{} unsafe", file.display(), idx + 1));
            }
            if trimmed.contains("inner_html") {
                violations.push(format!("{}:{} inner_html", file.display(), idx + 1));
            }
            if trimmed.contains(".unwrap()") {
                violations.push(format!("{}:{} .unwrap()", file.display(), idx + 1));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "Hygiene violations found:\n{}",
        violations.join("\n")
    );
}
