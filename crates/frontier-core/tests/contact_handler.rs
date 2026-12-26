use frontier_core::contact_form::{ContactSubmission, validate_contact_submission};
use frontier_core::contact_rate_limit::{
    ContactPostAction, ContactPostConfig, ContactPostHeaders, ContactRateLimiter,
    DEFAULT_CONTACT_FROM_EMAIL, NO_STORE_CACHE_CONTROL, RATE_LIMIT_MAX_ATTEMPTS,
    RATE_LIMIT_WINDOW_MS, RESEND_ENDPOINT, extract_client_ip, is_same_origin, prepare_contact_post,
    resend_failure_response, resend_success_response,
};
use frontier_core::resume_text::{build_resume_text, build_role_resume_text};
use frontier_data::{SITE_IDENTITY_DATA, get_role_resume};
use serde_json::{Value, json};

fn valid_payload() -> Value {
    json!({
        "name": "Priya Raman",
        "email": "priya.raman@example.com",
        "organisation": "Example Motorsport",
        "message": "We are hiring for a telemetry role and would like to talk about your F1 pipeline.",
        "website": ""
    })
}

fn default_headers() -> ContactPostHeaders<'static> {
    ContactPostHeaders {
        origin: Some("https://asish-engineering-world.vercel.app"),
        host: Some("asish-engineering-world.vercel.app"),
        forwarded_host: None,
        x_forwarded_for: Some("10.0.0.1"),
        x_real_ip: None,
    }
}

fn config_without_key(now_ms: i64) -> ContactPostConfig<'static> {
    ContactPostConfig {
        resend_api_key: None,
        from_email: None,
        to_email: None,
        received_at: "2026-12-25T05:00:00.000Z",
        now_ms,
    }
}

fn expect_respond(action: ContactPostAction) -> (u16, &'static str, Value) {
    match action {
        ContactPostAction::Respond(resp) => (resp.status, resp.cache_control, resp.body),
        ContactPostAction::SendEmail(dispatch) => {
            panic!("expected immediate response, got SendEmail({dispatch:?})")
        }
    }
}

#[test]
fn rejects_non_post_methods_with_405_and_no_store() {
    let mut limiter = ContactRateLimiter::new();
    for method in ["GET", "PUT", "DELETE", "OPTIONS"] {
        let (status, cache_control, body) = expect_respond(prepare_contact_post(
            method,
            &default_headers(),
            b"",
            &config_without_key(1_000),
            &mut limiter,
        ));
        assert_eq!(status, 405, "method {method}");
        assert_eq!(cache_control, NO_STORE_CACHE_CONTROL);
        assert_eq!(body["code"], "method_not_allowed");
    }
}

#[test]
fn rejects_cross_origin_and_accepts_same_origin_or_forwarded_host() {
    assert!(is_same_origin(
        None,
        Some("asish-engineering-world.vercel.app"),
        None
    ));
    assert!(is_same_origin(
        Some("https://asish-engineering-world.vercel.app"),
        Some("asish-engineering-world.vercel.app"),
        None
    ));
    assert!(is_same_origin(
        Some("https://preview.example.com"),
        Some("internal.vercel.internal"),
        Some("preview.example.com, proxy.example.com")
    ));
    assert!(!is_same_origin(
        Some("https://evil.example"),
        Some("asish-engineering-world.vercel.app"),
        None
    ));
    assert!(!is_same_origin(
        Some("https://asish-engineering-world.vercel.app@evil.example"),
        Some("asish-engineering-world.vercel.app"),
        None
    ));
    assert!(!is_same_origin(
        Some("https://asish-engineering-world.vercel.app"),
        None,
        None
    ));
    assert!(!is_same_origin(
        Some("not-a-valid-url"),
        Some("asish-engineering-world.vercel.app"),
        None
    ));
    assert!(!is_same_origin(
        Some("null"),
        Some("asish-engineering-world.vercel.app"),
        None
    ));
    assert!(is_same_origin(
        Some("http://localhost:3000"),
        Some("localhost:3000"),
        None
    ));
    assert!(is_same_origin(
        Some("https://example.com:443"),
        Some("example.com"),
        None
    ));
    assert!(!is_same_origin(
        Some("https://example.com:8443"),
        Some("example.com"),
        None
    ));

    let mut limiter = ContactRateLimiter::new();
    let cross_headers = ContactPostHeaders {
        origin: Some("https://evil.example"),
        host: Some("asish-engineering-world.vercel.app"),
        forwarded_host: None,
        x_forwarded_for: Some("1.2.3.4"),
        x_real_ip: None,
    };
    let (status, cache_control, body) = expect_respond(prepare_contact_post(
        "POST",
        &cross_headers,
        &serde_json::to_vec(&valid_payload()).unwrap(),
        &config_without_key(1_000),
        &mut limiter,
    ));
    assert_eq!(status, 403);
    assert_eq!(cache_control, NO_STORE_CACHE_CONTROL);
    assert_eq!(body["code"], "forbidden");

    let forwarded_headers = ContactPostHeaders {
        origin: Some("https://preview-branch.vercel.app"),
        host: Some("lambda.internal"),
        forwarded_host: Some("preview-branch.vercel.app, edge.vercel.app"),
        x_forwarded_for: Some("2.3.4.5"),
        x_real_ip: None,
    };
    let (status, _, body) = expect_respond(prepare_contact_post(
        "POST",
        &forwarded_headers,
        &serde_json::to_vec(&valid_payload()).unwrap(),
        &config_without_key(1_000),
        &mut limiter,
    ));
    assert_eq!(status, 503);
    assert_eq!(body["code"], "not_configured");
}

