use frontier_data::SITE_IDENTITY_DATA;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const RATE_LIMIT_WINDOW_MS: i64 = 10 * 60 * 1000;
pub const RATE_LIMIT_MAX_ATTEMPTS: usize = 3;
pub const RATE_LIMIT_MAX_TRACKED_KEYS: usize = 5_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContactLimits {
    pub name_min: usize,
    pub name_max: usize,
    pub email_max: usize,
    pub organisation_max: usize,
    pub message_min: usize,
    pub message_max: usize,
}

pub const CONTACT_LIMITS: ContactLimits = ContactLimits {
    name_min: 2,
    name_max: 80,
    email_max: 200,
    organisation_max: 120,
    message_min: 20,
    message_max: 4000,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactSubmission {
    pub name: String,
    pub email: String,
    pub organisation: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactEmail {
    pub subject: String,
    pub text: String,
    pub html: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactDraft {
    pub subject: String,
    pub body: String,
    pub clipboard_text: String,
}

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
                    .filter(|stamp| now_ms - *stamp < RATE_LIMIT_WINDOW_MS)
                    .collect()
            })
            .unwrap_or_default();

        if recent.len() >= RATE_LIMIT_MAX_ATTEMPTS {
            let oldest = recent[0];
            self.attempts.insert(key.to_string(), recent);
            let remaining_ms = (RATE_LIMIT_WINDOW_MS - (now_ms - oldest)).max(1);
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
                    .any(|stamp| now_ms - *stamp < RATE_LIMIT_WINDOW_MS)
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

fn value_str(val: Option<&Value>) -> &str {
    val.and_then(Value::as_str).unwrap_or("")
}

/// Matches ECMAScript `String.prototype.trim()` (includes U+FEFF BOM, excludes U+0085 NEL).
fn js_trim(value: &str) -> &str {
    value.trim_matches(|c| {
        matches!(
            c,
            '\u{0009}'..='\u{000D}'
                | '\u{0020}'
                | '\u{00A0}'
                | '\u{1680}'
                | '\u{2000}'..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
        )
    })
}

fn clean_text(value: &str) -> String {
    let filtered: String = value
        .chars()
        .filter(|&c| {
            let code = c as u32;
            !((code <= 0x09) || (0x0B..=0x1F).contains(&code) || code == 0x7F)
        })
        .collect();
    js_trim(&filtered).to_string()
}

fn is_valid_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    if local.is_empty() || domain.contains('@') {
        return false;
    }
    if local.chars().any(char::is_whitespace) || domain.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((host, tld)) = domain.rsplit_once('.') else {
        return false;
    };
    !host.is_empty() && tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic())
}

pub fn validate_contact_submission(
    raw: &Value,
) -> Result<ContactSubmission, BTreeMap<String, String>> {
    let mut errors = BTreeMap::new();
    let Some(input) = raw.as_object() else {
        errors.insert(
            "form".to_string(),
            "Send the form as a JSON object.".to_string(),
        );
        return Err(errors);
    };

    if !value_str(input.get("website")).trim().is_empty() {
        errors.insert("form".to_string(), "Submission rejected.".to_string());
        return Err(errors);
    }

    let name = clean_text(value_str(input.get("name")));
    let email = clean_text(value_str(input.get("email")));
    let organisation = clean_text(value_str(input.get("organisation")));
    let message = clean_text(value_str(input.get("message")));

    let name_len = name.chars().count();
    if name_len < CONTACT_LIMITS.name_min {
        errors.insert(
            "name".to_string(),
            "Please give a name of at least 2 characters.".to_string(),
        );
    } else if name_len > CONTACT_LIMITS.name_max {
        errors.insert(
            "name".to_string(),
            format!(
                "Keep the name under {} characters.",
                CONTACT_LIMITS.name_max
            ),
        );
    }

    if !is_valid_email(&email) {
        errors.insert(
            "email".to_string(),
            "That does not look like an email address.".to_string(),
        );
    } else if email.chars().count() > CONTACT_LIMITS.email_max {
        errors.insert(
            "email".to_string(),
            format!(
                "Keep the email under {} characters.",
                CONTACT_LIMITS.email_max
            ),
        );
    }

    if organisation.chars().count() > CONTACT_LIMITS.organisation_max {
        errors.insert(
            "organisation".to_string(),
            format!(
                "Keep the organisation under {} characters.",
                CONTACT_LIMITS.organisation_max
            ),
        );
    }

    let msg_len = message.chars().count();
    if msg_len < CONTACT_LIMITS.message_min {
        errors.insert(
            "message".to_string(),
            format!(
                "Please write at least {} characters.",
                CONTACT_LIMITS.message_min
            ),
        );
    } else if msg_len > CONTACT_LIMITS.message_max {
        errors.insert(
            "message".to_string(),
            format!(
                "Keep the message under {} characters.",
                CONTACT_LIMITS.message_max
            ),
        );
    }

    if errors.is_empty() {
        Ok(ContactSubmission {
            name,
            email,
            organisation,
            message,
        })
    } else {
        Err(errors)
    }
}

