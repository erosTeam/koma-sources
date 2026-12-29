use alloc::string::{String, ToString};
use koma_source_sdk::{host, runtime::Context, source_protocol};
use serde_json::json;
use url::Url;

use super::{body_buf, http_out, port, response_buffer, Node};

pub(super) const CHALLENGE_CAUSE: &[u8] = b"source_http_challenge_cause_v1";
pub(super) const DOCUMENT_HANDOFF: &[u8] = b"source_web_document_handoff_v1";

pub(super) enum OperationError {
    Code(&'static str),
    Challenge(String),
}

impl From<&'static str> for OperationError {
    fn from(code: &'static str) -> Self {
        Self::Code(code)
    }
}

pub(super) type OperationResult<T> = Result<T, OperationError>;

impl OperationError {
    pub(super) fn write(self, operation: &str) -> u32 {
        match self {
            Self::Code(code) => port::write_failure(operation, code),
            Self::Challenge(id) => response_buffer().write_challenge(
                operation,
                "请在网页中完成原站验证。",
                id.as_bytes(),
            ),
        }
    }
}

pub(super) fn get(url: &Url, request: &[u8]) -> OperationResult<Node> {
    let context = Context::from_request(request);
    let doc = if context.supports(CHALLENGE_CAUSE) {
        negotiated_get(url, &context)?
    } else {
        Node::parse(&port::get(url.as_str())?)?
    };
    if doc.one("body.logged-in").is_none() {
        return Err(if has_login_form(&doc) {
            "auth_required"
        } else {
            "parse_error"
        }
        .into());
    }
    Ok(doc)
}

fn negotiated_get(url: &Url, context: &Context<'_>) -> OperationResult<Node> {
    if context.cancelled() {
        return Err("cancelled".into());
    }
    // Preserve the GET used by the native and legacy bridge lanes. The host can
    // offer its visible document only to a retry of this exact request.
    let want_id = if context.supports(DOCUMENT_HANDOFF) {
        json!("document")
    } else {
        json!(true)
    };
    let envelope = json!({
        "version":1, "method":"GET", "url":url.as_str(),
        "headers":{"Accept":"text/html,application/json"},
        "responseKind":"bodyText", "timeoutMs":15000,
        "wantChallengeRequestId":want_id,
    });
    let bytes = serde_json::to_vec(&envelope).map_err(|_| "internal_error")?;
    let output = http_out();
    let len = host::http_request(&bytes, output).map_err(|_| "network_error")?;
    let response = &output[..len];
    let body = body_buf();
    match source_protocol::body(response, body) {
        Ok(size) => Ok(Node::parse(core::str::from_utf8(&body[..size]).map_err(|_| "parse_error")?)?),
        Err(code) => Err(classify_failure(response, body, code)),
    }
}

fn classify_failure(response: &[u8], body: &mut [u8], code: &'static str) -> OperationError {
    let status = source_protocol::direct(response, b"status").ok().flatten();
    if !matches!(status, Some(b"401" | b"403" | b"503")) {
        return code.into();
    }
    let doc = source_protocol::text(response, b"bodyText", body)
        .ok()
        .flatten()
        .and_then(|html| core::str::from_utf8(html).ok())
        .and_then(|html| Node::parse(html).ok());
    if code == "challenge_required" || doc.as_ref().is_some_and(is_verification_page) {
        // Never infer a causal ID from HTML or reuse an ID from another GET.
        let id = source_protocol::raw_string(response, b"challengeRequestId")
            .ok()
            .flatten()
            .and_then(|id| core::str::from_utf8(id).ok())
            .unwrap_or_default();
        return OperationError::Challenge(id.to_string());
    }
    if doc.as_ref().is_some_and(|doc| doc.one("body.logged-in").is_none() && has_login_form(doc)) {
        return "auth_required".into();
    }
    code.into()
}

fn is_verification_page(doc: &Node) -> bool {
    doc.one("body[data-mw-kind='challenge']").is_some()
        || (doc.one("script[src*='/challenge-platform/']").is_some()
            && doc.one("title").is_some_and(|title| {
                title.text().is_ok_and(|text| text.starts_with("请完成验证"))
            }))
}

fn has_login_form(doc: &Node) -> bool {
    doc.one("#form-login, #mkjp-auth-login-title").is_some()
}
