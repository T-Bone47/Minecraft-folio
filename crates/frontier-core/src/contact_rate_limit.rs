use crate::contact_form::{
    ContactSubmission, build_contact_email, build_mailto_href, validate_contact_submission,
};
use frontier_data::SITE_IDENTITY_DATA;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fmt;

pub const RATE_LIMIT_WINDOW_MS: i64 = 10 * 60 * 1000;
pub const RATE_LIMIT_MAX_ATTEMPTS: usize = 3;
pub const RATE_LIMIT_MAX_TRACKED_KEYS: usize = 5_000;

pub const RESEND_ENDPOINT: &str = "https://api.resend.com/emails";
pub const DEFAULT_CONTACT_FROM_EMAIL: &str = "Portfolio Contact <onboarding@resend.dev>";
pub const NO_STORE_CACHE_CONTROL: &str = "no-store";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RateLimitDecision {
    pub allowed: bool,
    pub retry_after_seconds: u64,
}

#[derive(Debug, Default, Clone)]
pub struct ContactRateLimiter {
    attempts: BTreeMap<String, Vec<i64>>,
}

impl ContactRateLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn check(&mut self, key: &str, now_ms: i64) -> RateLimitDecision {
        let mut recent: Vec<i64> = self
            .attempts
            .get(key)
            .map(|stamps| {
                stamps
                    .iter()
                    .copied()
                    .filter(|stamp| now_ms.saturating_sub(*stamp) < RATE_LIMIT_WINDOW_MS)
                    .collect()
            })
            .unwrap_or_default();

        if recent.len() >= RATE_LIMIT_MAX_ATTEMPTS {
            let oldest = recent[0];
            self.attempts.insert(key.to_string(), recent);
            let elapsed_ms = now_ms.saturating_sub(oldest).clamp(0, RATE_LIMIT_WINDOW_MS);
            let remaining_ms = (RATE_LIMIT_WINDOW_MS - elapsed_ms).max(1);
            let retry_after = ((remaining_ms as f64) / 1000.0).ceil() as u64;
            return RateLimitDecision {
                allowed: false,
                retry_after_seconds: retry_after.max(1),
            };
        }

        recent.push(now_ms);
        self.attempts.insert(key.to_string(), recent);

        if self.attempts.len() > RATE_LIMIT_MAX_TRACKED_KEYS {
            self.attempts.retain(|_, stamps| {
                stamps
                    .iter()
                    .any(|stamp| now_ms.saturating_sub(*stamp) < RATE_LIMIT_WINDOW_MS)
            });
        }

        RateLimitDecision {
            allowed: true,
            retry_after_seconds: 0,
        }
    }

    pub fn reset(&mut self) {
        self.attempts.clear();
    }
}

fn parse_origin_host(origin: &str) -> Option<String> {
    let (scheme, rest) = origin.split_once("://")?;
    let default_port = if scheme.eq_ignore_ascii_case("https") {
        443u16
    } else if scheme.eq_ignore_ascii_case("http") {
        80u16
    } else {
        return None;
    };

    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty()
        || authority.contains('@')
        || authority.contains('\\')
        || authority
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
    {
        return None;
    }

    if let Some(after_open) = authority.strip_prefix('[') {
        let (addr, tail) = after_open.split_once(']')?;
        if addr.is_empty() {
            return None;
        }
        let host_lower = format!("[{}]", addr.to_ascii_lowercase());
        if tail.is_empty() {
            return Some(host_lower);
        }
        let port_str = tail.strip_prefix(':')?;
        if port_str.is_empty() || !port_str.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let port: u16 = port_str.parse().ok()?;
        if port == default_port {
            Some(host_lower)
        } else {
            Some(format!("{host_lower}:{port}"))
        }
    } else if let Some((host, port_str)) = authority.split_once(':') {
        if host.is_empty()
            || port_str.is_empty()
            || port_str.contains(':')
            || !port_str.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let port: u16 = port_str.parse().ok()?;
        let host_lower = host.to_ascii_lowercase();
        if port == default_port {
            Some(host_lower)
        } else {
            Some(format!("{host_lower}:{port}"))
        }
    } else {
        Some(authority.to_ascii_lowercase())
    }
}

