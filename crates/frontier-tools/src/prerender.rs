use frontier_data::{PROJECTS, SEO, SITE_IDENTITY_DATA};
use std::path::{Path, PathBuf};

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

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn render_static_shell(route: &PrerenderRoute) -> String {
    let title = escape_html(&route.title);
    let desc = escape_html(&route.description);
    let path = escape_html(&route.path);
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\" />\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n  <title>{title}</title>\n  <meta name=\"description\" content=\"{desc}\" />\n  <meta property=\"og:title\" content=\"{title}\" />\n  <meta property=\"og:description\" content=\"{desc}\" />\n  <meta property=\"og:image\" content=\"/og-image.png\" />\n  <meta data-frontier-route=\"{path}\" />\n</head>\n<body>\n  <main id=\"frontier-root\">\n    <h1>{title}</h1>\n    <p>{desc}</p>\n  </main>\n</body>\n</html>\n"
    )
}

pub fn write_prerendered_shells(out_dir: &Path) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("Failed to create prerender directory: {e}"))?;
    let mut written = Vec::new();
    for route in prerender_routes() {
        let rel = route.path.trim_start_matches('/');
        let file_path = if rel.is_empty() {
            out_dir.join("index.html")
        } else {
            out_dir.join(rel).join("index.html")
        };
        if let Some(parent) = file_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
        }
        std::fs::write(&file_path, render_static_shell(&route))
            .map_err(|e| format!("Failed to write {}: {e}", file_path.display()))?;
        written.push(file_path);
    }
    Ok(written)
}
