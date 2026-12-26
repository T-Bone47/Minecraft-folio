use frontier_data::{FACILITIES, PROJECTS, SITE_COUNTS};
use frontier_web::app::App;
use frontier_web::components::voxel_ui::VoxelModal;
use frontier_web::pages::contact::{
    safe_fallback_email, safe_https_linkedin, safe_mailto, validate_contact_fields,
};
use leptos::prelude::{ElementChild, Owner, RenderHtml, RwSignal, provide_context, view};
use leptos_router::location::RequestUrl;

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

fn assert_sequential_headings(html: &str, route: &str) {
    let levels = extract_heading_levels(html);
    assert!(
        !levels.is_empty(),
        "{route}: expected at least one heading element"
    );
    assert_eq!(
        levels[0], 1,
        "{route}: first heading must be h1, got sequence {levels:?}"
    );
    let h1_count = levels.iter().filter(|&&l| l == 1).count();
    assert_eq!(
        h1_count, 1,
        "{route}: expected exactly one h1, got {h1_count} in {levels:?}"
    );
    for pair in levels.windows(2) {
        let prev = pair[0];
        let next = pair[1];
        assert!(
            next <= prev + 1,
            "{route}: skipped heading level h{prev} -> h{next} in {levels:?}"
        );
    }
}

fn assert_dynamic_counts_clean(html: &str, route: &str) {
    let lower = html.to_lowercase();
    assert!(
        !lower.contains("7 systems"),
        "{route}: found stale hardcoded '7 systems'"
    );
    assert!(
        !lower.contains("seven systems"),
        "{route}: found stale hardcoded 'seven systems'"
    );
    assert!(
        !lower.contains("6 hubs"),
        "{route}: found stale hardcoded '6 hubs'"
    );
    assert!(
        !lower.contains("six hubs"),
        "{route}: found stale hardcoded 'six hubs'"
    );
}

#[test]
fn recruiter_query_param_orders_role_resumes_correctly() {
    let ai_html = render_route("/recruiter?role=ai-ml");
    let ai_first = ai_html
        .find("data-role-resume=\"ai-ml\"")
        .expect("missing ai-ml card");
    let swe_second = ai_html
        .find("data-role-resume=\"software-engineering\"")
        .expect("missing software-engineering card");
    assert!(
        ai_first < swe_second,
        "?role=ai-ml must render ai-ml card before software-engineering card"
    );
    assert!(ai_html.contains(&format!("ALL {} SYSTEMS", SITE_COUNTS.systems)));
    assert!(ai_html.contains("id=\"main-content\""));
    assert_sequential_headings(&ai_html, "/recruiter?role=ai-ml");
    assert_dynamic_counts_clean(&ai_html, "/recruiter?role=ai-ml");

    let swe_html = render_route("/recruiter?role=software-engineering");
    let swe_first = swe_html
        .find("data-role-resume=\"software-engineering\"")
        .expect("missing software-engineering card");
    let ai_second = swe_html
        .find("data-role-resume=\"ai-ml\"")
        .expect("missing ai-ml card");
    assert!(
        swe_first < ai_second,
        "?role=software-engineering must render software-engineering card before ai-ml card"
    );
    assert_sequential_headings(&swe_html, "/recruiter?role=software-engineering");
}

#[test]
fn dossier_renders_all_four_tracks_with_real_shas_and_verification_levels() {
    let cases = [
        (
            "motorsport",
            "975836a2df0e50f9d8be25005ad010168241f985",
            "REPOSITORY_DOCUMENTED",
        ),
        (
            "systems",
            "975836a2df0e50f9d8be25005ad010168241f985",
            "REPOSITORY_DOCUMENTED",
        ),
        (
            "aiml",
            "850d3c97e4fdf4aa37112efdde2e1eb7bfbd992d",
            "UNVERIFIED",
        ),
        (
            "architect",
            "d943caf7e3ef61d6ea60541c499bcb5625cc2fc9",
            "PORTFOLIO_MEASURED",
        ),
    ];

    for (track, expected_sha, expected_level) in cases {
        let route = format!("/dossier?track={track}");
        let html = render_route(&route);
        assert!(
            html.contains("id=\"main-content\""),
            "{route}: missing main-content"
        );
        assert!(
            html.contains(expected_sha),
            "{route}: missing commit SHA {expected_sha}"
        );
        assert!(
            html.contains(expected_level),
            "{route}: missing verification level {expected_level}"
        );
        assert!(
            html.contains("overflow-x-hidden") && html.contains("min-w-0"),
            "{route}: must guard against 390x844 horizontal overflow"
        );
        assert_sequential_headings(&html, &route);
        assert_dynamic_counts_clean(&html, &route);
    }
}