/// Rejects cross-site posts so the endpoint cannot be used as an open relay.
pub fn is_same_origin(
    origin: Option<&str>,
    host: Option<&str>,
    forwarded_host: Option<&str>,
) -> bool {
    let Some(origin) = origin.filter(|o| !o.is_empty()) else {
        return true; // same-origin fetches and server-side calls omit it
    };
    let Some(host) = host.filter(|h| !h.is_empty()) else {
        return false;
    };
    let Some(origin_host) = parse_origin_host(origin) else {
        return false;
    };
    let forwarded = forwarded_host
        .and_then(|v| v.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    origin_host.eq_ignore_ascii_case(host)
        || forwarded.is_some_and(|fh| origin_host.eq_ignore_ascii_case(fh))
}

pub fn extract_client_ip(x_forwarded_for: Option<&str>, x_real_ip: Option<&str>) -> String {
    if let Some(ip) = x_forwarded_for
        .and_then(|v| v.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return ip.to_string();
    }
    x_real_ip
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("unknown")
        .to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactPostHeaders<'a> {
    pub origin: Option<&'a str>,
    pub host: Option<&'a str>,
    pub forwarded_host: Option<&'a str>,
    pub x_forwarded_for: Option<&'a str>,
    pub x_real_ip: Option<&'a str>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct ContactPostConfig<'a> {
    pub resend_api_key: Option<&'a str>,
    pub from_email: Option<&'a str>,
    pub to_email: Option<&'a str>,
    pub received_at: &'a str,
    pub now_ms: i64,
}

impl fmt::Debug for ContactPostConfig<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ContactPostConfig")
            .field("resend_api_key", &self.resend_api_key.map(|_| "<redacted>"))
            .field("from_email", &self.from_email)
            .field("to_email", &self.to_email)
            .field("received_at", &self.received_at)
            .field("now_ms", &self.now_ms)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactHttpResponse {
    pub status: u16,
    pub cache_control: &'static str,
    pub body: Value,
}

#[derive(Clone, PartialEq, Eq)]
pub struct ResendDispatch {
    pub api_key: String,
    pub endpoint: &'static str,
    pub payload: Value,
    pub submission: ContactSubmission,
}

impl fmt::Debug for ResendDispatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResendDispatch")
            .field("api_key", &"<redacted>")
            .field("endpoint", &self.endpoint)
            .field("payload", &self.payload)
            .field("submission", &self.submission)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContactPostAction {
    Respond(ContactHttpResponse),
    SendEmail(ResendDispatch),
}

fn no_store_response(status: u16, body: Value) -> ContactHttpResponse {
    ContactHttpResponse {
        status,
        cache_control: NO_STORE_CACHE_CONTROL,
        body,
    }
}

fn fallback_body(code: &str, message: &str, submission: &ContactSubmission) -> Value {
    json!({
        "code": code,
        "message": message,
        "fallback": build_mailto_href(
            Some(&submission.name),
            Some(&submission.organisation),
            Some(&submission.message),
        ),
        "email": SITE_IDENTITY_DATA.social.email,
        "linkedin": SITE_IDENTITY_DATA.social.linkedin,
    })
}

pub fn resend_failure_response(
    submission: &ContactSubmission,
    message: &str,
) -> ContactHttpResponse {
    no_store_response(502, fallback_body("send_failed", message, submission))
}

pub fn resend_success_response(id: Option<&str>) -> ContactHttpResponse {
    no_store_response(
        200,
        json!({
            "ok": true,
            "id": id,
        }),
    )
}

pub fn preflight_contact_post(
    method: &str,
    headers: &ContactPostHeaders<'_>,
    now_ms: i64,
    limiter: &mut ContactRateLimiter,
) -> Result<String, ContactHttpResponse> {
    if !method.eq_ignore_ascii_case("POST") {
        return Err(no_store_response(
            405,
            json!({
                "code": "method_not_allowed",
                "message": "Method not allowed. Use POST.",
            }),
        ));
    }

    if !is_same_origin(headers.origin, headers.host, headers.forwarded_host) {
        return Err(no_store_response(
            403,
            json!({
                "code": "forbidden",
                "message": "Cross-origin submissions are not accepted.",
            }),
        ));
    }

    let client_key = extract_client_ip(headers.x_forwarded_for, headers.x_real_ip);
    let limit = limiter.check(&client_key, now_ms);
    if !limit.allowed {
        return Err(no_store_response(
            429,
            json!({
                "code": "rate_limited",
                "message": "Too many messages from this connection. Please try again shortly.",
                "retryAfterSeconds": limit.retry_after_seconds,
            }),
        ));
    }

    Ok(client_key)
}

pub fn finalize_contact_post(raw_body: &[u8], config: &ContactPostConfig<'_>) -> ContactPostAction {
    let Ok(payload) = serde_json::from_slice::<Value>(raw_body) else {
        return ContactPostAction::Respond(no_store_response(
            400,
            json!({
                "code": "invalid",
                "errors": { "form": "Expected a JSON body." },
            }),
        ));
    };

    let submission = match validate_contact_submission(&payload) {
        Ok(valid) => valid,
        Err(errors) => {
            return ContactPostAction::Respond(no_store_response(
                400,
                json!({
                    "code": "invalid",
                    "errors": errors,
                }),
            ));
        }
    };

    let Some(api_key) = config
        .resend_api_key
        .map(str::trim)
        .filter(|key| !key.is_empty())
    else {
        return ContactPostAction::Respond(no_store_response(
            503,
            fallback_body(
                "not_configured",
                "Direct web-form delivery is not configured on this deployment. Reach out via email or LinkedIn instead.",
                &submission,
            ),
        ));
    };

    let email = build_contact_email(
        &submission.name,
        &submission.email,
        &submission.organisation,
        &submission.message,
        Some(config.received_at),
    );
    let from = config
        .from_email
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(DEFAULT_CONTACT_FROM_EMAIL);
    let to = config
        .to_email
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(SITE_IDENTITY_DATA.social.email.as_str());

    ContactPostAction::SendEmail(ResendDispatch {
        api_key: api_key.to_string(),
        endpoint: RESEND_ENDPOINT,
        payload: json!({
            "from": from,
            "to": [to],
            "reply_to": submission.email,
            "subject": email.subject,
            "text": email.text,
            "html": email.html,
        }),
        submission,
    })
}

pub fn prepare_contact_post(
    method: &str,
    headers: &ContactPostHeaders<'_>,
    raw_body: &[u8],
    config: &ContactPostConfig<'_>,
    limiter: &mut ContactRateLimiter,
) -> ContactPostAction {
    if let Err(resp) = preflight_contact_post(method, headers, config.now_ms, limiter) {
        return ContactPostAction::Respond(resp);
    }
    finalize_contact_post(raw_body, config)
}