pub fn escape_html(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn build_contact_email(
    name: &str,
    email: &str,
    organisation: &str,
    message: &str,
    received_at: Option<&str>,
) -> ContactEmail {
    let who = if !organisation.is_empty() {
        format!("{name} ({organisation})")
    } else {
        name.to_string()
    };
    let subject: String = format!("Portfolio enquiry — {who}")
        .chars()
        .take(150)
        .collect();

    let mut text_lines = vec![format!("Name: {name}"), format!("Email: {email}")];
    if !organisation.is_empty() {
        text_lines.push(format!("Organisation: {organisation}"));
    }
    if let Some(ts) = received_at.filter(|s| !s.is_empty()) {
        text_lines.push(format!("Received: {ts}"));
    }
    text_lines.push(String::new());
    text_lines.push(message.to_string());
    text_lines.push(String::new());
    text_lines.push(
        "— Sent from the portfolio contact form. Reply directly to this address to answer."
            .to_string(),
    );

    let mut html_lines = vec![
        format!("<p><strong>Name:</strong> {}</p>", escape_html(name)),
        format!("<p><strong>Email:</strong> {}</p>", escape_html(email)),
    ];
    if !organisation.is_empty() {
        html_lines.push(format!(
            "<p><strong>Organisation:</strong> {}</p>",
            escape_html(organisation)
        ));
    }
    if let Some(ts) = received_at.filter(|s| !s.is_empty()) {
        html_lines.push(format!(
            "<p><strong>Received:</strong> {}</p>",
            escape_html(ts)
        ));
    }
    html_lines.push("<hr />".to_string());
    html_lines.push(format!(
        "<p style=\"white-space:pre-wrap\">{}</p>",
        escape_html(message)
    ));
    html_lines.push("<hr />".to_string());
    html_lines.push(
        "<p style=\"color:#666\">Sent from the portfolio contact form. Reply directly to this address to answer.</p>"
            .to_string(),
    );

    ContactEmail {
        subject,
        text: text_lines.join("\n"),
        html: html_lines.join("\n"),
    }
}

pub fn build_contact_draft(
    name: Option<&str>,
    organisation: Option<&str>,
    message: Option<&str>,
) -> ContactDraft {
    let clean_name = name.map(js_trim).unwrap_or("");
    let subject = if clean_name.is_empty() {
        "Portfolio enquiry".to_string()
    } else {
        format!("Portfolio enquiry — {clean_name}")
    };

    let mut body_parts = Vec::new();
    if let Some(org) = organisation.map(js_trim).filter(|s| !s.is_empty()) {
        body_parts.push(format!("Organisation: {org}"));
    }
    if let Some(msg) = message.map(js_trim).filter(|s| !s.is_empty()) {
        body_parts.push(msg.to_string());
    }
    let body = body_parts.join("\n\n");
    let clipboard_text = if body.is_empty() {
        subject.clone()
    } else {
        format!("{subject}\n\n{body}")
    };

    ContactDraft {
        subject,
        body,
        clipboard_text,
    }
}

/// Percent-encodes a value matching JS `encodeURIComponent` (unreserved: `A-Z a-z 0-9 - _ . ! ~ * ' ( )`).
pub(crate) fn encode_url_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => {
                out.push(byte as char);
            }
            _ => {
                out.push('%');
                let hi = byte >> 4;
                let lo = byte & 0x0F;
                out.push(char::from(if hi < 10 { b'0' + hi } else { b'A' + hi - 10 }));
                out.push(char::from(if lo < 10 { b'0' + lo } else { b'A' + lo - 10 }));
            }
        }
    }
    out
}

fn encode_search_param_value(value: &str) -> String {
    // Match WHATWG URLSearchParams encoding with `+` replaced by `%20`:
    // unreserved are A-Z a-z 0-9 * - . _
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                out.push(byte as char);
            }
            _ => {
                out.push('%');
                let hi = byte >> 4;
                let lo = byte & 0x0F;
                out.push(char::from(if hi < 10 { b'0' + hi } else { b'A' + hi - 10 }));
                out.push(char::from(if lo < 10 { b'0' + lo } else { b'A' + lo - 10 }));
            }
        }
    }
    out
}

pub fn build_mailto_href(
    name: Option<&str>,
    organisation: Option<&str>,
    message: Option<&str>,
) -> String {
    let draft = build_contact_draft(name, organisation, message);
    let mut query = format!("subject={}", encode_search_param_value(&draft.subject));
    if !draft.body.is_empty() {
        query.push_str("&body=");
        query.push_str(&encode_search_param_value(&draft.body));
    }
    format!("mailto:{}?{}", SITE_IDENTITY_DATA.social.email, query)
}