#[test]
fn work_and_projects_render_all_nine_systems_and_unknown_slug_renders_not_found() {
    assert_eq!(PROJECTS.len(), 9);
    assert_eq!(SITE_COUNTS.systems, 9);

    for route in ["/work", "/projects"] {
        let html = render_route(route);
        assert!(
            html.contains("id=\"main-content\""),
            "{route}: missing main-content"
        );
        assert_sequential_headings(&html, route);
        assert_dynamic_counts_clean(&html, route);
        assert!(
            html.contains(&format!(
                "{} / {}",
                SITE_COUNTS.systems, SITE_COUNTS.systems
            )),
            "{route}: missing dynamic system count"
        );
        for project in PROJECTS.iter() {
            assert!(
                html.contains(&format!("/work/{}", project.slug)),
                "{route}: missing link for project {}",
                project.slug
            );
            if let Some(repo) = project.links.repository.as_deref() {
                assert!(
                    repo.starts_with("https://"),
                    "project {} repository URL must use https://",
                    project.slug
                );
                assert!(
                    html.contains(repo),
                    "{route}: missing repo link {repo} for {}",
                    project.slug
                );
            }
        }
    }

    let detail_html = render_route("/work/live-f1-intelligence");
    assert!(detail_html.contains("id=\"main-content\""));
    assert_sequential_headings(&detail_html, "/work/live-f1-intelligence");
    for chapter in ["01", "02", "03", "04", "05", "06", "07", "08", "09", "10"] {
        assert!(
            detail_html.contains(&format!(">{chapter}<")),
            "missing chapter badge {chapter} in /work/live-f1-intelligence"
        );
    }

    let proj_detail_html = render_route("/projects/racemind-ai");
    assert!(proj_detail_html.contains("RaceMind-AI"));
    assert_sequential_headings(&proj_detail_html, "/projects/racemind-ai");

    for bad in ["/work/nonexistent-system", "/projects/nonexistent-system"] {
        let html = render_route(bad);
        assert!(
            html.contains("SYSTEM NOT FOUND"),
            "{bad}: should render NotFoundPage"
        );
        assert_sequential_headings(&html, bad);
    }
}

#[test]
fn part1_remaining_routes_preserve_main_landmark_headings_and_dynamic_counts() {
    let routes = [
        "/",
        "/summary",
        "/experience",
        "/experience/motorsport",
        "/experience/motorsport/evidence?layer=algorithm",
        "/about",
        "/contact",
        "/profile",
        "/visit",
    ];

    for route in routes {
        let html = render_route(route);
        assert!(
            html.contains("id=\"main-content\""),
            "{route}: missing <main id=\"main-content\">"
        );
        assert_sequential_headings(&html, route);
        assert_dynamic_counts_clean(&html, route);
    }

    let home = render_route("/");
    assert!(home.contains(&format!("{} SYSTEMS", SITE_COUNTS.systems)));
    assert!(home.contains(&format!(
        "{} INTERACTIVE FACILITIES",
        SITE_COUNTS.facilities
    )));

    let profile = render_route("/profile");
    assert!(profile.contains(&format!("{} HUBS", SITE_COUNTS.facilities)));
    assert!(profile.contains(&format!(
        "{} ENGINEERING FACILITIES",
        frontier_data::count_word(SITE_COUNTS.facilities, false).to_uppercase()
    )));
    assert_eq!(FACILITIES.len(), SITE_COUNTS.facilities);
    assert!(
        profile.contains("<svg"),
        "/profile should include pixel-art SVG voxel avatar preview"
    );

    let exp_bad = render_route("/experience/does-not-exist");
    assert!(exp_bad.contains("SYSTEM NOT FOUND"));
    let ev_bad = render_route("/experience/does-not-exist/evidence");
    assert!(ev_bad.contains("SYSTEM NOT FOUND"));

    let ev_algo = render_route("/experience/motorsport/evidence?layer=algorithm");
    assert!(ev_algo.contains("LAYER 3 OF 6"));

    let visit = render_route("/visit");
    assert!(visit.contains("Recruiter"));
    assert!(visit.contains("Developer"));
    assert!(visit.contains("AI/ML engineer"));
    assert!(visit.contains("Motorsport engineer"));
    assert!(visit.contains("Explorer"));
}

#[test]
fn voxel_modal_sets_negative_tabindex_for_escape_after_text_click() {
    let html = Owner::new().with(|| {
        let open = RwSignal::new(true);
        view! {
            <VoxelModal is_open=open title="Profile Dossier">
                <p>"Non-focusable body text"</p>
            </VoxelModal>
        }
        .to_html()
    });
    assert!(html.contains("role=\"dialog\""));
    assert!(
        html.contains("tabindex=\"-1\""),
        "VoxelModal dialog container must set tabindex=\"-1\" for Escape keyboard handling after clicking text"
    );
}

#[test]
fn contact_validation_delegates_to_canonical_rules() {
    let bad = validate_contact_fields("A", "not-an-email", "", "too short", "");
    assert!(bad.is_err());
    let errs = bad.unwrap_err();
    assert!(errs.contains_key("name"));
    assert!(errs.contains_key("email"));
    assert!(errs.contains_key("message"));

    let honeypot = validate_contact_fields(
        "Priya Raman",
        "priya@example.com",
        "Team",
        "Interested in discussing telemetry and AI/ML roles.",
        "https://spam.example",
    );
    assert!(honeypot.is_err());
    assert!(honeypot.unwrap_err().contains_key("form"));

    let ok = validate_contact_fields(
        "Priya Raman",
        "priya@example.com",
        "Race Ops",
        "Interested in discussing telemetry and AI/ML roles.",
        "",
    );
    assert!(ok.is_ok());

    let contact_html = render_route("/contact");
    assert!(contact_html.contains("name=\"organisation\""));
    assert_eq!(
        contact_html.matches("aria-invalid=\"false\"").count(),
        4,
        "name, email, organisation, and message inputs must all wire aria-invalid"
    );
}

