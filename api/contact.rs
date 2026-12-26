use frontier_core::contact_rate_limit::{
    ContactHttpResponse, ContactPostAction, ContactPostConfig, ContactPostHeaders,
    ContactRateLimiter, NO_STORE_CACHE_CONTROL, finalize_contact_post, preflight_contact_post,
    resend_failure_response, resend_success_response,
};
use http::{Request as HttpRequest, StatusCode};
use http_body_util::{BodyExt, LengthLimitError, Limited};
use serde_json::{Value, json};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};

const MAX_REQUEST_BODY_BYTES: usize = 64 * 1024;
const RESEND_TIMEOUT: Duration = Duration::from_secs(10);

static RATE_LIMITER: LazyLock<Mutex<ContactRateLimiter>> =
    LazyLock::new(|| Mutex::new(ContactRateLimiter::new()));

static HTTP_CLIENT: LazyLock<Result<reqwest::Client, String>> = LazyLock::new(|| {
    reqwest::Client::builder()
        .timeout(RESEND_TIMEOUT)
        .build()
        .map_err(|err| format!("failed to build HTTP client: {err}"))
});

#[derive(Debug, Clone)]
struct RuntimeConfig {
    resend_api_key: Option<String>,
    from_email: Option<String>,
    to_email: Option<String>,
    resend_endpoint_override: Option<String>,
    received_at: String,
    now_ms: i64,
}

impl RuntimeConfig {
    fn from_env() -> Self {
        let (now_ms, received_at) = current_timestamp();
        Self {
            resend_api_key: std::env::var("RESEND_API_KEY").ok(),
            from_email: std::env::var("CONTACT_FROM_EMAIL").ok(),
            to_email: std::env::var("CONTACT_TO_EMAIL").ok(),
            resend_endpoint_override: None,
            received_at,
            now_ms,
        }
    }
}

fn current_timestamp() -> (i64, String) {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let now_ms = i64::try_from(duration.as_millis()).unwrap_or(i64::MAX);
    let secs = i64::try_from(duration.as_secs()).unwrap_or(0);
    let millis = duration.subsec_millis();
    (now_ms, format_iso8601_utc(secs, millis))
}

/// Formats a Unix epoch timestamp as RFC 3339 / ISO-8601 UTC (`YYYY-MM-DDTHH:MM:SS.mmmZ`).
/// Uses Howard Hinnant's civil-from-days algorithm with no external crate dependencies.
fn format_iso8601_utc(unix_secs: i64, millis: u32) -> String {
    let days = unix_secs.div_euclid(86_400);
    let secs_of_day = unix_secs.rem_euclid(86_400);
    let hour = secs_of_day / 3_600;
    let minute = (secs_of_day % 3_600) / 60;
    let second = secs_of_day % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(month <= 2);

    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

fn header_str<'a, B>(req: &'a HttpRequest<B>, name: &str) -> Option<&'a str> {
    req.headers().get(name).and_then(|v| v.to_str().ok())
}

