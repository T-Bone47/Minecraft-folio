use std::path::PathBuf;

use frontier_data::{ROLE_RESUMES, SITE_ASSETS};
use frontier_tools::cursor_gen::{CURSOR_NAMES, encode_cursor_png, write_all_cursors};
use frontier_tools::og_gen::{OG_HEIGHT, OG_WIDTH, encode_og_png, write_og_image};
use frontier_tools::pdf_gen::{
    render_full_resume_pdf, render_recruiter_summary_pdf, render_role_resume_pdf, write_all_pdfs,
};
use frontier_tools::prerender::{prerender_routes, write_prerendered_shells};
use frontier_tools::sitemap_gen::{
    SiteEnvironment, generate_robots_txt, generate_sitemap_xml, resolve_site_config,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn temp_test_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "frontier-tools-test-{}-{}",
        tag,
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn cursors_match_public_pngs_pixel_for_pixel() {
    let root = repo_root();
    let out_dir = temp_test_dir("cursors");
    let written = write_all_cursors(&out_dir).expect("write_all_cursors should succeed");
    assert_eq!(written.len(), 5);

    for name in CURSOR_NAMES {
        let public_path = root.join("public/cursors").join(format!("{name}.png"));
        let expected_bytes = std::fs::read(&public_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", public_path.display()));
        let expected_img = image::load_from_memory(&expected_bytes)
            .expect("public cursor PNG should decode")
            .to_rgba8();

        let generated_bytes =
            encode_cursor_png(name).expect("cursor PNG generation should succeed");
        let generated_img = image::load_from_memory(&generated_bytes)
            .expect("generated cursor PNG should decode")
            .to_rgba8();

        assert_eq!(expected_img.dimensions(), (32, 32));
        assert_eq!(generated_img.dimensions(), (32, 32));
        assert_eq!(
            generated_img.as_raw(),
            expected_img.as_raw(),
            "Cursor {name}.png RGBA pixels must match public/cursors/{name}.png pixel-for-pixel"
        );
    }

    let _ = std::fs::remove_dir_all(&out_dir);
}

#[test]
fn resume_pdfs_generate_valid_pdf_documents_for_all_resumes() {
    let out_dir = temp_test_dir("pdfs");
    let written = write_all_pdfs(&out_dir).expect("write_all_pdfs should succeed");
    assert_eq!(written.len(), 4);

    for resume in ROLE_RESUMES.iter() {
        let pdf = render_role_resume_pdf(resume);
        assert!(
            pdf.starts_with(b"%PDF-1.4\n"),
            "{} missing PDF header",
            resume.file_name
        );
        assert!(
            pdf.ends_with(b"%%EOF\n"),
            "{} missing PDF EOF",
            resume.file_name
        );
        let text = String::from_utf8_lossy(&pdf);
        assert!(
            text.contains("ASISH OLIVER M"),
            "{} missing candidate name",
            resume.file_name
        );
        assert!(
            text.contains("IGNICT"),
            "{} missing experience",
            resume.file_name
        );
        assert!(
            text.contains("VIT-AP University"),
            "{} missing education",
            resume.file_name
        );
    }

    let full = render_full_resume_pdf();
    assert!(full.starts_with(b"%PDF-1.4\n"));
    assert!(full.ends_with(b"%%EOF\n"));
    let full_name = SITE_ASSETS.resume_pdf.trim_start_matches('/');
    assert!(out_dir.join(full_name).exists());

    let summary = render_recruiter_summary_pdf().expect("recruiter summary must fit on 1 page");
    assert!(summary.starts_with(b"%PDF-1.4\n"));
    assert!(summary.ends_with(b"%%EOF\n"));
    let summary_text = String::from_utf8_lossy(&summary);
    assert!(
        summary_text.contains("/Count 1"),
        "Recruiter summary must be 1 page"
    );

    let _ = std::fs::remove_dir_all(&out_dir);
}

#[test]
fn og_image_generates_1200x630_rgba_png_matching_public_layout_and_palette() {
    let root = repo_root();
    let out_dir = temp_test_dir("og");
    let out_path = out_dir.join("og-image.png");
    write_og_image(&out_path).expect("write_og_image should succeed");
    assert!(out_path.exists());

    let generated_bytes = encode_og_png().expect("encode_og_png should succeed");
    let generated_img = image::load_from_memory(&generated_bytes)
        .expect("generated OG PNG should decode")
        .to_rgba8();
    assert_eq!(generated_img.dimensions(), (OG_WIDTH, OG_HEIGHT));
    assert_eq!((OG_WIDTH, OG_HEIGHT), (1200, 630));

    let public_bytes =
        std::fs::read(root.join("public/og-image.png")).expect("read public/og-image.png");
    let public_img = image::load_from_memory(&public_bytes)
        .expect("public OG PNG should decode")
        .to_rgba8();
    assert_eq!(public_img.dimensions(), (1200, 630));

    assert_eq!(
        generated_img.as_raw(),
        public_img.as_raw(),
        "Generated 1200x630 OG PNG must match public/og-image.png"
    );

    let _ = std::fs::remove_dir_all(&out_dir);
}

#[test]
fn site_origin_sitemap_and_robots_enforce_production_rules() {
    let unconfigured = resolve_site_config(&SiteEnvironment {
        node_env: Some("production".into()),
        ..Default::default()
    })
    .unwrap();
    assert!(!unconfigured.indexable);
    assert_eq!(unconfigured.production_origin, None);
    assert_eq!(unconfigured.metadata_base, "http://localhost:3000");

    let preview = SiteEnvironment {
        node_env: Some("production".into()),
        vercel_env: Some("preview".into()),
        site_origin: Some("https://asish-engineering-world.vercel.app".into()),
        vercel_url: Some("portfolio-preview.vercel.app".into()),
        ..Default::default()
    };
    assert!(!resolve_site_config(&preview).unwrap().indexable);
    assert!(!generate_sitemap_xml(&preview).unwrap().contains("<urlset"));
    assert_eq!(
        generate_robots_txt(&preview).unwrap(),
        "User-agent: *\nDisallow: /\n"
    );

    let prod = SiteEnvironment {
        node_env: Some("production".into()),
        vercel_env: Some("production".into()),
        site_origin: Some(" https://ASISH-ENGINEERING-WORLD.vercel.app/ ".into()),
        ..Default::default()
    };
    let prod_cfg = resolve_site_config(&prod).unwrap();
    assert!(prod_cfg.indexable);
    assert_eq!(
        prod_cfg.production_origin.as_deref(),
        Some("https://asish-engineering-world.vercel.app")
    );

    let sitemap = generate_sitemap_xml(&prod).unwrap();
    assert!(sitemap.contains("https://asish-engineering-world.vercel.app/"));
    assert!(
        sitemap
            .contains("https://asish-engineering-world.vercel.app/projects/live-f1-intelligence")
    );
    assert!(sitemap.contains("https://asish-engineering-world.vercel.app/projects/racewise"));

    let robots = generate_robots_txt(&prod).unwrap();
    assert!(robots.contains("Allow: /"));
    assert!(robots.contains("Sitemap: https://asish-engineering-world.vercel.app/sitemap.xml"));

    for bad in [
        "http://example.test",
        "https://example.test/path",
        "https://user:secret@example.test",
        "https://localhost",
        "https://127.0.0.1",
    ] {
        let err = resolve_site_config(&SiteEnvironment {
            site_origin: Some(bad.into()),
            ..Default::default()
        })
        .unwrap_err();
        assert!(
            err.starts_with("SITE_ORIGIN must"),
            "Unexpected error: {err}"
        );
        assert!(!err.contains(bad), "Error leaked raw value {bad}: {err}");
    }
}

#[test]
fn prerender_generates_static_seo_shells_for_all_routes() {
    let out_dir = temp_test_dir("prerender");
    let routes = prerender_routes();
    assert_eq!(routes.len(), 15);
    let written =
        write_prerendered_shells(&out_dir).expect("write_prerendered_shells should succeed");
    assert_eq!(written.len(), 15);
    let index_html = std::fs::read_to_string(out_dir.join("index.html")).unwrap();
    assert!(index_html.contains("ASISH OLIVER M"));
    assert!(index_html.contains("/og-image.png"));
    assert!(
        out_dir
            .join("projects/live-f1-intelligence/index.html")
            .exists()
    );
    let _ = std::fs::remove_dir_all(&out_dir);
}