#[test]
fn rejects_invalid_json_body_with_400() {
    let mut limiter = ContactRateLimiter::new();
    let (status, cache_control, body) = expect_respond(prepare_contact_post(
        "POST",
        &default_headers(),
        b"{not valid json",
        &config_without_key(1_000),
        &mut limiter,
    ));
    assert_eq!(status, 400);
    assert_eq!(cache_control, NO_STORE_CACHE_CONTROL);
    assert_eq!(body["code"], "invalid");
    assert_eq!(body["errors"]["form"], "Expected a JSON body.");
}

#[test]
fn rejects_invalid_fields_and_honeypot_with_400() {
    let mut limiter = ContactRateLimiter::new();
    let bad_fields = json!({
        "name": "A",
        "email": "bad",
        "message": "short"
    });
    let (status, cache_control, body) = expect_respond(prepare_contact_post(
        "POST",
        &default_headers(),
        &serde_json::to_vec(&bad_fields).unwrap(),
        &config_without_key(1_000),
        &mut limiter,
    ));
    assert_eq!(status, 400);
    assert_eq!(cache_control, NO_STORE_CACHE_CONTROL);
    assert_eq!(body["code"], "invalid");
    assert!(body["errors"]["name"].is_string());
    assert!(body["errors"]["email"].is_string());
    assert!(body["errors"]["message"].is_string());

    let honeypot = json!({
        "name": "Priya Raman",
        "email": "priya.raman@example.com",
        "organisation": "Example Motorsport",
        "message": "We are hiring for a telemetry role and would like to talk about your F1 pipeline.",
        "website": "https://spam.example"
    });
    let (status, _, body) = expect_respond(prepare_contact_post(
        "POST",
        &default_headers(),
        &serde_json::to_vec(&honeypot).unwrap(),
        &config_without_key(2_000),
        &mut limiter,
    ));
    assert_eq!(status, 400);
    assert_eq!(body["code"], "invalid");
    assert_eq!(body["errors"]["form"], "Submission rejected.");
}

#[test]
fn returns_503_with_preserved_draft_mailto_email_and_linkedin_when_key_missing_or_blank() {
    for key in [None, Some(""), Some("   \t  ")] {
        let mut limiter = ContactRateLimiter::new();
        let config = ContactPostConfig {
            resend_api_key: key,
            from_email: None,
            to_email: None,
            received_at: "2026-12-25T05:00:00.000Z",
            now_ms: 1_000,
        };
        let (status, cache_control, body) = expect_respond(prepare_contact_post(
            "POST",
            &default_headers(),
            &serde_json::to_vec(&valid_payload()).unwrap(),
            &config,
            &mut limiter,
        ));
        assert_eq!(status, 503);
        assert_eq!(cache_control, NO_STORE_CACHE_CONTROL);
        assert_eq!(body["code"], "not_configured");
        let fallback = body["fallback"].as_str().unwrap();
        assert!(fallback.starts_with(&format!("mailto:{}?", SITE_IDENTITY_DATA.social.email)));
        assert!(fallback.contains("Priya%20Raman"));
        assert!(fallback.contains("Example%20Motorsport"));
        assert!(fallback.contains("telemetry%20role"));
        assert!(!fallback.contains('+'));
        assert_eq!(body["email"], SITE_IDENTITY_DATA.social.email);
        assert_eq!(body["linkedin"], SITE_IDENTITY_DATA.social.linkedin);
    }
}