#[test]
fn contact_fallback_url_and_email_guards_reject_malicious_inputs() {
    assert_eq!(
        safe_fallback_email("dreamteamoliver@gmail.com").as_deref(),
        Some("dreamteamoliver@gmail.com")
    );
    assert_eq!(
        safe_fallback_email("  team@example.org ").as_deref(),
        Some("team@example.org")
    );
    for bad_email in [
        "",
        "@",
        "a@",
        "@example.com",
        "a b@c.com",
        "evil@example..com",
        "evil@localhost",
        "evil\r\n@example.com",
        "evil@example.com\nBcc:x@y.com",
        "two@@example.com",
    ] {
        assert_eq!(
            safe_fallback_email(bad_email),
            None,
            "expected safe_fallback_email to reject {bad_email:?}"
        );
    }

    assert_eq!(
        safe_mailto("mailto:dreamteamoliver@gmail.com?subject=Portfolio%20enquiry").as_deref(),
        Some("mailto:dreamteamoliver@gmail.com?subject=Portfolio%20enquiry")
    );
    assert_eq!(
        safe_mailto("mailto:team@example.org").as_deref(),
        Some("mailto:team@example.org")
    );
    for bad_mailto in [
        "javascript:alert(1)",
        "https://evil.example",
        "mailto:",
        "mailto:evil\r\nBcc:victim@example.com",
        "mailto:evil@example.com?subject=hi\r\nBcc:x@y.com",
        "mailto:bad addr@example.com",
        "mailto:a@b",
        "mailto:evil@example.com?subject=raw space",
        "mailto:evil@example.com\0",
    ] {
        assert_eq!(
            safe_mailto(bad_mailto),
            None,
            "expected safe_mailto to reject {bad_mailto:?}"
        );
    }

    assert_eq!(
        safe_https_linkedin("https://www.linkedin.com/in/asish-oliver-56b454324").as_deref(),
        Some("https://www.linkedin.com/in/asish-oliver-56b454324")
    );
    assert_eq!(
        safe_https_linkedin("https://linkedin.com/in/example").as_deref(),
        Some("https://linkedin.com/in/example")
    );
    for bad_url in [
        "http://www.linkedin.com/in/x",
        "https://",
        "https://evil.example/phish",
        "https://linkedin.com@evil.example/in/x",
        "https://notlinkedin.com/in/x",
        "https://www.linkedin.com/in/x y",
        "https://www.linkedin.com/in/x\r\n",
        "https://www.linkedin.com:abc/in/x",
        "https://.linkedin.com/in/x",
    ] {
        assert_eq!(
            safe_https_linkedin(bad_url),
            None,
            "expected safe_https_linkedin to reject {bad_url:?}"
        );
    }
}

#[test]
fn home_playable_links_and_project_headers_wrap_cleanly_at_narrow_viewports() {
    let html = render_route("/");
    assert!(
        html.contains("class=\"flex flex-wrap gap-1.5\""),
        "Playable engineering link group must wrap cleanly at 320px"
    );
    assert_eq!(
        html.matches("flex-1 min-w-[88px]").count(),
        3,
        "All three playable engineering links (PROOFCAST, FORGE, LIVE PULSE) must have flex-1 min-w-[88px]"
    );
    assert!(
        html.contains("class=\"flex flex-wrap items-center justify-between text-xs font-mono border-b border-zinc-800 pb-2 gap-2\""),
        "Project card header row must use flex-wrap"
    );
    assert!(
        html.contains(
            "class=\"font-pixel text-[10px] text-[#ff8000] mc-text-shadow min-w-0 leading-snug\""
        ),
        "Project card facility label must wrap with min-w-0 leading-snug instead of truncating"
    );
    assert!(
        !html.contains("mc-text-shadow truncate"),
        "Project card facility label must not truncate"
    );
}

#[test]
fn nav_brand_has_breathing_room_at_1280px_xl() {
    let html = render_route("/");
    assert!(
        html.contains("min-[420px]:shrink-0"),
        "Nav brand link must protect itself from squeezing at >=420px (including 1280px xl)"
    );
    assert!(
        html.contains("px-2 2xl:px-2.5 text-[10px] 2xl:text-[11px]"),
        "Primary desktop nav links must use compact xl sizing so brand never truncates at 1280px"
    );
    assert!(
        html.contains("text-[7px] min-[320px]:text-[8px] min-[360px]:text-[10px] sm:text-xs"),
        "Nav brand text must scale down at 280px fold-narrow so it never truncates"
    );
    assert!(
        html.contains("grid grid-cols-1 min-[320px]:grid-cols-2 gap-3"),
        "Playable engineering stats grid must stack below 320px so 3 PLAYABLE never spills"
    );
}
