pub mod about;
pub mod avatar;
pub mod chaos;
pub mod contact;
pub mod dossier;
pub mod engineering;
pub mod experience;
pub mod experience_detail;
pub mod experience_evidence;
pub mod forge;
pub mod garage;
pub mod handoff;
pub mod home;
pub mod multiverse;
pub mod not_found;
pub mod observatory;
pub mod profile;
pub mod proofcast;
pub mod recruiter;
pub mod roleforge;
pub mod roleforge_subpages;
pub mod silicon;
pub mod sourcecore;
pub mod strategy;
pub mod summary;
pub mod telemetry;
pub mod visit;
pub mod work;
pub mod work_detail;
pub mod world;

use frontier_data::{EvidenceLevel, Metric, ProjectDomain, ProjectStatus};

pub fn status_label(status: ProjectStatus) -> &'static str {
    match status {
        ProjectStatus::Completed => "COMPLETED",
        ProjectStatus::Active => "ACTIVE",
        ProjectStatus::NearCompletion => "NEAR COMPLETION",
        ProjectStatus::InDevelopment => "IN DEVELOPMENT",
        ProjectStatus::Experimental => "EXPERIMENTAL",
    }
}

pub fn domain_label(domain: ProjectDomain) -> &'static str {
    match domain {
        ProjectDomain::Motorsport => "MOTORSPORT",
        ProjectDomain::Simulation => "SIMULATION",
        ProjectDomain::AiMl => "AI / ML",
        ProjectDomain::Game => "GAME",
        ProjectDomain::Data => "DATA",
    }
}

pub fn evidence_level_str(level: EvidenceLevel) -> &'static str {
    match level {
        EvidenceLevel::RepositoryReported => "repository-reported",
        EvidenceLevel::Unverified => "unverified",
        EvidenceLevel::Verified => "verified",
        EvidenceLevel::Measured => "measured",
        EvidenceLevel::Tested => "tested",
        EvidenceLevel::Illustrative => "illustrative",
        EvidenceLevel::Synthetic => "synthetic",
        EvidenceLevel::Planned => "planned",
        EvidenceLevel::InDevelopment => "in-development",
    }
}

pub fn metric_evidence_level(metric: &Metric) -> EvidenceLevel {
    metric.evidence.unwrap_or_else(|| {
        if metric.is_verified.unwrap_or(false) {
            EvidenceLevel::Verified
        } else {
            EvidenceLevel::InDevelopment
        }
    })
}

pub fn evidence_tone_class(level: EvidenceLevel) -> &'static str {
    match level {
        EvidenceLevel::Verified | EvidenceLevel::Measured => {
            "text-emerald-300 border-emerald-700/60"
        }
        EvidenceLevel::Tested => "text-sky-300 border-sky-700/60",
        EvidenceLevel::RepositoryReported
        | EvidenceLevel::Illustrative
        | EvidenceLevel::Synthetic => "text-amber-300 border-amber-700/60",
        EvidenceLevel::Unverified | EvidenceLevel::Planned | EvidenceLevel::InDevelopment => {
            "text-zinc-400 border-zinc-700"
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub async fn copy_text_to_clipboard(text: &str) -> bool {
    let Some(win) = web_sys::window() else {
        return false;
    };
    let clipboard = win.navigator().clipboard();
    wasm_bindgen_futures::JsFuture::from(clipboard.write_text(text))
        .await
        .is_ok()
}

#[cfg(target_arch = "wasm32")]
pub fn trigger_print() {
    if let Some(win) = web_sys::window() {
        let _ = win.print();
    }
}

#[cfg(target_arch = "wasm32")]
pub fn replace_query_param(key: &str, value: &str) {
    let Some(win) = web_sys::window() else {
        return;
    };
    let Ok(pathname) = win.location().pathname() else {
        return;
    };
    let target = format!("{pathname}?{key}={value}");
    if let Ok(history) = win.history() {
        let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&target));
    }
}

#[cfg(target_arch = "wasm32")]
pub fn download_text_file(filename: &str, mime: &str, content: &str) {
    use wasm_bindgen::JsCast;
    let Some(win) = web_sys::window() else {
        return;
    };
    let Some(doc) = win.document() else {
        return;
    };
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(content));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    if let Ok(el) = doc.create_element("a")
        && let Ok(anchor) = el.dyn_into::<web_sys::HtmlAnchorElement>()
    {
        anchor.set_href(&url);
        anchor.set_download(filename);
        anchor.click();
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}

#[cfg(not(target_arch = "wasm32"))]
pub fn download_text_file(_filename: &str, _mime: &str, _content: &str) {}