#[test]
fn rate_limits_fourth_attempt_and_isolates_clients() {
    assert_eq!(
        extract_client_ip(Some("9.9.9.9, 1.1.1.1"), Some("2.2.2.2")),
        "9.9.9.9"
    );
    assert_eq!(extract_client_ip(Some("  "), Some("2.2.2.2")), "2.2.2.2");
    assert_eq!(extract_client_ip(None, None), "unknown");

    let mut limiter = ContactRateLimiter::new();
    let client_a = ContactPostHeaders {
        x_forwarded_for: Some("9.9.9.9"),
        ..default_headers()
    };
    let client_b = ContactPostHeaders {
        x_forwarded_for: Some("8.8.8.8"),
        ..default_headers()
    };
    let raw = serde_json::to_vec(&valid_payload()).unwrap();
    for attempt in 0..RATE_LIMIT_MAX_ATTEMPTS {
        let (status, _, _) = expect_respond(prepare_contact_post(
            "POST",
            &client_a,
            &raw,
            &config_without_key(1_000 + attempt as i64 * 1_000),
            &mut limiter,
        ));
        assert_eq!(status, 503);
    }

    let (status, cache_control, body) = expect_respond(prepare_contact_post(
        "POST",
        &client_a,
        &raw,
        &config_without_key(4_000),
        &mut limiter,
    ));
    assert_eq!(status, 429);
    assert_eq!(cache_control, NO_STORE_CACHE_CONTROL);
    assert_eq!(body["code"], "rate_limited");
    assert!(body["retryAfterSeconds"].as_u64().unwrap() > 0);

    // Different IP is unaffected.
    let (status_b, _, _) = expect_respond(prepare_contact_post(
        "POST",
        &client_b,
        &raw,
        &config_without_key(4_000),
        &mut limiter,
    ));
    assert_eq!(status_b, 503);

    // After window elapses, client A is allowed again.
    let (status_after, _, _) = expect_respond(prepare_contact_post(
        "POST",
        &client_a,
        &raw,
        &config_without_key(1_000 + RATE_LIMIT_WINDOW_MS),
        &mut limiter,
    ));
    assert_eq!(status_after, 503);

    // Extreme timestamps do not panic or overflow.
    assert!(limiter.check("edge-case", i64::MAX).allowed);
    assert!(limiter.check("edge-case", i64::MIN).allowed);
}

#[test]
fn prepares_resend_dispatch_without_exposing_key_in_debug_and_formats_200_502() {
    let mut limiter = ContactRateLimiter::new();
    let secret = "re_test_secret_value_should_never_leak";
    let config = ContactPostConfig {
        resend_api_key: Some(secret),
        from_email: None,
        to_email: None,
        received_at: "2026-12-25T05:00:00.000Z",
        now_ms: 1_000,
    };

    let action = prepare_contact_post(
        "POST",
        &default_headers(),
        &serde_json::to_vec(&valid_payload()).unwrap(),
        &config,
        &mut limiter,
    );
    let dispatch = match action {
        ContactPostAction::SendEmail(dispatch) => dispatch,
        ContactPostAction::Respond(resp) => panic!("expected SendEmail, got {resp:?}"),
    };
    assert_eq!(dispatch.endpoint, RESEND_ENDPOINT);
    assert_eq!(dispatch.api_key, secret);
    assert!(!format!("{dispatch:?}").contains(secret));
    assert_eq!(dispatch.payload["from"], DEFAULT_CONTACT_FROM_EMAIL);
    assert_eq!(
        dispatch.payload["to"],
        json!([SITE_IDENTITY_DATA.social.email])
    );
    assert_eq!(dispatch.payload["reply_to"], "priya.raman@example.com");
    assert!(
        dispatch.payload["subject"]
            .as_str()
            .unwrap()
            .contains("Priya Raman")
    );
    assert!(
        dispatch.payload["text"]
            .as_str()
            .unwrap()
            .contains("telemetry role")
    );
    assert!(
        dispatch.payload["html"]
            .as_str()
            .unwrap()
            .contains("2026-12-25")
    );

    let submission: ContactSubmission = validate_contact_submission(&valid_payload()).unwrap();
    let fail = resend_failure_response(&submission, "The mail provider rejected the message.");
    assert_eq!(fail.status, 502);
    assert_eq!(fail.cache_control, NO_STORE_CACHE_CONTROL);
    assert_eq!(fail.body["code"], "send_failed");
    assert!(
        fail.body["fallback"]
            .as_str()
            .unwrap()
            .starts_with(&format!("mailto:{}?", SITE_IDENTITY_DATA.social.email))
    );
    assert_eq!(fail.body["email"], SITE_IDENTITY_DATA.social.email);
    assert_eq!(fail.body["linkedin"], SITE_IDENTITY_DATA.social.linkedin);

    let ok = resend_success_response(Some("email_123"));
    assert_eq!(ok.status, 200);
    assert_eq!(ok.cache_control, NO_STORE_CACHE_CONTROL);
    assert_eq!(ok.body, json!({ "ok": true, "id": "email_123" }));

    let ok_null = resend_success_response(None);
    assert_eq!(ok_null.status, 200);
    assert_eq!(ok_null.body, json!({ "ok": true, "id": null }));
}

