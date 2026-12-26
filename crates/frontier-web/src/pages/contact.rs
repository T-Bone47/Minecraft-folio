use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    IconArrowUpRight, IconBox, IconChevronRight, IconMail, IconNavGlyph, IconSend,
};
use frontier_core::contact_form::{
    CONTACT_LIMITS, ContactSubmission, build_contact_draft, build_mailto_href,
    validate_contact_submission,
};
use frontier_data::SITE_IDENTITY_DATA;
use leptos::prelude::*;
use serde_json::json;
use std::collections::BTreeMap;

pub fn validate_contact_fields(
    name: &str,
    email: &str,
    organisation: &str,
    message: &str,
    website: &str,
) -> Result<ContactSubmission, BTreeMap<String, String>> {
    let payload = json!({
        "name": name,
        "email": email,
        "organisation": organisation,
        "message": message,
        "website": website,
    });
    validate_contact_submission(&payload)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FormStatus {
    Idle,
    Sending,
    Sent,
    Unsent,
}

fn has_control_char(value: &str) -> bool {
    value
        .chars()
        .any(|c| c.is_control() || (c as u32) < 0x20 || (c as u32) == 0x7F)
}

/// Validates a fallback contact email address returned by `/api/contact`.
pub fn safe_fallback_email(raw: &str) -> Option<String> {
    if has_control_char(raw) {
        return None;
    }
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.chars().count() > CONTACT_LIMITS.email_max
        || trimmed.chars().any(char::is_whitespace)
    {
        return None;
    }
    let (local, domain) = trimmed.split_once('@')?;
    if local.is_empty() || domain.contains('@') || domain.starts_with('.') || domain.ends_with('.')
    {
        return None;
    }
    if domain.contains("..") {
        return None;
    }
    let (host, tld) = domain.rsplit_once('.')?;
    if host.is_empty() || tld.len() < 2 || !tld.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some(trimmed.to_string())
}

/// Validates a `mailto:` fallback URI against control-char/header injection and malformed recipients.
pub fn safe_mailto(raw: &str) -> Option<String> {
    if has_control_char(raw) {
        return None;
    }
    let rest = raw.strip_prefix("mailto:")?;
    let (recipient, query_opt) = match rest.split_once('?') {
        Some((r, q)) => (r, Some(q)),
        None => (rest, None),
    };
    if recipient.chars().any(char::is_whitespace) || safe_fallback_email(recipient).is_none() {
        return None;
    }
    if let Some(query) = query_opt
        && query.chars().any(char::is_whitespace)
    {
        return None;
    }
    Some(raw.to_string())
}

/// Validates an `https://` LinkedIn profile fallback URL (strict host allowlist, no userinfo/whitespace/control chars).
pub fn safe_https_linkedin(raw: &str) -> Option<String> {
    if has_control_char(raw) || raw.chars().any(char::is_whitespace) {
        return None;
    }
    let rest = raw.strip_prefix("https://")?;
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let host = match authority.split_once(':') {
        Some((h, port)) => {
            if port.is_empty() || !port.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            h
        }
        None => authority,
    };
    let host_lower = host.to_ascii_lowercase();
    let is_linkedin_host = host_lower == "linkedin.com" || host_lower.ends_with(".linkedin.com");
    if !is_linkedin_host
        || host_lower.starts_with('.')
        || host_lower.contains("..")
        || !host_lower
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
    {
        return None;
    }
    Some(raw.to_string())
}

#[cfg(target_arch = "wasm32")]
async fn post_contact_api(
    name: &str,
    email: &str,
    organisation: &str,
    message: &str,
    website: &str,
) -> Result<(u16, serde_json::Value), String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    let win = web_sys::window().ok_or_else(|| "window unavailable".to_string())?;
    let body = json!({
        "name": name,
        "email": email,
        "organisation": organisation,
        "message": message,
        "website": website,
    })
    .to_string();

    let headers = web_sys::Headers::new().map_err(|e| format!("{e:?}"))?;
    headers
        .set("content-type", "application/json")
        .map_err(|e| format!("{e:?}"))?;

    let opts = web_sys::RequestInit::new();
    opts.set_method("POST");
    opts.set_mode(web_sys::RequestMode::SameOrigin);
    opts.set_credentials(web_sys::RequestCredentials::SameOrigin);
    opts.set_headers(&headers);
    opts.set_body(&wasm_bindgen::JsValue::from_str(&body));

    let req = web_sys::Request::new_with_str_and_init("/api/contact", &opts)
        .map_err(|e| format!("{e:?}"))?;
    let resp_val = JsFuture::from(win.fetch_with_request(&req))
        .await
        .map_err(|e| format!("{e:?}"))?;
    let resp: web_sys::Response = resp_val
        .dyn_into()
        .map_err(|_| "invalid response object".to_string())?;
    let status = resp.status();
    let text_promise = resp.text().map_err(|e| format!("{e:?}"))?;
    let text = JsFuture::from(text_promise)
        .await
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default();
    let parsed = serde_json::from_str::<serde_json::Value>(&text)
        .unwrap_or_else(|_| serde_json::Value::Object(Default::default()));
    Ok((status, parsed))
}

