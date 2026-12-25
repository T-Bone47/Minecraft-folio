use frontier_core::dossier::get_candidate_dossier;
use frontier_core::resume_text::{build_resume_text, build_role_resume_text};
use frontier_data::{PROJECTS, ROLE_RESUMES, SEO, SITE_IDENTITY_DATA, order_role_resumes};
use std::path::{Path, PathBuf};

const DOSSIER_TRACKS: [&str; 4] = ["motorsport", "systems", "aiml", "architect"];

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
            path: "/summary".to_string(),
            title: format!("Recruiter Summary — {}", SITE_IDENTITY_DATA.name),
            description: SEO.description.clone(),
        },
        PrerenderRoute {
            path: "/projects".to_string(),
            title: format!("Systems Index — {}", SITE_IDENTITY_DATA.name),
            description: SEO.description.clone(),
        },
        PrerenderRoute {
            path: "/world".to_string(),
            title: format!("3D Engineering Campus — {}", SITE_IDENTITY_DATA.name),
            description: SEO.description.clone(),
        },
        PrerenderRoute {
            path: "/handoff".to_string(),
            title: format!("Frontier Handoff — {}", SITE_IDENTITY_DATA.name),
            description: SEO.description.clone(),
        },
    ];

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

fn html_document(route: &str, title: &str, description: &str, body_html: &str) -> String {
    let title = escape_html(title);
    let desc = escape_html(description);
    let route = escape_html(route);
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\" />\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n  <title>{title}</title>\n  <meta name=\"description\" content=\"{desc}\" />\n  <meta property=\"og:title\" content=\"{title}\" />\n  <meta property=\"og:description\" content=\"{desc}\" />\n  <meta property=\"og:image\" content=\"/og-image.png\" />\n  <meta data-frontier-route=\"{route}\" />\n</head>\n<body>\n  <main id=\"frontier-root\">\n{body_html}\n  </main>\n</body>\n</html>\n"
    )
}

pub fn render_static_shell(route: &PrerenderRoute) -> String {
    let title = escape_html(&route.title);
    let desc = escape_html(&route.description);
    let body = format!("    <h1>{title}</h1>\n    <p>{desc}</p>");
    html_document(&route.path, &route.title, &route.description, &body)
}

pub fn render_not_found_shell() -> String {
    let title = format!("404 Not Found — {}", SITE_IDENTITY_DATA.name);
    let desc = "The requested page or resume variant does not exist.";
    let body = format!(
        "    <h1>{}</h1>\n    <p>{}</p>\n    <p><a href=\"/\">Return to portfolio home</a></p>",
        escape_html(&title),
        escape_html(desc)
    );
    html_document("/404", &title, desc, &body)
}

pub fn render_recruiter_variant_shell(role_id: frontier_data::RoleResumeId) -> String {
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
    ];
    for resume in ordered {
        body_parts.push(format!(
            "    <article data-role-resume=\"{id}\">\n      <h2>{headline}</h2>\n      <p>{summary}</p>\n      <a href=\"{pdf}\">{label} (PDF)</a>\n      <a href=\"{txt}\">{label} (ATS Text)</a>\n    </article>",
            id = escape_html(resume.id.as_str()),
            headline = escape_html(&resume.headline),
            summary = escape_html(&resume.summary),
            pdf = escape_html(&resume.pdf_href),
            txt = escape_html(&resume.text_href),
            label = escape_html(&resume.short_label),
        ));
    }

    let route = format!("/recruiter?role={}", role_id.as_str());
    html_document(&route, &title, &desc, &body_parts.join("\n"))
}

pub fn render_dossier_variant_shell(track_id: &str) -> String {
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
        body_parts.push(format!(
            "    <section data-dossier-project=\"{}\"><h2>{}</h2></section>",
            escape_html(&project.commit_sha),
            escape_html(&project.name),
        ));
    }

    let route = format!("/dossier?track={}", dossier.active_track);
    html_document(&route, &title, &desc, &body_parts.join("\n"))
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
        // never shadow query-based or SPA rewrites on Vercel.
        "/recruiter" => out_dir.join("_prerender/recruiter.html"),
        "/dossier" => out_dir.join("_prerender/dossier-motorsport.html"),
        "/world" => out_dir.join("_prerender/world.html"),
        other => out_dir
            .join(other.trim_start_matches('/'))
            .join("index.html"),
    }
}

pub fn write_prerendered_shells(out_dir: &Path) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("Failed to create prerender directory: {e}"))?;
    let mut written = Vec::new();
    for route in prerender_routes() {
        let file_path = prerender_output_path(out_dir, &route.path);
        write_file_creating_parents(&file_path, &render_static_shell(&route))?;
        written.push(file_path);
    }

    let not_found_path = out_dir.join("404.html");
    write_file_creating_parents(&not_found_path, &render_not_found_shell())?;
    written.push(not_found_path);

    let prerender_dir = out_dir.join("_prerender");
    for resume in ROLE_RESUMES.iter() {
        let file_path = prerender_dir.join(format!("recruiter-{}.html", resume.id.as_str()));
        write_file_creating_parents(&file_path, &render_recruiter_variant_shell(resume.id))?;
        written.push(file_path);
    }

    for track in DOSSIER_TRACKS {
        let file_path = prerender_dir.join(format!("dossier-{track}.html"));
        write_file_creating_parents(&file_path, &render_dossier_variant_shell(track))?;
        written.push(file_path);
    }

    written.extend(write_resume_texts(out_dir)?);
    Ok(written)
}
