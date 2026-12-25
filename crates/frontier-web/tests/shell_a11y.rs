use frontier_core::cli::{autocomplete_cli, cli_commands, execute_cli_command};
use frontier_data::CHROME_CSS_VARIABLES;
use frontier_web::components::cli_modal::{
    TabAction, TabTrapDecision, decide_cli_tab, decide_focus_trap_tab, is_cli_toggle_key,
};
use frontier_web::components::voxel_ui::VoxelLampTone;
use frontier_web::router::{ALL_ROUTE_PATTERNS, resolve_route_meta};
use frontier_web::state::{ADVANCEMENT_STORAGE_KEY, MemoryStorage, SafeStorage, StorageBackend};
use leptos::prelude::RenderHtml;
use std::fs;
use std::path::Path;

#[test]
fn cli_registry_and_autocomplete_match_canonical_commands() {
    let cmds = cli_commands();
    assert_eq!(cmds.len(), 14, "13 canonical commands + clear");
    assert!(cmds.iter().any(|c| c.name == "help"));
    assert!(cmds.iter().any(|c| c.name == "telemetry"));
    assert!(cmds.iter().any(|c| c.name == "clear"));

    assert!(autocomplete_cli("").is_empty());
    assert!(autocomplete_cli("   ").is_empty());
    assert_eq!(autocomplete_cli("tel"), vec!["telemetry"]);
    assert_eq!(autocomplete_cli("CO"), vec!["contact"]);
    assert!(autocomplete_cli("zzzunknown").is_empty());

    let s_matches = autocomplete_cli("s");
    assert!(s_matches.contains(&"sysinfo"));
    assert!(s_matches.contains(&"strategy"));
    assert!(s_matches.contains(&"silicon"));

    let help = execute_cli_command("help");
    assert_eq!(help.status, "success");
    assert!(help.output.contains("QUAKE CLI v2.4"));
}

#[test]
fn cli_tab_autocomplete_never_blocks_shift_tab_or_empty_matches() {
    assert_eq!(decide_cli_tab("tel", true), TabAction::PassThrough);
    assert_eq!(decide_cli_tab("zzzunknown", false), TabAction::PassThrough);
    assert_eq!(decide_cli_tab("", false), TabAction::PassThrough);
    assert_eq!(
        decide_cli_tab("gar", false),
        TabAction::Complete("garage ".to_string())
    );
    match decide_cli_tab("s", false) {
        TabAction::ShowMatches(matches) => {
            assert!(matches.len() > 1);
            assert!(matches.contains(&"silicon"));
        }
        other => panic!("expected ShowMatches, got {other:?}"),
    }
}

#[test]
fn cli_focus_trap_wraps_cleanly_in_both_directions() {
    assert_eq!(
        decide_focus_trap_tab(0, None, false),
        TabTrapDecision::Block
    );
    assert_eq!(
        decide_focus_trap_tab(4, None, false),
        TabTrapDecision::FocusIndex(0)
    );
    assert_eq!(
        decide_focus_trap_tab(4, None, true),
        TabTrapDecision::FocusIndex(3)
    );
    assert_eq!(
        decide_focus_trap_tab(4, Some(3), false),
        TabTrapDecision::FocusIndex(0)
    );
    assert_eq!(
        decide_focus_trap_tab(4, Some(0), true),
        TabTrapDecision::FocusIndex(3)
    );
    assert_eq!(
        decide_focus_trap_tab(4, Some(1), false),
        TabTrapDecision::AllowDefault
    );
    assert_eq!(
        decide_focus_trap_tab(4, Some(2), true),
        TabTrapDecision::AllowDefault
    );
}

#[test]
fn cli_toggle_key_ignores_input_fields() {
    assert!(is_cli_toggle_key("`", false));
    assert!(is_cli_toggle_key("~", false));
    assert!(!is_cli_toggle_key("`", true));
    assert!(!is_cli_toggle_key("~", true));
    assert!(!is_cli_toggle_key("a", false));
}

#[test]
fn safe_storage_swallows_security_errors_without_panicking() {
    struct DeniedStorage;
    impl StorageBackend for DeniedStorage {
        fn get_item(&self, _key: &str) -> Result<Option<String>, String> {
            Err("SecurityError: storage denied".to_string())
        }
        fn set_item(&self, _key: &str, _value: &str) -> Result<(), String> {
            Err("SecurityError: storage denied".to_string())
        }
        fn remove_item(&self, _key: &str) -> Result<(), String> {
            Err("SecurityError: storage denied".to_string())
        }
    }

    let safe = SafeStorage::new(Box::new(DeniedStorage));
    assert_eq!(safe.get_item(ADVANCEMENT_STORAGE_KEY), None);
    assert!(!safe.set_item(ADVANCEMENT_STORAGE_KEY, "[\"FIRST_FOOTPRINT\"]"));
    assert!(!safe.remove_item(ADVANCEMENT_STORAGE_KEY));

    let mem = SafeStorage::new(Box::new(MemoryStorage::default()));
    assert!(mem.set_item("k", "v"));
    assert_eq!(mem.get_item("k").as_deref(), Some("v"));
    assert!(mem.remove_item("k"));
    assert_eq!(mem.get_item("k"), None);
}

