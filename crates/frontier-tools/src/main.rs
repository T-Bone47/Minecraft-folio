use frontier_tools::cursor_gen::write_all_cursors;
use frontier_tools::og_gen::write_og_image;
use frontier_tools::pdf_gen::write_all_pdfs;
use frontier_tools::prerender::write_prerendered_shells;
use frontier_tools::sitemap_gen::{SiteEnvironment, write_seo_files};
use frontier_tools::validate::run_all_validations;
use std::path::PathBuf;
use std::process::ExitCode;

fn print_help() {
    println!(
        "frontier-tools — Canonical validation and asset generator\n\n\
         USAGE:\n  \
           frontier-tools <COMMAND> [--out-dir <DIR>]\n\n\
         COMMANDS:\n  \
           validate                  Validate canonical projects, facilities, and handoff registries\n  \
           resumes [--out-dir DIR]   Generate resume PDFs into DIR (default: ./public)\n  \
           cursors [--out-dir DIR]   Generate 32x32 pixel-art cursor PNGs into DIR/cursors\n  \
           og [--out-dir DIR]        Generate 1200x630 Open Graph PNG into DIR/og-image.png\n  \
           sitemap [--out-dir DIR]   Generate sitemap.xml and robots.txt into DIR\n  \
           prerender [--out-dir DIR] Generate static SEO HTML shells into DIR\n  \
           build-assets [--out-dir DIR] Run validate + resumes + cursors + og + sitemap\n  \
           --help                    Print this help message"
    );
}

fn parse_out_dir(args: &[String]) -> PathBuf {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--out-dir"
            && let Some(dir) = iter.next()
        {
            return PathBuf::from(dir);
        }
    }
    PathBuf::from("public")
}

fn run_validate() -> bool {
    let summary = run_all_validations();
    if !summary.content_problems.is_empty() {
        eprintln!("Content problems ({}):", summary.content_problems.len());
        for p in &summary.content_problems {
            eprintln!("  - {}.{}: {}", p.project, p.field, p.message);
        }
    }
    if !summary.handoff_problems.is_empty() {
        eprintln!("Handoff problems ({}):", summary.handoff_problems.len());
        for p in &summary.handoff_problems {
            eprintln!("  - [{}:{}] {}", p.scope, p.id, p.message);
        }
    }
    if summary.is_ok() {
        println!(
            "validate: OK ({}, handoff_projects={}, withheld_claims={})",
            frontier_core::summary_banner(),
            summary.handoff_health.projects,
            summary.handoff_health.ownership_withheld
        );
        true
    } else {
        false
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return ExitCode::SUCCESS;
    }

    let cmd = args[0].as_str();
    let out_dir = parse_out_dir(&args[1..]);

    match cmd {
        "validate" => {
            if run_validate() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "resumes" => match write_all_pdfs(&out_dir) {
            Ok(files) => {
                println!(
                    "resumes: wrote {} PDF(s) to {}",
                    files.len(),
                    out_dir.display()
                );
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("resumes error: {err}");
                ExitCode::FAILURE
            }
        },
        "cursors" => {
            let cursor_dir = out_dir.join("cursors");
            match write_all_cursors(&cursor_dir) {
                Ok(files) => {
                    println!(
                        "cursors: wrote {} PNG(s) to {}",
                        files.len(),
                        cursor_dir.display()
                    );
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("cursors error: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        "og" => {
            let og_path = out_dir.join("og-image.png");
            match write_og_image(&og_path) {
                Ok(()) => {
                    println!("og: wrote {}", og_path.display());
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("og error: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        "sitemap" => {
            let env = SiteEnvironment::from_process_env();
            match write_seo_files(&out_dir, &env) {
                Ok(()) => {
                    println!("sitemap: wrote SEO files to {}", out_dir.display());
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("sitemap error: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        "prerender" => match write_prerendered_shells(&out_dir) {
            Ok(files) => {
                println!(
                    "prerender: wrote {} HTML shell(s) to {}",
                    files.len(),
                    out_dir.display()
                );
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("prerender error: {err}");
                ExitCode::FAILURE
            }
        },
        "build-assets" => {
            if !run_validate() {
                return ExitCode::FAILURE;
            }
            if let Err(err) = write_all_pdfs(&out_dir) {
                eprintln!("resumes error: {err}");
                return ExitCode::FAILURE;
            }
            if let Err(err) = write_all_cursors(&out_dir.join("cursors")) {
                eprintln!("cursors error: {err}");
                return ExitCode::FAILURE;
            }
            if let Err(err) = write_og_image(&out_dir.join("og-image.png")) {
                eprintln!("og error: {err}");
                return ExitCode::FAILURE;
            }
            let env = SiteEnvironment::from_process_env();
            if let Err(err) = write_seo_files(&out_dir, &env) {
                eprintln!("sitemap error: {err}");
                return ExitCode::FAILURE;
            }
            println!("build-assets: completed into {}", out_dir.display());
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("Unknown command: {other}");
            print_help();
            ExitCode::FAILURE
        }
    }
}