#[component]
pub fn ContactPage() -> impl IntoView {
    let identity = &*SITE_IDENTITY_DATA;
    let default_email = identity.social.email.clone();
    let default_linkedin = identity.social.linkedin.clone();
    let default_github = identity.social.github.clone();
    let email_href = format!("mailto:{default_email}");

    let name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let organisation = RwSignal::new(String::new());
    let message = RwSignal::new(String::new());
    let website = RwSignal::new(String::new());

    let errors = RwSignal::new(BTreeMap::<String, String>::new());
    let status = RwSignal::new(FormStatus::Idle);
    let notice = RwSignal::new(None::<String>);
    let fallback_mailto = RwSignal::new(String::new());
    let fallback_email = RwSignal::new(default_email.clone());
    let fallback_linkedin = RwSignal::new(default_linkedin.clone());
    let copied_target = RwSignal::new(None::<&'static str>);
    let copy_generation = RwSignal::new(0_u64);
    let manual_copy_value = RwSignal::new(None::<String>);

    let reset_transient_feedback = move |clear_mailto: bool| {
        let _ = copied_target.try_set(None);
        let _ = copy_generation.try_update(|g| *g = g.wrapping_add(1));
        let _ = manual_copy_value.try_set(None);
        if clear_mailto {
            let _ = fallback_mailto.try_set(String::new());
        }
    };

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if status.get_untracked() == FormStatus::Sending {
            return;
        }

        let n = name.get_untracked();
        let em = email.get_untracked();
        let org = organisation.get_untracked();
        let msg = message.get_untracked();
        let hp = website.get_untracked();

        notice.set(None);
        reset_transient_feedback(true);

        if let Err(validation_errors) = validate_contact_fields(&n, &em, &org, &msg, &hp) {
            errors.set(validation_errors);
            status.set(FormStatus::Idle);
            return;
        }

        errors.set(BTreeMap::new());
        status.set(FormStatus::Sending);

        let local_mailto = build_mailto_href(Some(&n), Some(&org), Some(&msg));
        let def_email = SITE_IDENTITY_DATA.social.email.clone();
        let def_linkedin = SITE_IDENTITY_DATA.social.linkedin.clone();

        #[cfg(target_arch = "wasm32")]
        {
            wasm_bindgen_futures::spawn_local(async move {
                match post_contact_api(&n, &em, &org, &msg, &hp).await {
                    Ok((http_status, body))
                        if (200..300).contains(&http_status)
                            && body.get("ok").and_then(|v| v.as_bool()) == Some(true) =>
                    {
                        let _ = status.try_set(FormStatus::Sent);
                        let _ = name.try_set(String::new());
                        let _ = email.try_set(String::new());
                        let _ = organisation.try_set(String::new());
                        let _ = message.try_set(String::new());
                        let _ = website.try_set(String::new());
                    }
                    Ok((400, body)) => {
                        let mut field_errs = BTreeMap::new();
                        if let Some(map) = body.get("errors").and_then(|v| v.as_object()) {
                            for (k, v) in map {
                                if let Some(s) = v.as_str() {
                                    field_errs.insert(k.clone(), s.to_string());
                                }
                            }
                        }
                        if field_errs.is_empty() {
                            field_errs.insert(
                                "form".to_string(),
                                "Please check the highlighted fields and try again.".to_string(),
                            );
                        }
                        let _ = errors.try_set(field_errs);
                        let _ = status.try_set(FormStatus::Idle);
                    }
                    Ok((_, body)) => {
                        let msg_txt = body
                            .get("message")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Web-form delivery is unavailable right now.")
                            .to_string();
                        let fb_href = body
                            .get("fallback")
                            .and_then(|v| v.as_str())
                            .and_then(safe_mailto)
                            .unwrap_or(local_mailto);
                        let fb_email = body
                            .get("email")
                            .and_then(|v| v.as_str())
                            .and_then(safe_fallback_email)
                            .unwrap_or(def_email);
                        let fb_linkedin = body
                            .get("linkedin")
                            .and_then(|v| v.as_str())
                            .and_then(safe_https_linkedin)
                            .unwrap_or(def_linkedin);
                        let _ = notice.try_set(Some(msg_txt));
                        let _ = fallback_mailto.try_set(fb_href);
                        let _ = fallback_email.try_set(fb_email);
                        let _ = fallback_linkedin.try_set(fb_linkedin);
                        let _ = status.try_set(FormStatus::Unsent);
                    }
                    Err(_) => {
                        let _ = notice
                            .try_set(Some("The web form could not reach the server.".to_string()));
                        let _ = fallback_mailto.try_set(local_mailto);
                        let _ = fallback_email.try_set(def_email);
                        let _ = fallback_linkedin.try_set(def_linkedin);
                        let _ = status.try_set(FormStatus::Unsent);
                    }
                }
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        let _ = (local_mailto, def_email, def_linkedin);
    };

    let copy_value = move |target: &'static str, text: String| {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            use wasm_bindgen::closure::Closure;

            wasm_bindgen_futures::spawn_local(async move {
                if crate::pages::copy_text_to_clipboard(&text).await {
                    let next_gen = copy_generation
                        .try_get_untracked()
                        .unwrap_or(0)
                        .wrapping_add(1);
                    let _ = copy_generation.try_set(next_gen);
                    let _ = manual_copy_value.try_set(None);
                    let _ = copied_target.try_set(Some(target));
                    if let Some(win) = web_sys::window() {
                        let cb = Closure::once_into_js(move || {
                            if copy_generation.try_get_untracked() == Some(next_gen) {
                                let _ = copied_target.try_set(None);
                            }
                        });
                        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                            cb.as_ref().unchecked_ref(),
                            2200,
                        );
                    }
                } else {
                    let _ = copied_target.try_set(None);
                    let _ = manual_copy_value.try_set(Some(text));
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (target, text);
    };

    let field_class = "w-full bg-[#101115] border-2 border-[#262A31] focus:border-[#ff8000] outline-none px-3 py-2 text-xs text-white font-mono";

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-[#f4f4f5] font-sans selection:bg-[#ff8000] selection:text-black">
            <PortfolioNav />
            <RedstoneStatusBar
                status="DIRECT UPLINK: EMAIL, LINKEDIN & FORM"
                location="TRICHY, TAMIL NADU, INDIA [10.7905° N, 78.7047° E]"
                badge_text="SLA"
                badge_label="RESPONSE < 24 HOURS"
            />

            <main id="main-content" class="flex-1 max-w-4xl w-full mx-auto px-4 sm:px-6 py-10 sm:py-16 space-y-12">
                <header class="mc-sign p-6 sm:p-8 shadow-[0_6px_0_#000000]">
                    <div class="font-pixel text-[10px] text-yellow-300 mc-text-shadow-gold uppercase tracking-wider mb-2">
                        "COMMUNICATION UPLINK & REDSTONE BEACON"
                    </div>
                    <h1 class="font-pixel text-lg min-[400px]:text-2xl sm:text-4xl md:text-5xl text-white mc-text-shadow uppercase tracking-wide leading-tight break-words">
                        "Direct Transmission"
                    </h1>
                    <div class="font-pixel text-xs sm:text-sm text-yellow-400 mc-text-shadow-gold mt-2 uppercase">
                        "LET'S BUILD SOMETHING USEFUL AND MATHEMATICALLY RIGOROUS"
                    </div>
                    <p class="text-xs sm:text-sm text-[#f5eedc] font-mono leading-relaxed mt-3 max-w-3xl">
                        "Open to engineering inquiries, technical discussions, and collaboration opportunities in motorsport software systems, real-time telemetry pipelines, physics-based simulation, and applied AI/ML architectures."
                    </p>
                </header>

                // 3 Direct Uplink Cards
                <div class="grid grid-cols-1 md:grid-cols-3 gap-6 font-mono">
                    <div class="mc-gui-box h-full p-6 space-y-4 flex flex-col justify-between hover:border-emerald-400 transition-colors">
                        <div class="space-y-3">
                            <div class="flex items-center justify-between">
                                <div class="w-8 h-8 bg-emerald-950 border border-emerald-500 flex items-center justify-center">
                                    <IconMail class="w-4 h-4 text-emerald-400" />
                                </div>
                                <span class="font-pixel text-[8px] text-emerald-400 bg-emerald-950/80 px-2 py-0.5 border border-emerald-800 mc-text-shadow">
                                    "PRIMARY"
                                </span>
                            </div>
                            <div>
                                <div class="font-pixel text-[9px] text-zinc-400 uppercase">"DIRECT INBOX"</div>
                                <div class="text-xs font-bold text-white mt-1 break-all">{default_email.clone()}</div>
                            </div>
                        </div>
                        <a href=email_href class="mc-btn-emerald min-h-[44px] py-2.5 px-3 text-[10px] font-pixel flex items-center justify-between whitespace-nowrap">
                            <span>"SEND EMAIL"</span>
                            <IconChevronRight class="w-3.5 h-3.5 shrink-0" />
                        </a>
                    </div>

                    <div class="mc-gui-box h-full p-6 space-y-4 flex flex-col justify-between hover:border-cyan-400 transition-colors">
                        <div class="space-y-3">
                            <div class="flex items-center justify-between">
                                <div class="w-8 h-8 bg-cyan-950 border border-cyan-500 flex items-center justify-center">
                                    <IconNavGlyph kind="linkedin" class="w-4 h-4 text-cyan-400" />
                                </div>
                                <span class="font-pixel text-[8px] text-cyan-400 bg-cyan-950/80 px-2 py-0.5 border border-cyan-800 mc-text-shadow">
                                    "NETWORK"
                                </span>
                            </div>
                            <div>
                                <div class="font-pixel text-[9px] text-zinc-400 uppercase">"LINKEDIN PROFILE"</div>
                                <div class="text-xs font-bold text-white mt-1 break-words">"linkedin.com/in/"<br />"asish-oliver-56b454324"</div>
                            </div>
                        </div>
                        <a href=default_linkedin.clone() target="_blank" rel="noopener noreferrer" class="mc-btn-stone min-h-[44px] py-2.5 px-3 text-[10px] font-pixel flex items-center justify-between whitespace-nowrap !border-cyan-700 text-cyan-200">
                            <span>"OPEN LINKEDIN"</span>
                            <IconArrowUpRight class="w-3.5 h-3.5 shrink-0" />
                        </a>
                    </div>

                    <div class="mc-gui-box h-full p-6 space-y-4 flex flex-col justify-between hover:border-zinc-400 transition-colors">
                        <div class="space-y-3">
                            <div class="flex items-center justify-between">
                                <div class="w-8 h-8 bg-zinc-900 border border-zinc-600 flex items-center justify-center">
                                    <IconNavGlyph kind="github" class="w-4 h-4 text-zinc-300" />
                                </div>
                                <span class="font-pixel text-[8px] text-zinc-300 bg-zinc-900 px-2 py-0.5 border border-zinc-700 mc-text-shadow">
                                    "CODE"
                                </span>
                            </div>
                            <div>
                                <div class="font-pixel text-[9px] text-zinc-400 uppercase">"GITHUB PROFILE"</div>
                                <div class="text-xs font-bold text-white mt-1 break-all">"github.com/T-Bone47"</div>
                            </div>
                        </div>
                        <a href=default_github target="_blank" rel="noopener noreferrer" class="mc-btn-stone min-h-[44px] py-2.5 px-3 text-[10px] font-pixel flex items-center justify-between whitespace-nowrap">
                            <span>"OPEN GITHUB"</span>
                            <IconArrowUpRight class="w-3.5 h-3.5 shrink-0" />
                        </a>
                    </div>
                </div>

                // Contact Form / Sent State / Fallback
                {move || {
                    if status.get() == FormStatus::Sent {
                        return view! {
                            <div role="status" aria-live="polite" class="mc-gui-box p-6 sm:p-8 space-y-4 font-mono !border-emerald-500">
                                <h2 class="font-pixel text-sm text-emerald-300 mc-text-shadow uppercase">
                                    "Transmission received"
                                </h2>
                                <p class="text-xs text-zinc-300 leading-relaxed">
                                    "Your message is in my inbox. I reply to engineering enquiries within 24 hours; if you asked something that needs a longer answer, expect a short acknowledgement first."
                                </p>
                                <button type="button" on:click=move |_| status.set(FormStatus::Idle) class="mc-btn-stone px-3 py-2 text-[10px] font-pixel">
                                    "SEND ANOTHER"
                                </button>
                            </div>
                        }
                        .into_any();
                    }

                    view! {
                        <form on:submit=on_submit novalidate class="mc-gui-box p-6 sm:p-8 space-y-4 font-mono">
                            <div class="flex flex-wrap items-center justify-between gap-2 border-b-2 border-[#121214] pb-3">
                                <div class="flex items-center gap-2">
                                    <IconSend class="w-4 h-4 text-[#ff8000]" />
                                    <h2 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow uppercase">
                                        "SEND A MESSAGE DIRECTLY"
                                    </h2>
                                </div>
                                <span class="font-pixel text-[9px] text-zinc-500 uppercase">"no account needed"</span>
                            </div>

                            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                                <label class="space-y-1 block">
                                    <span class="font-pixel text-[9px] text-zinc-400 uppercase block">"Name *"</span>
                                    <input
                                        type="text"
                                        name="name"
                                        autocomplete="name"
                                        maxlength=CONTACT_LIMITS.name_max.to_string()
                                        prop:value=move || name.get()
                                        on:input=move |ev| {
                                            name.set(event_target_value(&ev));
                                            reset_transient_feedback(true);
                                        }
                                        aria-invalid=move || if errors.get().contains_key("name") { "true" } else { "false" }
                                        aria-describedby=move || errors.get().contains_key("name").then_some("contact-error-name")
                                        class=field_class
                                        placeholder="Who is writing"
                                    />
                                    {move || errors.get().get("name").cloned().map(|msg| {
                                        view! { <span id="contact-error-name" role="alert" class="text-[10px] text-red-400 block">{msg}</span> }
                                    })}
                                </label>

                                <label class="space-y-1 block">
                                    <span class="font-pixel text-[9px] text-zinc-400 uppercase block">"Email *"</span>
                                    <input
                                        type="email"
                                        name="email"
                                        autocomplete="email"
                                        maxlength=CONTACT_LIMITS.email_max.to_string()
                                        prop:value=move || email.get()
                                        on:input=move |ev| {
                                            email.set(event_target_value(&ev));
                                            reset_transient_feedback(false);
                                        }
                                        aria-invalid=move || if errors.get().contains_key("email") { "true" } else { "false" }
                                        aria-describedby=move || errors.get().contains_key("email").then_some("contact-error-email")
                                        class=field_class
                                        placeholder="you@company.com"
                                    />
                                    {move || errors.get().get("email").cloned().map(|msg| {
                                        view! { <span id="contact-error-email" role="alert" class="text-[10px] text-red-400 block">{msg}</span> }
                                    })}
                                </label>
                            </div>

                            <label class="space-y-1 block">
                                <span class="font-pixel text-[9px] text-zinc-400 uppercase block">"Company / team (optional)"</span>
                                <input
                                    type="text"
                                    name="organisation"
                                    autocomplete="organization"
                                    maxlength=CONTACT_LIMITS.organisation_max.to_string()
                                    prop:value=move || organisation.get()
                                    on:input=move |ev| {
                                        organisation.set(event_target_value(&ev));
                                        reset_transient_feedback(true);
                                    }
                                    aria-invalid=move || if errors.get().contains_key("organisation") { "true" } else { "false" }
                                    aria-describedby=move || errors.get().contains_key("organisation").then_some("contact-error-organisation")
                                    class=field_class
                                    placeholder="Team, school or organisation"
                                />
                                {move || errors.get().get("organisation").cloned().map(|msg| {
                                    view! { <span id="contact-error-organisation" role="alert" class="text-[10px] text-red-400 block">{msg}</span> }
                                })}
                            </label>

                            <label class="space-y-1 block">
                                <span class="font-pixel text-[9px] text-zinc-400 uppercase block">"Message *"</span>
                                <textarea
                                    name="message"
                                    rows="5"
                                    maxlength=CONTACT_LIMITS.message_max.to_string()
                                    prop:value=move || message.get()
                                    on:input=move |ev| {
                                        message.set(event_target_value(&ev));
                                        reset_transient_feedback(true);
                                    }
                                    aria-invalid=move || if errors.get().contains_key("message") { "true" } else { "false" }
                                    aria-describedby=move || errors.get().contains_key("message").then_some("contact-error-message")
                                    class=format!("{field_class} resize-y")
                                    placeholder="The role, project or question you have in mind"
                                ></textarea>
                                <span class="flex items-center justify-between text-[10px] text-zinc-500">
                                    <span>
                                        {move || match errors.get().get("message").cloned() {
                                            Some(err) => view! { <span id="contact-error-message" role="alert" class="text-red-400">{err}</span> }.into_any(),
                                            None => view! { <span>"Minimum 20 characters."</span> }.into_any(),
                                        }}
                                    </span>
                                    <span>{move || format!("{}/{}", message.get().chars().count(), CONTACT_LIMITS.message_max)}</span>
                                </span>
                            </label>

                            // Honeypot field: hidden from humans, caught server-side & client-side
                            <div class="hidden" aria-hidden="true">
                                <label>
                                    "Website"
                                    <input
                                        type="text"
                                        name="website"
                                        tabindex="-1"
                                        autocomplete="off"
                                        prop:value=move || website.get()
                                        on:input=move |ev| website.set(event_target_value(&ev))
                                    />
                                </label>
                            </div>

                            {move || errors.get().get("form").cloned().map(|err| {
                                view! { <p role="alert" class="text-[10px] text-red-400">{err}</p> }
                            })}

                            {move || (status.get() == FormStatus::Unsent).then(|| {
                                let n = name.get();
                                let org = organisation.get();
                                let msg = message.get();
                                let draft = build_contact_draft(Some(&n), Some(&org), Some(&msg));
                                let fb_mailto = {
                                    let saved = fallback_mailto.get();
                                    safe_mailto(&saved)
                                        .unwrap_or_else(|| build_mailto_href(Some(&n), Some(&org), Some(&msg)))
                                };
                                let fb_email = fallback_email.get();
                                let fb_email_copy = fb_email.clone();
                                let fb_linkedin = fallback_linkedin.get();
                                let draft_txt = draft.clipboard_text.clone();
                                let notice_txt = notice.get().unwrap_or_else(|| "Web-form delivery is unavailable right now.".to_string());

                                view! {
                                    <div role="alert" data-testid="contact-fallback" class="mc-slot-box p-3.5 space-y-3 border-cyan-800">
                                        <p class="text-[11px] text-cyan-100 leading-relaxed">
                                            {format!("{notice_txt} Your draft is still here—open it in your email app, copy the email address, or message directly on LinkedIn.")}
                                        </p>
                                        <div class="text-[11px] text-zinc-300 break-all">
                                            "Direct email: "
                                            <strong class="text-white">{fb_email}</strong>
                                        </div>
                                        <div class="flex flex-wrap items-center gap-2.5">
                                            <a href=fb_mailto class="mc-btn-emerald inline-flex items-center gap-2 px-3.5 py-2 text-[10px] font-pixel">
                                                <IconMail class="w-3.5 h-3.5" />
                                                <span>"OPEN IN EMAIL APP"</span>
                                            </a>
                                            <button
                                                type="button"
                                                on:click=move |_| copy_value("email", fb_email_copy.clone())
                                                class="mc-btn-stone inline-flex items-center gap-2 px-3.5 py-2 text-[10px] font-pixel"
                                            >
                                                {move || if copied_target.get() == Some("email") { "EMAIL COPIED" } else { "COPY EMAIL" }}
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| copy_value("draft", draft_txt.clone())
                                                class="mc-btn-stone inline-flex items-center gap-2 px-3.5 py-2 text-[10px] font-pixel"
                                            >
                                                {move || if copied_target.get() == Some("draft") { "DRAFT COPIED" } else { "COPY DRAFT" }}
                                            </button>
                                            <a href=fb_linkedin target="_blank" rel="noopener noreferrer" class="mc-btn-stone inline-flex items-center gap-2 px-3.5 py-2 text-[10px] font-pixel !border-cyan-700 text-cyan-200">
                                                <span>"MESSAGE ON LINKEDIN"</span>
                                                <IconArrowUpRight class="w-3 h-3" />
                                            </a>
                                        </div>
                                        {move || manual_copy_value.get().map(|val| {
                                            view! {
                                                <div class="mc-slot-box p-2.5 text-[11px] text-zinc-300 space-y-1">
                                                    <span class="text-[10px] text-zinc-400 block">
                                                        "Clipboard access is unavailable — press Ctrl+C / Cmd+C to copy:"
                                                    </span>
                                                    <input
                                                        type="text"
                                                        readonly
                                                        prop:value=val
                                                        class="w-full bg-[#09090b] border border-zinc-700 px-2 py-1 text-xs text-emerald-300 font-mono select-all"
                                                    />
                                                </div>
                                            }
                                        })}
                                    </div>
                                }
                            })}

                            <div class="flex flex-wrap items-center justify-between gap-3 pt-1">
                                <p class="text-[10px] text-zinc-500 leading-relaxed max-w-sm">
                                    "Sent straight to my inbox. Nothing is stored on this site and there is no tracking on this form."
                                </p>
                                <button
                                    type="submit"
                                    disabled=move || status.get() == FormStatus::Sending
                                    class="mc-btn-emerald px-4 py-2.5 text-[11px] font-pixel flex items-center gap-2 disabled:opacity-60"
                                >
                                    <IconSend class="w-3.5 h-3.5" />
                                    <span>{move || if status.get() == FormStatus::Sending { "TRANSMITTING" } else { "TRANSMIT MESSAGE" }}</span>
                                </button>
                            </div>
                        </form>
                    }
                    .into_any()
                }}

                // Command Block Transmission Panel
                <section class="mc-command-block p-6 sm:p-8 space-y-4 font-mono shadow-[0_0_24px_rgba(157,113,184,0.3)]">
                    <div class="flex flex-wrap items-center justify-between gap-3 border-b-2 border-[#140f1a] pb-3">
                        <h2 class="font-pixel text-xs text-white mc-text-shadow">
                            "COMMAND BLOCK // PROTOCOL TRANSMISSION"
                        </h2>
                        <span class="font-pixel text-[9px] text-purple-300 bg-purple-950/80 px-2 py-0.5 border border-purple-700 mc-text-shadow">
                            "COMMAND_BLOCK_IMPULSE"
                        </span>
                    </div>

                    <div class="mc-slot-box p-3 font-mono text-xs text-emerald-400 break-words">
                        <span class="text-zinc-500">"> "</span>
                        <span>"/tell @asish_oliver \"Inquiring about Motorsport Software Engineering & Simulation Pipelines\""</span>
                    </div>

                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs">
                        <div class="mc-slot-box p-3 space-y-1">
                            <span class="text-[10px] text-zinc-400 uppercase font-pixel">"GEOGRAPHIC BASE"</span>
                            <div class="text-white font-semibold">"Trichy, Tamil Nadu, India"</div>
                            <div class="text-[11px] text-zinc-400">"Coordinates: 10.7905° N, 78.7047° E"</div>
                        </div>
                        <div class="mc-slot-box p-3 space-y-1">
                            <span class="text-[10px] text-zinc-400 uppercase font-pixel">"TRANSMISSION LATENCY"</span>
                            <div class="text-emerald-400 font-semibold">"< 24 Hours Response Guarantee"</div>
                            <div class="text-[11px] text-zinc-400">"Directly monitored inbox"</div>
                        </div>
                    </div>
                </section>

                <div class="mc-gui-box p-6 flex flex-col sm:flex-row items-center justify-between gap-4 font-mono">
                    <div>
                        <div class="font-pixel text-sm text-white mc-text-shadow">"Want to see the interactive campus?"</div>
                        <div class="text-xs text-zinc-400 mt-1">"Explore the 3D motorsport circuit and visit each engineering facility."</div>
                    </div>
                    <a href="/world" class="mc-btn-gold px-4 py-2.5 text-xs flex items-center gap-2 shrink-0">
                        <IconBox class="w-4 h-4" />
                        <span>"ENTER 3D WORLD"</span>
                        <IconChevronRight class="w-3.5 h-3.5" />
                    </a>
                </div>
            </main>

            <PortfolioFooter />
        </div>
    }
}