#[test]
fn router_covers_all_canonical_routes_and_static_precedence() {
    let required = [
        "/",
        "/about",
        "/avatar",
        "/chaos",
        "/cli",
        "/contact",
        "/dossier",
        "/engineering",
        "/engineering/history",
        "/engineering/lab",
        "/engineering/xray",
        "/experience",
        "/experience/:slug",
        "/experience/:slug/evidence",
        "/forge",
        "/garage",
        "/handoff",
        "/handoff/decisions",
        "/handoff/feedback",
        "/handoff/ownership",
        "/handoff/reviews",
        "/handoff/tasks",
        "/handoff/walkthroughs",
        "/handoff/:project",
        "/multiverse",
        "/multiverse/:slug",
        "/multiverse/:slug/engineering",
        "/observatory",
        "/profile",
        "/projects",
        "/projects/:slug",
        "/proofcast",
        "/proofcast/:role",
        "/recruiter",
        "/roleforge",
        "/roleforge/defense",
        "/roleforge/defense/:track",
        "/roleforge/mission/:id",
        "/roleforge/passport",
        "/roleforge/review",
        "/roleforge/role/:slug",
        "/silicon",
        "/sourcecore",
        "/sourcecore/:capsule",
        "/strategy",
        "/summary",
        "/telemetry",
        "/visit",
        "/work",
        "/work/:slug",
        "/world",
    ];

    for route in required {
        assert!(
            ALL_ROUTE_PATTERNS.contains(&route),
            "ALL_ROUTE_PATTERNS missing required route: {route}"
        );
    }

    let handoff_decisions_idx = ALL_ROUTE_PATTERNS
        .iter()
        .position(|r| *r == "/handoff/decisions")
        .unwrap();
    let handoff_param_idx = ALL_ROUTE_PATTERNS
        .iter()
        .position(|r| *r == "/handoff/:project")
        .unwrap();
    assert!(
        handoff_decisions_idx < handoff_param_idx,
        "static /handoff/decisions must precede /handoff/:project"
    );

    let meta = resolve_route_meta("/garage");
    assert!(meta.title.contains("GARAGE"));
    assert_ne!(
        resolve_route_meta("/handoff/decisions").title,
        resolve_route_meta("/handoff/foo").title
    );
}

#[test]
fn shell_markup_preserves_skip_link_order_aria_and_headings() {
    let app_html = frontier_web::app::render_shell_contract_html("/");
    let skip_idx = app_html
        .find("href=\"#main-content\"")
        .expect("skip link missing");
    let ambient_idx = app_html
        .find("data-ambient=\"minecraft-atmosphere\"")
        .expect("ambient marker missing");
    let cursor_idx = app_html
        .find("data-ambient=\"cursor-telemetry-fx\"")
        .expect("cursor FX marker missing");
    let cli_idx = app_html
        .find("id=\"cli-trigger-btn\"")
        .expect("CLI trigger button missing");
    let nav_idx = app_html
        .find("aria-label=\"Primary navigation\"")
        .expect("Primary navigation landmark missing");

    assert!(skip_idx < ambient_idx, "skip link must precede ambient FX");
    assert!(skip_idx < cursor_idx, "skip link must precede cursor FX");
    assert!(skip_idx < cli_idx, "skip link must precede CLI pill");
    assert!(skip_idx < nav_idx, "skip link must precede <nav>");

    assert!(app_html.contains("id=\"main-content\""));
    assert!(app_html.contains("aria-expanded="));
    assert!(app_html.contains("aria-controls=\"mobile-nav-drawer\""));
    assert!(
        !app_html.contains("<h4"),
        "HomePage must not skip heading levels to h4"
    );

    let work_nav_html = frontier_web::components::nav::render_static_for_path("/work");
    assert!(work_nav_html.contains("href=\"/work\""));
    assert!(work_nav_html.contains("aria-current=\"page\""));

    let dialog_html = frontier_web::components::cli_modal::render_open_dialog_contract_html();
    assert!(dialog_html.contains("role=\"dialog\""));
    assert!(dialog_html.contains("aria-modal=\"true\""));
    assert!(dialog_html.contains("aria-label=\"Engineering shell command input\""));
    assert!(dialog_html.contains("cli-prompt-input"));
    assert!(dialog_html.contains("role=\"log\""));
    assert!(dialog_html.contains("aria-live=\"polite\""));

    let lamp_html = leptos::prelude::view! {
        <frontier_web::components::voxel_ui::VoxelStatusLamp tone=VoxelLampTone::Emerald label="OK" />
    }
    .to_html();
    assert!(lamp_html.contains("voxel-lamp-emerald"));
}

#[test]
fn stylesheets_preserve_cursors_print_rules_and_chrome_tokens() {
    let style_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("style");
    for name in [
        "voxel-tokens.css",
        "voxel-materials.css",
        "voxel-components.css",
        "chrome-era.css",
        "globals.css",
        "tailwind-input.css",
    ] {
        assert!(
            style_dir.join(name).exists(),
            "missing stylesheet: crates/frontier-web/style/{name}"
        );
    }

    let globals = fs::read_to_string(style_dir.join("globals.css")).unwrap();
    for cursor in [
        "/cursors/minecraft-arrow.png",
        "/cursors/minecraft-hand.png",
        "/cursors/minecraft-text.png",
        "/cursors/minecraft-grab.png",
        "/cursors/minecraft-denied.png",
    ] {
        assert!(
            globals.contains(cursor),
            "globals.css missing cursor {cursor}"
        );
    }
    assert!(globals.contains("@media print"));
    assert!(globals.contains("overflow-x: hidden"));

    let chrome = fs::read_to_string(style_dir.join("chrome-era.css")).unwrap();
    for (var, val) in CHROME_CSS_VARIABLES.iter() {
        assert!(
            chrome.contains(var) && chrome.contains(val),
            "chrome-era.css missing {var}: {val}"
        );
    }

    let input = fs::read_to_string(style_dir.join("tailwind-input.css")).unwrap();
    assert!(input.contains("@import \"tailwindcss\" source(none);"));
    assert!(input.contains("@source \"../src\";"));
    assert!(input.contains("@source \"../index.html\";"));
}