#[test]
fn resume_text_variants_generate_content_and_unknown_variant_is_none() {
    let full = build_resume_text();
    assert!(full.contains("ASISH OLIVER M"));
    assert!(full.contains("PROFESSIONAL SUMMARY"));
    assert!(full.contains("SELECTED ENGINEERING PROJECTS"));

    let ai_ml = get_role_resume("ai-ml").expect("ai-ml role resume exists");
    let ai_ml_text = build_role_resume_text(ai_ml);
    assert!(ai_ml_text.contains("SELECTED AI/ML PROJECTS"));
    assert!(ai_ml_text.contains(&ai_ml.summary));

    let swe = get_role_resume("software-engineering").expect("swe role resume exists");
    let swe_text = build_role_resume_text(swe);
    assert!(swe_text.contains("SELECTED ENGINEERING PROJECTS"));
    assert!(swe_text.contains(&swe.summary));

    assert!(get_role_resume("unknown").is_none());
}

#[test]
fn escapes_html_xss_in_resend_payload_and_enforces_message_length_ceiling() {
    let mut limiter = ContactRateLimiter::new();
    let config = ContactPostConfig {
        resend_api_key: Some("re_xss_test_key"),
        from_email: None,
        to_email: None,
        received_at: "2026-12-25T05:00:00.000Z",
        now_ms: 1_000,
    };

    let xss_payload = json!({
        "name": "Priya <script>alert(1)</script> & \"quotes\"",
        "email": "priya.raman@example.com",
        "organisation": "Lab & <img src=x onerror=alert(1)> \"Org\"",
        "message": "<script>alert(1)</script> & \"quotes\" message long enough to pass validation.",
        "website": ""
    });
    let dispatch = match prepare_contact_post(
        "POST",
        &default_headers(),
        &serde_json::to_vec(&xss_payload).unwrap(),
        &config,
        &mut limiter,
    ) {
        ContactPostAction::SendEmail(dispatch) => dispatch,
        ContactPostAction::Respond(resp) => panic!("expected SendEmail, got {resp:?}"),
    };
    let html = dispatch.payload["html"].as_str().unwrap();
    assert!(!html.contains("<script>"));
    assert!(!html.contains("<img src=x"));
    assert!(!html.contains("\"quotes\""));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(html.contains("&amp;"));
    assert!(html.contains("&quot;quotes&quot;"));
    assert!(html.contains("&lt;img src=x onerror=alert(1)&gt;"));

    let max_ok = json!({
        "name": "Priya Raman",
        "email": "priya.raman@example.com",
        "organisation": "Example Motorsport",
        "message": "a".repeat(4000),
        "website": ""
    });
    let ok_action = prepare_contact_post(
        "POST",
        &default_headers(),
        &serde_json::to_vec(&max_ok).unwrap(),
        &config,
        &mut limiter,
    );
    assert!(matches!(ok_action, ContactPostAction::SendEmail(_)));

    let too_long = json!({
        "name": "Priya Raman",
        "email": "priya.raman@example.com",
        "organisation": "Example Motorsport",
        "message": "a".repeat(4001),
        "website": ""
    });
    let (status, cache_control, body) = expect_respond(prepare_contact_post(
        "POST",
        &default_headers(),
        &serde_json::to_vec(&too_long).unwrap(),
        &config,
        &mut limiter,
    ));
    assert_eq!(status, 400);
    assert_eq!(cache_control, NO_STORE_CACHE_CONTROL);
    assert_eq!(body["code"], "invalid");
    assert!(body["errors"]["message"].is_string());
}
