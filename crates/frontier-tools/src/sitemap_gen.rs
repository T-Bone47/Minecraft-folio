use frontier_data::PROJECTS;
use std::path::Path;
use url::Url;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SiteEnvironment {
    pub site_origin: Option<String>,
    pub vercel_url: Option<String>,
    pub vercel_env: Option<String>,
    pub vercel_target_env: Option<String>,
    pub node_env: Option<String>,
}

impl SiteEnvironment {
    pub fn from_process_env() -> Self {
        Self {
            site_origin: std::env::var("SITE_ORIGIN").ok(),
            vercel_url: std::env::var("VERCEL_URL").ok(),
            vercel_env: std::env::var("VERCEL_ENV").ok(),
            vercel_target_env: std::env::var("VERCEL_TARGET_ENV").ok(),
            node_env: std::env::var("NODE_ENV").ok(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteConfig {
    pub production_origin: Option<String>,
    pub indexable: bool,
    pub metadata_base: String,
}

fn https_origin(value: &str, variable: &str) -> Result<String, String> {
    let err_msg = format!(
        "{variable} must be a public HTTPS origin without a path, query, credentials or fragment."
    );
    let url = Url::parse(value).map_err(|_| err_msg.clone())?;
    let host = url.host_str().unwrap_or("");
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
        || value.contains('?')
        || value.contains('#')
        || host == "localhost"
        || host.ends_with(".localhost")
        || host == "127.0.0.1"
        || host == "[::1]"
    {
        return Err(err_msg);
    }
    Ok(url.origin().ascii_serialization())
}

pub fn resolve_site_config(env: &SiteEnvironment) -> Result<SiteConfig, String> {
    let configured = env
        .site_origin
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let production_origin = match configured {
        Some(raw) => Some(https_origin(raw, "SITE_ORIGIN")?),
        None => None,
    };

    let deployment_host = env
        .vercel_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let deployment_origin = match deployment_host {
        Some(host) => Some(https_origin(&format!("https://{host}"), "VERCEL_URL")?),
        None => None,
    };

    let indexable = production_origin.is_some()
        && env.node_env.as_deref() == Some("production")
        && env.vercel_env.as_deref().is_none_or(|v| v == "production")
        && env
            .vercel_target_env
            .as_deref()
            .is_none_or(|v| v == "production");

    let metadata_base = if indexable {
        production_origin.clone().unwrap_or_default()
    } else {
        deployment_origin
            .or_else(|| production_origin.clone())
            .unwrap_or_else(|| "http://localhost:3000".to_string())
    };

    Ok(SiteConfig {
        production_origin,
        indexable,
        metadata_base,
    })
}

const STATIC_SITEMAP_ROUTES: [(&str, &str, &str); 12] = [
    ("/", "monthly", "1.0"),
    ("/world", "monthly", "0.9"),
    ("/projects", "monthly", "0.9"),
    ("/visit", "monthly", "0.8"),
    ("/engineering", "monthly", "0.7"),
    ("/avatar", "monthly", "0.5"),
    ("/experience", "yearly", "0.7"),
    ("/about", "yearly", "0.7"),
    ("/recruiter", "monthly", "0.8"),
    ("/summary", "monthly", "0.8"),
    ("/multiverse", "monthly", "0.9"),
    ("/contact", "yearly", "0.6"),
];

pub fn generate_sitemap_xml(env: &SiteEnvironment) -> Result<String, String> {
    let config = resolve_site_config(env)?;
    if !config.indexable {
        return Ok(String::new());
    }
    let site_url = config.production_origin.as_deref().unwrap_or("");
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );

    for (path, changefreq, priority) in STATIC_SITEMAP_ROUTES {
        xml.push_str(&format!(
            "  <url>\n    <loc>{site_url}{path}</loc>\n    <changefreq>{changefreq}</changefreq>\n    <priority>{priority}</priority>\n  </url>\n"
        ));
    }

    for project in PROJECTS.iter() {
        let priority = if project.featured { "0.85" } else { "0.7" };
        xml.push_str(&format!(
            "  <url>\n    <loc>{site_url}/projects/{}</loc>\n    <changefreq>monthly</changefreq>\n    <priority>{priority}</priority>\n  </url>\n",
            project.slug
        ));
    }

    xml.push_str("</urlset>\n");
    Ok(xml)
}

pub fn generate_robots_txt(env: &SiteEnvironment) -> Result<String, String> {
    let config = resolve_site_config(env)?;
    if !config.indexable {
        return Ok("User-agent: *\nDisallow: /\n".to_string());
    }
    let origin = config.production_origin.as_deref().unwrap_or("");
    Ok(format!(
        "User-agent: *\nAllow: /\n\nSitemap: {origin}/sitemap.xml\nHost: {origin}\n"
    ))
}

pub fn write_seo_files(out_dir: &Path, env: &SiteEnvironment) -> Result<(), String> {
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("Failed to create SEO output directory: {e}"))?;
    let sitemap = generate_sitemap_xml(env)?;
    let robots = generate_robots_txt(env)?;
    let sitemap_path = out_dir.join("sitemap.xml");
    if !sitemap.is_empty() {
        std::fs::write(&sitemap_path, sitemap)
            .map_err(|e| format!("Failed to write sitemap.xml: {e}"))?;
    } else if let Err(err) = std::fs::remove_file(&sitemap_path)
        && err.kind() != std::io::ErrorKind::NotFound
    {
        return Err(format!("Failed to remove stale sitemap.xml: {err}"));
    }
    std::fs::write(out_dir.join("robots.txt"), robots)
        .map_err(|e| format!("Failed to write robots.txt: {e}"))?;
    Ok(())
}
