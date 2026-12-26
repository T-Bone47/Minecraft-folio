use frontier_core::dossier::get_candidate_dossier;
use frontier_core::live_pulse::get_live_pulse_snapshot;
use frontier_core::resume_text::{build_resume_text, build_role_resume_text};
use frontier_data::{
    FACILITIES, PROJECTS, ROLE_RESUMES, SEO, SITE_COUNTS, SITE_IDENTITY_DATA, count_word,
    order_role_resumes,
};
use std::path::{Path, PathBuf};

const DOSSIER_TRACKS: [&str; 4] = ["motorsport", "systems", "aiml", "architect"];
const PRERENDER_START: &str = "<!-- frontier-prerender:start -->";
const PRERENDER_END: &str = "<!-- frontier-prerender:end -->";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrerenderRoute {
    pub path: String,
    pub title: String,
    pub description: String,
}

pub fn prerender_routes() -> Vec<PrerenderRoute> {
    let mut routes = vec![
        PrerenderRoute {
            path: "/".to_string(),
            title: SEO.title.clone(),
            description: SEO.description.clone(),
        },
        PrerenderRoute {
            path: "/recruiter".to_string(),
            title: format!("Recruiter Hub — {}", SITE_IDENTITY_DATA.name),
            description: SEO.description.clone(),
        },
        PrerenderRoute {
            path: "/work".to_string(),
            title: format!("Engineering Systems — {}", SITE_IDENTITY_DATA.name),
            description: format!(
                "{} canonical engineering systems spanning real-time telemetry, numerical simulation, and applied AI/ML.",
                SITE_COUNTS.systems
            ),
        },
        PrerenderRoute {
            path: "/projects".to_string(),
            title: format!("Systems Index — {}", SITE_IDENTITY_DATA.name),
            description: format!(
                "{} canonical engineering systems spanning real-time telemetry, numerical simulation, and applied AI/ML.",
                SITE_COUNTS.systems
            ),
        },
        PrerenderRoute {
            path: "/about".to_string(),
            title: format!("About {} — Engineering Background", SITE_IDENTITY_DATA.name),
            description: format!(
                "Engineering background, technical disciplines, and {} interactive campus facilities.",
                SITE_COUNTS.facilities
            ),
        },
        PrerenderRoute {
            path: "/contact".to_string(),
            title: format!("Contact — {}", SITE_IDENTITY_DATA.name),
            description: "Direct email, LinkedIn, GitHub, and contact relay for engineering roles and collaboration.".to_string(),
        },
        PrerenderRoute {
            path: "/dossier".to_string(),
            title: format!("Hiring Committee Dossier — {}", SITE_IDENTITY_DATA.name),
            description: SEO.description.clone(),
        },
        PrerenderRoute {
            path: "/observatory".to_string(),
            title: format!("Repository Observatory — {}", SITE_IDENTITY_DATA.name),
            description: "Build-time static snapshot of tracked engineering repositories, commits, and recorded test results.".to_string(),
        },
        PrerenderRoute {
            path: "/handoff".to_string(),
            title: format!("Frontier Handoff — {}", SITE_IDENTITY_DATA.name),
            description: "Engineering handoff hub covering ownership, architecture decisions, reviews, tasks, and walkthroughs.".to_string(),
        },
        PrerenderRoute {
            path: "/handoff/ownership".to_string(),
            title: format!("Codebase Ownership Ledger — {}", SITE_IDENTITY_DATA.name),
            description: "Subsystem ownership ledger enforcing honest withheld statuses where authorship evidence is incomplete.".to_string(),
        },
        PrerenderRoute {
            path: "/profile".to_string(),
            title: format!("Engineer Profile — {}", SITE_IDENTITY_DATA.name),
            description: format!(
                "Spawn dossier linking resume PDFs, direct contacts, and all {} engineering facilities.",
                SITE_COUNTS.facilities
            ),
        },
        PrerenderRoute {
            path: "/world".to_string(),
            title: format!("3D Engineering Campus — {}", SITE_IDENTITY_DATA.name),
            description: format!(
                "Interactive Bevy WebGL2 + Rapier3D voxel campus featuring {} engineering facilities and a driveable F1 circuit.",
                SITE_COUNTS.facilities
            ),
        },
        PrerenderRoute {
            path: "/summary".to_string(),
            title: format!("Recruiter Summary — {}", SITE_IDENTITY_DATA.name),
            description: SEO.description.clone(),
        },
        PrerenderRoute {
            path: "/visit".to_string(),
            title: format!("3D Campus Field Guide — {}", SITE_IDENTITY_DATA.name),
            description: "Guided visitor journeys, facility directory, and multi-depth project exhibits.".to_string(),
        },
        PrerenderRoute {
            path: "/engineering".to_string(),
            title: format!("Engineering Index — {}", SITE_IDENTITY_DATA.name),
            description: "System architecture documents, causal X-Ray traces, numerical labs, and incident history.".to_string(),
        },
    ];

    for project in PROJECTS.iter() {
        routes.push(PrerenderRoute {
            path: format!("/work/{}", project.slug),
            title: format!("{} — {}", project.title, SITE_IDENTITY_DATA.name),
            description: project.tagline.clone(),
        });
    }

    for project in PROJECTS.iter() {
        routes.push(PrerenderRoute {
            path: format!("/projects/{}", project.slug),
            title: format!("{} — {}", project.title, SITE_IDENTITY_DATA.name),
            description: project.tagline.clone(),
        });
    }

    routes
}