fn build_http_response(resp: &ContactHttpResponse) -> Result<Response<ResponseBody>, Error> {
    let status = StatusCode::from_u16(resp.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let payload = serde_json::to_string(&resp.body)?;
    let response = Response::builder()
        .status(status)
        .header("content-type", "application/json; charset=utf-8")
        .header("cache-control", resp.cache_control)
        .body(ResponseBody::from(payload))?;
    Ok(response)
}

fn forbidden_response() -> ContactHttpResponse {
    ContactHttpResponse {
        status: 403,
        cache_control: NO_STORE_CACHE_CONTROL,
        body: json!({
            "code": "forbidden",
            "message": "Cross-origin submissions are not accepted.",
        }),
    }
}

fn extract_origin_header<B>(req: &HttpRequest<B>) -> Result<Option<String>, ContactHttpResponse> {
    let mut values = req.headers().get_all("origin").iter();
    let Some(first) = values.next() else {
        return Ok(None);
    };
    if values.next().is_some() {
        return Err(forbidden_response());
    }
    first
        .to_str()
        .map(|origin| Some(origin.to_string()))
        .map_err(|_| forbidden_response())
}

async fn read_bounded_body<B>(body: B, max_bytes: usize) -> Result<Vec<u8>, ContactHttpResponse>
where
    B: http_body_util::BodyExt,
    B::Error: Into<Error>,
{
    match Limited::new(body, max_bytes).collect().await {
        Ok(collected) => Ok(collected.to_bytes().to_vec()),
        Err(err) if err.downcast_ref::<LengthLimitError>().is_some() => Err(ContactHttpResponse {
            status: 413,
            cache_control: NO_STORE_CACHE_CONTROL,
            body: json!({
                "code": "payload_too_large",
                "message": "Submission body is too large.",
            }),
        }),
        Err(_) => Err(ContactHttpResponse {
            status: 400,
            cache_control: NO_STORE_CACHE_CONTROL,
            body: json!({
                "code": "invalid",
                "errors": { "form": "Could not read request body." },
            }),
        }),
    }
}

fn sanitize_log_preview(raw: &str, api_key: &str) -> String {
    raw.replace(api_key, "<redacted>")
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(300)
        .collect()
}

async fn handle_request<B>(
    req: HttpRequest<B>,
    config: &RuntimeConfig,
    limiter: &Mutex<ContactRateLimiter>,
) -> Result<Response<ResponseBody>, Error>
where
    B: http_body_util::BodyExt,
    B::Error: Into<Error>,
{
    let method = req.method().as_str().to_string();
    let origin = if method.eq_ignore_ascii_case("POST") {
        match extract_origin_header(&req) {
            Ok(origin) => origin,
            Err(err_resp) => return build_http_response(&err_resp),
        }
    } else {
        None
    };
    let host = header_str(&req, "host").map(str::to_string);
    let forwarded_host = header_str(&req, "x-forwarded-host").map(str::to_string);
    let x_forwarded_for = header_str(&req, "x-forwarded-for").map(str::to_string);
    let x_real_ip = header_str(&req, "x-real-ip").map(str::to_string);

    let headers = ContactPostHeaders {
        origin: origin.as_deref(),
        host: host.as_deref(),
        forwarded_host: forwarded_host.as_deref(),
        x_forwarded_for: x_forwarded_for.as_deref(),
        x_real_ip: x_real_ip.as_deref(),
    };

    let preflight = {
        let mut guard = limiter
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        preflight_contact_post(&method, &headers, config.now_ms, &mut guard)
    };
    if let Err(err_resp) = preflight {
        return build_http_response(&err_resp);
    }

    let raw_body = match read_bounded_body(req.into_body(), MAX_REQUEST_BODY_BYTES).await {
        Ok(bytes) => bytes,
        Err(err_resp) => return build_http_response(&err_resp),
    };

    let post_config = ContactPostConfig {
        resend_api_key: config.resend_api_key.as_deref(),
        from_email: config.from_email.as_deref(),
        to_email: config.to_email.as_deref(),
        received_at: &config.received_at,
        now_ms: config.now_ms,
    };

    let action = finalize_contact_post(&raw_body, &post_config);

    let final_resp = match action {
        ContactPostAction::Respond(resp) => resp,
        ContactPostAction::SendEmail(dispatch) => {
            let endpoint = config
                .resend_endpoint_override
                .as_deref()
                .unwrap_or(dispatch.endpoint);
            let client = match HTTP_CLIENT.as_ref() {
                Ok(client) => client,
                Err(_) => {
                    eprintln!("contact form: failed to initialize mail HTTP client");
                    return build_http_response(&resend_failure_response(
                        &dispatch.submission,
                        "The mail provider could not be reached.",
                    ));
                }
            };

            match client
                .post(endpoint)
                .bearer_auth(&dispatch.api_key)
                .json(&dispatch.payload)
                .send()
                .await
            {
                Ok(response) if response.status().is_success() => {
                    let parsed: Value = response.json().await.unwrap_or_else(|_| json!({}));
                    let id = parsed.get("id").and_then(Value::as_str);
                    resend_success_response(id)
                }
                Ok(response) => {
                    let status = response.status();
                    let detail = response.text().await.unwrap_or_default();
                    let preview = sanitize_log_preview(&detail, &dispatch.api_key);
                    eprintln!("contact form: provider rejected the message ({status}) {preview}");
                    resend_failure_response(
                        &dispatch.submission,
                        "The mail provider rejected the message.",
                    )
                }
                Err(error) => {
                    let sanitized = sanitize_log_preview(&error.to_string(), &dispatch.api_key);
                    eprintln!("contact form: provider request failed ({sanitized})");
                    resend_failure_response(
                        &dispatch.submission,
                        "The mail provider could not be reached.",
                    )
                }
            }
        }
    };

    build_http_response(&final_resp)
}

async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    let config = RuntimeConfig::from_env();
    handle_request(req, &config, &RATE_LIMITER).await
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use frontier_data::SITE_IDENTITY_DATA;
    use http_body_util::Full;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    fn valid_body() -> String {
        json!({
            "name": "Priya Raman",
            "email": "priya.raman@example.com",
            "organisation": "Example Motorsport",
            "message": "We are hiring for a telemetry role and would like to talk about your F1 pipeline.",
            "website": ""
        })
        .to_string()
    }

    fn build_request(
        method: &str,
        body: impl Into<Vec<u8>>,
        headers: &[(&str, &str)],
    ) -> HttpRequest<Full<bytes::Bytes>> {
        let mut builder = HttpRequest::builder()
            .method(method)
            .uri("https://asish-engineering-world.vercel.app/api/contact")
            .header("host", "asish-engineering-world.vercel.app")
            .header("content-type", "application/json");
        for (name, value) in headers {
            builder = builder.header(*name, *value);
        }
        builder
            .body(Full::new(bytes::Bytes::from(body.into())))
            .unwrap()
    }

    async fn read_response_json(resp: Response<ResponseBody>) -> (StatusCode, String, Value) {
        let status = resp.status();
        let cache = resp
            .headers()
            .get("cache-control")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let collected = resp.into_body().collect().await.unwrap().to_bytes();
        let body: Value = serde_json::from_slice(&collected).unwrap();
        (status, cache, body)
    }

    fn base_config(api_key: Option<&str>, endpoint_override: Option<String>) -> RuntimeConfig {
        RuntimeConfig {
            resend_api_key: api_key.map(str::to_string),
            from_email: None,
            to_email: None,
            resend_endpoint_override: endpoint_override,
            received_at: "2026-12-25T05:00:00.000Z".to_string(),
            now_ms: 1_000,
        }
    }

    #[test]
    fn formats_iso8601_utc_timestamps_accurately() {
        assert_eq!(format_iso8601_utc(0, 0), "1970-01-01T00:00:00.000Z");
        assert_eq!(
            format_iso8601_utc(1_709_210_096, 789),
            "2024-02-29T12:34:56.789Z"
        );
        assert_eq!(
            format_iso8601_utc(1_798_174_800, 123),
            "2026-12-25T05:00:00.123Z"
        );
    }

    #[test]
    fn sanitizes_provider_log_previews_against_injection_and_secret_leak() {
        let raw = "err\r\nforged\x1b[31msecret=re_live_123\x00end";
        let sanitized = sanitize_log_preview(raw, "re_live_123");
        assert!(!sanitized.contains('\r'));
        assert!(!sanitized.contains('\n'));
        assert!(!sanitized.contains('\x1b'));
        assert!(!sanitized.contains('\0'));
        assert!(!sanitized.contains("re_live_123"));
        assert!(sanitized.contains("<redacted>"));
    }

    #[tokio::test]
    async fn handler_enforces_origin_validation_fallbacks_rate_limit_and_size_cap() {
        let limiter = Mutex::new(ContactRateLimiter::new());
        let cfg = base_config(None, None);

        let req_get = build_request("GET", "", &[]);
        let (status, cache, body) =
            read_response_json(handle_request(req_get, &cfg, &limiter).await.unwrap()).await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(cache, "no-store");
        assert_eq!(body["code"], "method_not_allowed");

        let req_cross = build_request("POST", valid_body(), &[("origin", "https://evil.example")]);
        let (status, cache, _) =
            read_response_json(handle_request(req_cross, &cfg, &limiter).await.unwrap()).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(cache, "no-store");

        let oversized = vec![b'a'; MAX_REQUEST_BODY_BYTES + 1];
        let req_huge = build_request("POST", oversized, &[]);
        let (status, cache, body) =
            read_response_json(handle_request(req_huge, &cfg, &limiter).await.unwrap()).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(cache, "no-store");
        assert_eq!(body["code"], "payload_too_large");

        for _ in 0..3 {
            let req = build_request("POST", valid_body(), &[("x-forwarded-for", "9.9.9.9")]);
            let (status, cache, body) =
                read_response_json(handle_request(req, &cfg, &limiter).await.unwrap()).await;
            assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(cache, "no-store");
            assert_eq!(body["code"], "not_configured");
            assert_eq!(body["email"], SITE_IDENTITY_DATA.social.email);
        }

        let req_4th = build_request("POST", valid_body(), &[("x-forwarded-for", "9.9.9.9")]);
        let (status, cache, body) =
            read_response_json(handle_request(req_4th, &cfg, &limiter).await.unwrap()).await;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(cache, "no-store");
        assert_eq!(body["code"], "rate_limited");
    }

    #[tokio::test]
    async fn handler_rejects_malformed_or_duplicate_origin_and_preflights_before_body_limit() {
        let limiter = Mutex::new(ContactRateLimiter::new());
        let cfg = base_config(None, None);
        let oversized = vec![b'a'; MAX_REQUEST_BODY_BYTES + 1];

        let mut req_bad_utf8 = build_request("POST", valid_body(), &[]);
        req_bad_utf8.headers_mut().insert(
            "origin",
            http::HeaderValue::from_bytes(b"https://\xff.example").unwrap(),
        );
        let (status, cache, body) =
            read_response_json(handle_request(req_bad_utf8, &cfg, &limiter).await.unwrap()).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(cache, "no-store");
        assert_eq!(body["code"], "forbidden");

        let mut req_dup = build_request("POST", valid_body(), &[]);
        req_dup.headers_mut().append(
            "origin",
            http::HeaderValue::from_static("https://asish-engineering-world.vercel.app"),
        );
        req_dup.headers_mut().append(
            "origin",
            http::HeaderValue::from_static("https://evil.example"),
        );
        let (status, cache, body) =
            read_response_json(handle_request(req_dup, &cfg, &limiter).await.unwrap()).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(cache, "no-store");
        assert_eq!(body["code"], "forbidden");

        // Oversized bodies must not mask 405, 403, or 429 preflight rejections.
        let req_get_huge = build_request("GET", oversized.clone(), &[]);
        let (status, _, _) =
            read_response_json(handle_request(req_get_huge, &cfg, &limiter).await.unwrap()).await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);

        let req_cross_huge = build_request(
            "POST",
            oversized.clone(),
            &[("origin", "https://evil.example")],
        );
        let (status, _, _) = read_response_json(
            handle_request(req_cross_huge, &cfg, &limiter)
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);

        for _ in 0..3 {
            let req = build_request("POST", valid_body(), &[("x-forwarded-for", "7.7.7.7")]);
            let (status, _, _) =
                read_response_json(handle_request(req, &cfg, &limiter).await.unwrap()).await;
            assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        }
        let req_rl_huge = build_request("POST", oversized, &[("x-forwarded-for", "7.7.7.7")]);
        let (status, _, body) =
            read_response_json(handle_request(req_rl_huge, &cfg, &limiter).await.unwrap()).await;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(body["code"], "rate_limited");
    }

    struct FailingBody;

    impl http_body::Body for FailingBody {
        type Data = bytes::Bytes;
        type Error = std::io::Error;

        fn poll_frame(
            self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
        ) -> std::task::Poll<Option<Result<http_body::Frame<Self::Data>, Self::Error>>> {
            std::task::Poll::Ready(Some(Err(std::io::Error::other("simulated stream reset"))))
        }
    }

    #[tokio::test]
    async fn handler_maps_non_length_stream_errors_to_400() {
        let limiter = Mutex::new(ContactRateLimiter::new());
        let cfg = base_config(None, None);
        let req = HttpRequest::builder()
            .method("POST")
            .uri("https://asish-engineering-world.vercel.app/api/contact")
            .header("host", "asish-engineering-world.vercel.app")
            .header("x-forwarded-for", "4.4.4.4")
            .body(FailingBody)
            .unwrap();
        let (status, cache, body) =
            read_response_json(handle_request(req, &cfg, &limiter).await.unwrap()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(cache, "no-store");
        assert_eq!(body["code"], "invalid");
    }

    async fn spawn_mock_resend(
        response_status: u16,
        response_body: &'static str,
    ) -> (String, tokio::task::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buf = vec![0u8; 8192];
            let n = socket.read(&mut buf).await.unwrap();
            let raw_req = String::from_utf8_lossy(&buf[..n]).to_string();
            let reply = format!(
                "HTTP/1.1 {response_status} OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{response_body}",
                response_body.len()
            );
            socket.write_all(reply.as_bytes()).await.unwrap();
            raw_req
        });
        (format!("http://{addr}/emails"), handle)
    }

    #[tokio::test]
    async fn handler_dispatches_to_resend_and_handles_200_and_502_paths() {
        let (ok_url, ok_server) = spawn_mock_resend(200, r#"{"id":"email_mock_1"}"#).await;
        let limiter = Mutex::new(ContactRateLimiter::new());
        let ok_cfg = base_config(Some("re_mock_secret"), Some(ok_url));
        let req = build_request("POST", valid_body(), &[("x-forwarded-for", "1.1.1.1")]);
        let (status, cache, body) =
            read_response_json(handle_request(req, &ok_cfg, &limiter).await.unwrap()).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(cache, "no-store");
        assert_eq!(body, json!({ "ok": true, "id": "email_mock_1" }));
        let captured = ok_server.await.unwrap();
        assert!(captured.starts_with("POST /emails HTTP/1.1"));
        assert!(
            captured
                .to_ascii_lowercase()
                .contains("authorization: bearer re_mock_secret")
        );

        let (err_url, _err_server) = spawn_mock_resend(500, r#"{"message":"boom"}"#).await;
        let err_cfg = base_config(Some("re_mock_secret"), Some(err_url));
        let req = build_request("POST", valid_body(), &[("x-forwarded-for", "2.2.2.2")]);
        let (status, cache, body) =
            read_response_json(handle_request(req, &err_cfg, &limiter).await.unwrap()).await;
        assert_eq!(status, StatusCode::BAD_GATEWAY);
        assert_eq!(cache, "no-store");
        assert_eq!(body["code"], "send_failed");
        assert!(
            body["fallback"]
                .as_str()
                .unwrap()
                .starts_with(&format!("mailto:{}?", SITE_IDENTITY_DATA.social.email))
        );
    }
}
