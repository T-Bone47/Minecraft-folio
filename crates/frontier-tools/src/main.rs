use frontier_tools::cursor_gen::write_all_cursors;
use frontier_tools::og_gen::write_og_image;
use frontier_tools::pdf_gen::write_all_pdfs;
use frontier_tools::prerender::write_prerendered_shells_with_options;
use frontier_tools::sitemap_gen::{SiteEnvironment, resolve_site_config, write_seo_files};
use frontier_tools::validate::run_all_validations;
use std::path::PathBuf;
use std::process::ExitCode;

fn print_help() {
    println!(
        "frontier-tools — Canonical validation and asset generator\n\n\
         USAGE:\n  \
           frontier-tools <COMMAND> [--out-dir <DIR>] [--shell-html <PATH>]\n\n\
         COMMANDS:\n  \
           validate                  Validate canonical projects, facilities, and handoff registries\n  \
           resumes [--out-dir DIR]   Generate resume PDFs into DIR (default: ./public)\n  \
           cursors [--out-dir DIR]   Generate 32x32 pixel-art cursor PNGs into DIR/cursors\n  \
           og [--out-dir DIR]        Generate 1200x630 Open Graph PNG into DIR/og-image.png\n  \
           sitemap [--out-dir DIR]   Generate sitemap.xml and robots.txt into DIR\n  \
           prerender [--out-dir DIR] [--shell-html PATH] Generate static SEO HTML shells into DIR\n  \
           build-assets [--out-dir DIR] Run validate + resumes + cursors + og + sitemap\n  \
           build-all [--out-dir DIR] [--shell-html PATH] Run validate + resumes + cursors + og + sitemap + prerender\n  \
           --help                    Print this help message"
    );
}

#[derive(Debug, PartialEq, Eq)]
struct CliOptions {
    out_dir: PathBuf,
    shell_html: Option<PathBuf>,
}

fn parse_cli_options(args: &[String]) -> Result<CliOptions, String> {
    let mut out_dir: Option<PathBuf> = None;
    let mut shell_html: Option<PathBuf> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--out-dir" {
            let val = iter
                .next()
                .ok_or_else(|| "Missing value for --out-dir".to_string())?;
            if val.trim().is_empty() {
                return Err("Value for --out-dir cannot be empty".to_string());
            }
            if out_dir.is_some() {
                return Err("Duplicate --out-dir flag".to_string());
            }
            out_dir = Some(PathBuf::from(val));
        } else if let Some(val) = arg.strip_prefix("--out-dir=") {
            if val.trim().is_empty() {
                return Err("Value for --out-dir cannot be empty".to_string());
            }
            if out_dir.is_some() {
                return Err("Duplicate --out-dir flag".to_string());
            }
            out_dir = Some(PathBuf::from(val));
        } else if arg == "--shell-html" {
            let val = iter
                .next()
                .ok_or_else(|| "Missing value for --shell-html".to_string())?;
            if val.trim().is_empty() {
                return Err("Value for --shell-html cannot be empty".to_string());
            }
            if shell_html.is_some() {
                return Err("Duplicate --shell-html flag".to_string());
            }
            shell_html = Some(PathBuf::from(val));
        } else if let Some(val) = arg.strip_prefix("--shell-html=") {
            if val.trim().is_empty() {
                return Err("Value for --shell-html cannot be empty".to_string());
            }
            if shell_html.is_some() {
                return Err("Duplicate --shell-html flag".to_string());
            }
            shell_html = Some(PathBuf::from(val));
        } else {
            return Err(format!("Unknown argument or flag: {arg}"));
        }
    }
    Ok(CliOptions {
        out_dir: out_dir.unwrap_or_else(|| PathBuf::from("public")),
        shell_html,
    })
}

#[cfg(test)]
fn parse_out_dir(args: &[String]) -> Result<PathBuf, String> {
    parse_cli_options(args).map(|o| o.out_dir)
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
    let opts = match parse_cli_options(&args[1..]) {
        Ok(opts) => opts,
        Err(err) => {
            eprintln!("CLI error: {err}");
            print_help();
            return ExitCode::FAILURE;
        }
    };
    let out_dir = opts.out_dir;
    let shell_html = opts.shell_html;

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
        "prerender" => {
            let env = SiteEnvironment::from_process_env();
            let canonical_origin = match resolve_site_config(&env) {
                Ok(cfg) if cfg.indexable => cfg.production_origin,
                Ok(_) => None,
                Err(err) => {
                    eprintln!("prerender config error: {err}");
                    return ExitCode::FAILURE;
                }
            };
            match write_prerendered_shells_with_options(
                &out_dir,
                shell_html.as_deref(),
                canonical_origin.as_deref(),
            ) {
                Ok(files) => {
                    println!(
                        "prerender: wrote {} file(s) to {}",
                        files.len(),
                        out_dir.display()
                    );
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("prerender error: {err}");
                    ExitCode::FAILURE
                }
            }
        }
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
        "build-all" => {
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
            let canonical_origin = match resolve_site_config(&env) {
                Ok(cfg) if cfg.indexable => cfg.production_origin,
                Ok(_) => None,
                Err(err) => {
                    eprintln!("prerender config error: {err}");
                    return ExitCode::FAILURE;
                }
            };
            match write_prerendered_shells_with_options(
                &out_dir,
                shell_html.as_deref(),
                canonical_origin.as_deref(),
            ) {
                Ok(files) => {
                    println!(
                        "build-all: completed into {} ({} prerendered/resume file(s))",
                        out_dir.display(),
                        files.len()
                    );
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("prerender error: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        other => {
            eprintln!("Unknown command: {other}");
            print_help();
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_out_dir;
    use std::path::PathBuf;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn parse_out_dir_defaults_to_public_when_no_flags_passed() {
        assert_eq!(parse_out_dir(&[]), Ok(PathBuf::from("public")));
    }

    #[test]
    fn parse_out_dir_accepts_explicit_directory() {
        assert_eq!(
            parse_out_dir(&args(&["--out-dir", "dist/assets"])),
            Ok(PathBuf::from("dist/assets"))
        );
        assert_eq!(
            parse_out_dir(&args(&["--out-dir=dist/assets"])),
            Ok(PathBuf::from("dist/assets"))
        );
    }

    #[test]
    fn parse_out_dir_rejects_missing_or_empty_value() {
        assert!(parse_out_dir(&args(&["--out-dir"])).is_err());
        assert!(parse_out_dir(&args(&["--out-dir", ""])).is_err());
        assert!(parse_out_dir(&args(&["--out-dir="])).is_err());
    }

    #[test]
    fn parse_out_dir_rejects_unknown_flags_or_extra_args() {
        assert!(parse_out_dir(&args(&["--unknown"])).is_err());
        assert!(parse_out_dir(&args(&["--out-dir", "dist", "--bogus"])).is_err());
        assert!(parse_out_dir(&args(&["positional"])).is_err());
    }

    #[test]
    fn parse_cli_options_handles_shell_html_flag() {
        let parsed = super::parse_cli_options(&args(&[
            "--out-dir",
            "dist",
            "--shell-html=dist/index.html",
        ]))
        .unwrap();
        assert_eq!(parsed.out_dir, PathBuf::from("dist"));
        assert_eq!(parsed.shell_html, Some(PathBuf::from("dist/index.html")));
        assert!(super::parse_cli_options(&args(&["--shell-html"])).is_err());
    }
}