pub fn resolve_resume_text(path: &str) -> Option<String> {
    if path == "/resume.txt" {
        return Some(build_resume_text());
    }
    let variant = path.strip_prefix("/resume/")?.strip_suffix(".txt")?;
    ROLE_RESUMES
        .iter()
        .find(|resume| resume.id.as_str() == variant)
        .map(build_role_resume_text)
}

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn is_trunk_shell(html: &str) -> bool {
    html.contains("<script type=\"module\"")
        || html.contains("application/wasm")
        || html.contains("rel=\"stylesheet\"")
}

fn strip_delimited_block(html: &str, start_marker: &str, end_marker: &str) -> String {
    let mut out = html.to_string();
    while let Some(start) = out.find(start_marker) {
        if let Some(rel_end) = out[start..].find(end_marker) {
            let end = start + rel_end + end_marker.len();
            out.replace_range(start..end, "");
        } else {
            break;
        }
    }
    out
}

fn strip_tag_matching(html: &str, open_prefix: &str, contains: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(pos) = rest.find(open_prefix) {
        out.push_str(&rest[..pos]);
        let after = &rest[pos..];
        if let Some(end_gt) = after.find('>') {
            let tag = &after[..=end_gt];
            if !tag.contains(contains) {
                out.push_str(tag);
            }
            rest = &after[end_gt + 1..];
        } else {
            out.push_str(after);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

fn replace_or_insert_in_head(
    html: &str,
    open_prefix: &str,
    contains: &str,
    replacement: &str,
) -> String {
    let stripped = strip_tag_matching(html, open_prefix, contains);
    if let Some(head_close) = stripped.find("</head>") {
        let mut out = String::with_capacity(stripped.len() + replacement.len() + 4);
        out.push_str(&stripped[..head_close]);
        out.push_str("  ");
        out.push_str(replacement);
        out.push('\n');
        out.push_str(&stripped[head_close..]);
        out
    } else {
        stripped
    }
}

fn replace_title(html: &str, new_title_escaped: &str) -> String {
    if let Some(start) = html.find("<title>")
        && let Some(rel_end) = html[start..].find("</title>")
    {
        let end = start + rel_end + "</title>".len();
        let mut out = String::with_capacity(html.len() + new_title_escaped.len());
        out.push_str(&html[..start]);
        out.push_str(&format!("<title>{new_title_escaped}</title>"));
        out.push_str(&html[end..]);
        return out;
    }
    if let Some(head_close) = html.find("</head>") {
        let mut out = String::with_capacity(html.len() + new_title_escaped.len() + 24);
        out.push_str(&html[..head_close]);
        out.push_str(&format!("  <title>{new_title_escaped}</title>\n"));
        out.push_str(&html[head_close..]);
        return out;
    }
    html.to_string()
}

fn inject_prerender_body(html: &str, body_html: &str) -> String {
    let cleaned = strip_delimited_block(html, PRERENDER_START, PRERENDER_END);
    let block = format!(
        "{PRERENDER_START}\n<div id=\"prerender-shell\" data-frontier-prerender=\"true\">\n  <main>\n{body_html}\n  </main>\n</div>\n{PRERENDER_END}"
    );

    if let Some(body_start) = cleaned.find("<body")
        && let Some(rel_gt) = cleaned[body_start..].find('>')
    {
        let insert_at = body_start + rel_gt + 1;
        let mut out = String::with_capacity(cleaned.len() + block.len() + 4);
        out.push_str(&cleaned[..insert_at]);
        out.push('\n');
        out.push_str(&block);
        out.push_str(&cleaned[insert_at..]);
        return out;
    }
    cleaned
}

fn inject_into_shell(
    template: &str,
    route: &str,
    title: &str,
    description: &str,
    canonical_origin: Option<&str>,
    body_html: &str,
) -> String {
    let title_esc = escape_html(title);
    let desc_esc = escape_html(description);
    let route_esc = escape_html(route);

    let mut out = replace_title(template, &title_esc);
    out = replace_or_insert_in_head(
        &out,
        "<meta ",
        "name=\"description\"",
        &format!("<meta name=\"description\" content=\"{desc_esc}\" />"),
    );
    out = replace_or_insert_in_head(
        &out,
        "<meta ",
        "property=\"og:title\"",
        &format!("<meta property=\"og:title\" content=\"{title_esc}\" />"),
    );
    out = replace_or_insert_in_head(
        &out,
        "<meta ",
        "property=\"og:description\"",
        &format!("<meta property=\"og:description\" content=\"{desc_esc}\" />"),
    );
    out = replace_or_insert_in_head(
        &out,
        "<meta ",
        "data-frontier-route=",
        &format!("<meta data-frontier-route=\"{route_esc}\" />"),
    );

    if let Some(origin) = canonical_origin.map(|s| s.trim_end_matches('/')) {
        out = strip_tag_matching(&out, "<meta ", "name=\"robots\"");
        let href = escape_html(&format!("{origin}{route}"));
        out = replace_or_insert_in_head(
            &out,
            "<link ",
            "rel=\"canonical\"",
            &format!("<link rel=\"canonical\" href=\"{href}\" />"),
        );
    } else {
        out = strip_tag_matching(&out, "<link ", "rel=\"canonical\"");
        out = replace_or_insert_in_head(
            &out,
            "<meta ",
            "name=\"robots\"",
            "<meta name=\"robots\" content=\"noindex\" />",
        );
    }

    inject_prerender_body(&out, body_html)
}

fn html_document(
    template: Option<&str>,
    route: &str,
    title: &str,
    description: &str,
    canonical_origin: Option<&str>,
    body_html: &str,
) -> String {
    if let Some(shell) = template {
        return inject_into_shell(
            shell,
            route,
            title,
            description,
            canonical_origin,
            body_html,
        );
    }

    let title_esc = escape_html(title);
    let desc_esc = escape_html(description);
    let route_esc = escape_html(route);
    let seo_tag = match canonical_origin {
        Some(origin) => {
            let href = escape_html(&format!("{}{route}", origin.trim_end_matches('/')));
            format!("\n  <link rel=\"canonical\" href=\"{href}\" />")
        }
        None => "\n  <meta name=\"robots\" content=\"noindex\" />".to_string(),
    };
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\" />\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n  <title>{title_esc}</title>\n  <meta name=\"description\" content=\"{desc_esc}\" />\n  <meta property=\"og:title\" content=\"{title_esc}\" />\n  <meta property=\"og:description\" content=\"{desc_esc}\" />\n  <meta property=\"og:image\" content=\"/og-image.png\" />{seo_tag}\n  <meta data-frontier-route=\"{route_esc}\" />\n</head>\n<body>\n{PRERENDER_START}\n<div id=\"prerender-shell\" data-frontier-prerender=\"true\">\n  <main id=\"frontier-root\">\n{body_html}\n  </main>\n</div>\n{PRERENDER_END}\n</body>\n</html>\n"
    )
}

fn project_list_html(prefix: &str) -> String {
    let mut parts = vec!["    <ul>".to_string()];
    for p in PROJECTS.iter() {
        parts.push(format!(
            "      <li><a href=\"{prefix}/{slug}\">{title}</a> — {tagline}</li>",
            slug = escape_html(&p.slug),
            title = escape_html(&p.title),
            tagline = escape_html(&p.tagline),
        ));
    }
    parts.push("    </ul>".to_string());
    parts.join("\n")
}

fn route_body_html(route: &PrerenderRoute) -> String {
    let title = escape_html(&route.title);
    let desc = escape_html(&route.description);
    let facilities_count = SITE_COUNTS.facilities;
    let systems_count = SITE_COUNTS.systems;
    let facilities_word = count_word(facilities_count, false).to_uppercase();

    match route.path.as_str() {
        "/" => format!(
            "    <h1>{title}</h1>\n    <p>{desc}</p>\n    <p>{facilities_count} INTERACTIVE FACILITIES · {systems_count} ENGINEERING SYSTEMS</p>\n    <nav><a href=\"/work\">Engineering Systems</a> · <a href=\"/recruiter\">Recruiter Hub</a> · <a href=\"/world\">3D Engineering Campus</a> · <a href=\"/contact\">Contact</a></nav>"
        ),
        "/about" => format!(
            "    <h1>{title}</h1>\n    <p>{desc}</p>\n    <p>Walk the 3D circuit, inspect the voxel chassis, and trigger all {facilities_count} facilities.</p>"
        ),
        "/work" | "/projects" => {
            let prefix = if route.path == "/work" {
                "/work"
            } else {
                "/projects"
            };
            format!(
                "    <h1>{title}</h1>\n    <p>{systems_count} ENGINEERING SYSTEMS · TELEMETRY, SIMULATION &amp; APPLIED AI</p>\n    <p>TOTAL SPECIFICATIONS: {systems_count} CANONICAL REPOSITORIES</p>\n    <p>{desc}</p>\n{}",
                project_list_html(prefix)
            )
        }
        "/recruiter" => {
            let ordered = order_role_resumes(None);
            let mut parts = vec![
                format!("    <h1>{title}</h1>"),
                format!("    <p>{desc}</p>"),
                format!("    <p>ALL {systems_count} SYSTEMS · Expected 2029 · IGNICT</p>"),
                "    <h2>ROLE-TARGETED RESUMES</h2>".to_string(),
                "    <p>SELECTED LINK FOCUS</p>".to_string(),
            ];
            for resume in ordered {
                parts.push(format!(
                    "    <article data-role-resume=\"{id}\">\n      <h3>{headline}</h3>\n      <p>{summary}</p>\n      <a href=\"{pdf}\">{label} (PDF)</a>\n      <a href=\"{txt}\">{label} (ATS Text)</a>\n    </article>",
                    id = escape_html(resume.id.as_str()),
                    headline = escape_html(&resume.headline),
                    summary = escape_html(&resume.summary),
                    pdf = escape_html(&resume.pdf_href),
                    txt = escape_html(&resume.text_href),
                    label = escape_html(&resume.short_label),
                ));
            }
            parts.join("\n")
        }
        "/profile" => {
            let mut parts = vec![
                format!("    <h1>{title}</h1>"),
                format!("    <p>CAMPUS: {facilities_word} ENGINEERING FACILITIES</p>"),
                format!("    <p>{desc}</p>"),
                "    <ul>".to_string(),
            ];
            for f in FACILITIES.iter() {
                parts.push(format!(
                    "      <li>{} — {}</li>",
                    escape_html(&f.name),
                    escape_html(&f.tagline)
                ));
            }
            parts.push("    </ul>".to_string());
            parts.join("\n")
        }
        "/contact" => {
            let email = escape_html(&SITE_IDENTITY_DATA.social.email);
            let linkedin = escape_html(&SITE_IDENTITY_DATA.social.linkedin);
            let github = escape_html(&SITE_IDENTITY_DATA.social.github);
            format!(
                "    <h1>{title}</h1>\n    <p>{desc}</p>\n    <ul>\n      <li><a href=\"mailto:{email}\">{email}</a></li>\n      <li><a href=\"{linkedin}\">{linkedin}</a></li>\n      <li><a href=\"{github}\">{github}</a></li>\n    </ul>"
            )
        }
        "/observatory" => {
            let snap = get_live_pulse_snapshot();
            format!(
                "    <h1>{title}</h1>\n    <p>STATIC SNAPSHOT captured at {fetched}. Displays {repos} tracked repositories and {tests} recorded passing tests.</p>",
                fetched = escape_html(&snap.fetched_at),
                repos = snap.total_repositories,
                tests = snap.total_passing_tests,
            )
        }
        "/world" => format!(
            "    <h1>{title}</h1>\n    <p>{desc}</p>\n    <p>Includes {facilities_count} campus facilities, driveable F1 circuit, and 2D SVG map fallback when WebGL2 is unavailable.</p>"
        ),
        other if other.starts_with("/work/") || other.starts_with("/projects/") => {
            let slug = other
                .strip_prefix("/work/")
                .or_else(|| other.strip_prefix("/projects/"))
                .unwrap_or("");
            if let Some(project) = PROJECTS.iter().find(|p| p.slug == slug) {
                format!(
                    "    <h1>{}</h1>\n    <p>{}</p>\n    <p>{}</p>\n    <p><a href=\"/work\">Back to Engineering Systems</a></p>",
                    escape_html(&project.title),
                    escape_html(&project.tagline),
                    escape_html(&project.architecture.summary),
                )
            } else {
                format!("    <h1>{title}</h1>\n    <p>{desc}</p>")
            }
        }
        _ => format!("    <h1>{title}</h1>\n    <p>{desc}</p>"),
    }
}

pub fn render_static_shell(route: &PrerenderRoute) -> String {
    let body = route_body_html(route);
    html_document(
        None,
        &route.path,
        &route.title,
        &route.description,
        None,
        &body,
    )
}

pub fn render_not_found_shell() -> String {
    let title = format!("404 Not Found — {}", SITE_IDENTITY_DATA.name);
    let desc = "The requested page or resume variant does not exist.";
    let body = format!(
        "    <h1>{}</h1>\n    <p>{}</p>\n    <p><a href=\"/\">Return to portfolio home</a></p>",
        escape_html(&title),
        escape_html(desc)
    );
    html_document(None, "/404", &title, desc, None, &body)
}

fn render_recruiter_variant_body(
    role_id: frontier_data::RoleResumeId,
) -> (String, String, String, String) {
    let ordered = order_role_resumes(Some(role_id));
    let focused = &ordered[0];
    let title = format!(
        "Recruiter Hub ({}) — {}",
        focused.short_label, SITE_IDENTITY_DATA.name
    );
    let desc = format!(
        "Prioritizing {} for {}. {}",
        focused.short_label, focused.role_target, focused.summary
    );

    let mut body_parts = vec![
        format!("    <h1>{}</h1>", escape_html(&title)),
        format!("    <p>{}</p>", escape_html(&desc)),
        format!(
            "    <p>ALL {} SYSTEMS · Expected 2029 · IGNICT</p>",
            SITE_COUNTS.systems
        ),
        "    <h2>ROLE-TARGETED RESUMES</h2>".to_string(),
        "    <p>SELECTED LINK FOCUS</p>".to_string(),
    ];
    for resume in ordered {
        body_parts.push(format!(
            "    <article data-role-resume=\"{id}\">\n      <h3>{headline}</h3>\n      <p>{summary}</p>\n      <a href=\"{pdf}\">{label} (PDF)</a>\n      <a href=\"{txt}\">{label} (ATS Text)</a>\n    </article>",
            id = escape_html(resume.id.as_str()),
            headline = escape_html(&resume.headline),
            summary = escape_html(&resume.summary),
            pdf = escape_html(&resume.pdf_href),
            txt = escape_html(&resume.text_href),
            label = escape_html(&resume.short_label),
        ));
    }

    let route = format!("/recruiter?role={}", role_id.as_str());
    (route, title, desc, body_parts.join("\n"))
}

pub fn render_recruiter_variant_shell(role_id: frontier_data::RoleResumeId) -> String {
    let (route, title, desc, body) = render_recruiter_variant_body(role_id);
    html_document(None, &route, &title, &desc, None, &body)
}

fn render_dossier_variant_body(track_id: &str) -> (String, String, String, String) {
    let dossier = get_candidate_dossier(Some(track_id));
    let title = format!(
        "{} — Hiring Committee Dossier — {}",
        dossier.profile.title, dossier.candidate_name
    );
    let desc = dossier.profile.executive_summary.clone();

    let mut body_parts = vec![
        format!("    <h1>{}</h1>", escape_html(&dossier.profile.title)),
        format!("    <p>{}</p>", escape_html(&dossier.profile.subtitle)),
        format!("    <p>{}</p>", escape_html(&desc)),
        "    <ul>".to_string(),
    ];
    for role in &dossier.profile.target_roles {
        body_parts.push(format!("      <li>{}</li>", escape_html(role)));
    }
    body_parts.push("    </ul>".to_string());
    for project in &dossier.profile.featured_projects {
        let role_summary = project
            .extra
            .get("roleSummary")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        body_parts.push(format!(
            "    <section data-dossier-project=\"{}\"><h2>{}</h2><p>{}</p></section>",
            escape_html(&project.commit_sha),
            escape_html(&project.name),
            escape_html(role_summary),
        ));
    }

    let route = format!("/dossier?track={}", dossier.active_track);
    (route, title, desc, body_parts.join("\n"))
}

pub fn render_dossier_variant_shell(track_id: &str) -> String {
    let (route, title, desc, body) = render_dossier_variant_body(track_id);
    html_document(None, &route, &title, &desc, None, &body)
}

fn write_file_creating_parents(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
    }
    std::fs::write(path, content).map_err(|e| format!("Failed to write {}: {e}", path.display()))
}

pub fn write_resume_texts(out_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut written = Vec::new();
    let full_path = out_dir.join("resume.txt");
    let full_text = resolve_resume_text("/resume.txt")
        .ok_or_else(|| "Failed to resolve /resume.txt".to_string())?;
    write_file_creating_parents(&full_path, &full_text)?;
    written.push(full_path);

    for resume in ROLE_RESUMES.iter() {
        let route = format!("/resume/{}.txt", resume.id.as_str());
        let text =
            resolve_resume_text(&route).ok_or_else(|| format!("Failed to resolve {route}"))?;
        let file_path = out_dir
            .join("resume")
            .join(format!("{}.txt", resume.id.as_str()));
        write_file_creating_parents(&file_path, &text)?;
        written.push(file_path);
    }

    Ok(written)
}

pub fn prerender_output_path(out_dir: &Path, route_path: &str) -> PathBuf {
    match route_path {
        "/" | "" => out_dir.join("index.html"),
        // Rewritten routes live under /_prerender so static filesystem paths
        // never shadow query-based or SPA rewrites (or dist/world/ static assets).
        "/recruiter" => out_dir.join("_prerender/recruiter.html"),
        "/dossier" => out_dir.join("_prerender/dossier-motorsport.html"),
        "/world" => out_dir.join("_prerender/world.html"),
        other => out_dir
            .join(other.trim_start_matches('/'))
            .join("index.html"),
    }
}

pub fn write_prerendered_shells_with_options(
    out_dir: &Path,
    shell_html_path: Option<&Path>,
    canonical_origin: Option<&str>,
) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("Failed to create prerender directory: {e}"))?;

    let template: Option<String> = if let Some(explicit) = shell_html_path {
        let raw = std::fs::read_to_string(explicit)
            .map_err(|e| format!("Failed to read shell HTML {}: {e}", explicit.display()))?;
        Some(raw)
    } else {
        let candidate = out_dir.join("index.html");
        match std::fs::read_to_string(&candidate) {
            Ok(raw) if is_trunk_shell(&raw) => Some(raw),
            _ => None,
        }
    };
    let template_ref = template.as_deref();

    let mut written = Vec::new();
    for route in prerender_routes() {
        // `/dossier` maps to `_prerender/dossier-motorsport.html`, written once
        // by the `DOSSIER_TRACKS` loop below with full track-variant content.
        if route.path == "/dossier" {
            continue;
        }
        let file_path = prerender_output_path(out_dir, &route.path);
        let html = html_document(
            template_ref,
            &route.path,
            &route.title,
            &route.description,
            canonical_origin,
            &route_body_html(&route),
        );
        write_file_creating_parents(&file_path, &html)?;
        written.push(file_path);
    }

    let not_found_title = format!("404 Not Found — {}", SITE_IDENTITY_DATA.name);
    let not_found_desc = "The requested page or resume variant does not exist.";
    let not_found_body = format!(
        "    <h1>{}</h1>\n    <p>{}</p>\n    <p><a href=\"/\">Return to portfolio home</a></p>",
        escape_html(&not_found_title),
        escape_html(not_found_desc)
    );
    let not_found_path = out_dir.join("404.html");
    write_file_creating_parents(
        &not_found_path,
        &html_document(
            template_ref,
            "/404",
            &not_found_title,
            not_found_desc,
            None,
            &not_found_body,
        ),
    )?;
    written.push(not_found_path);

    let prerender_dir = out_dir.join("_prerender");
    for resume in ROLE_RESUMES.iter() {
        let (route, title, desc, body) = render_recruiter_variant_body(resume.id);
        let file_path = prerender_dir.join(format!("recruiter-{}.html", resume.id.as_str()));
        write_file_creating_parents(
            &file_path,
            &html_document(template_ref, &route, &title, &desc, canonical_origin, &body),
        )?;
        written.push(file_path);
    }

    for track in DOSSIER_TRACKS {
        let (route, title, desc, body) = render_dossier_variant_body(track);
        let file_path = prerender_dir.join(format!("dossier-{track}.html"));
        write_file_creating_parents(
            &file_path,
            &html_document(template_ref, &route, &title, &desc, canonical_origin, &body),
        )?;
        written.push(file_path);
    }

    written.extend(write_resume_texts(out_dir)?);
    Ok(written)
}

pub fn write_prerendered_shells(out_dir: &Path) -> Result<Vec<PathBuf>, String> {
    write_prerendered_shells_with_options(out_dir, None, None)
}
