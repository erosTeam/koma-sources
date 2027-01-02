//! Isolated source_setting_actions_v1 handlers.
//!
//! Setting actions run with HTTP, private session and log bridges disabled.
//! Only the Host-fetched public response classification is implemented here;
//! credentials, tokens and live sessions are never read or changed.
use super::{E, R, SOURCE_INFO};
use koma_source_sdk::source_protocol as protocol;
use serde_json::{json, Value};

fn invalid() -> E {
    "invalid_request".into()
}

fn text_arg<'a>(args: &'a Value, key: &str) -> R<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(invalid)
}

fn classify_web(body: &str) -> &'static str {
    let lower = body.to_ascii_lowercase();
    if [
        "cf-browser-verification",
        "challenge-platform",
        "cf-chl-",
        "just a moment",
        "attention required! | cloudflare",
        "verify you are human",
        "__cf_chl",
        "cf-turnstile",
        "please enable cookies",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
    {
        return "challenge";
    }
    if [
        "too many requests",
        "rate limit",
        "請求過於頻繁",
        "请求过于频繁",
        "訪問過於頻繁",
        "访问过于频繁",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
    {
        return "rate_limited";
    }
    if body.contains("PicaWeb") || body.contains("哔咔漫画网页版") {
        "available"
    } else if lower.contains("type=\"password\"") {
        "login_required"
    } else {
        "failed"
    }
}

fn probe(args: &Value, action_id: &str) -> R<Value> {
    if text_arg(args, "candidateId")? != "picaweb" {
        return Err(invalid());
    }
    let status = args
        .get("httpStatus")
        .and_then(Value::as_u64)
        .ok_or_else(invalid)?;
    let result = match status {
        200 => classify_web(text_arg(args, "httpBody")?),
        401 => "login_required",
        403 => "challenge",
        429 => "rate_limited",
        408 | 504 => "timeout",
        _ => "failed",
    };
    Ok(json!({"id":action_id,"kind":"probe_candidates","status":result}))
}

fn maintenance(args: &Value, action_id: &str) -> R<Value> {
    if text_arg(args, "operation")? != "open_web" {
        return Err(invalid());
    }
    Ok(json!({"id":action_id,"kind":"maintenance_action","operation":"open_web"}))
}

pub fn dispatch(r: &[u8]) -> R<Value> {
    if !protocol::feature(r, b"source_settings_v2")
        || !protocol::feature(r, b"source_setting_actions_v1")
    {
        return Err("host_feature_required".into());
    }
    protocol::request(r).map_err(E::from)?;
    let v: Value = serde_json::from_slice(r).map_err(|_| invalid())?;
    if v["type"] != "request"
        || v["version"] != 1
        || v["operation"] != "run_setting_action"
        || v["sourceId"] != SOURCE_INFO.id
        || v["settings"].as_object().is_none_or(|settings| !settings.is_empty())
    {
        return Err(invalid());
    }
    let args = v.get("args").ok_or_else(invalid)?;
    if args["version"] != 1
        || !args["timeoutMs"].is_number()
        || !args["draft"].is_object()
        || !args["kind"].is_string()
    {
        return Err(invalid());
    }
    let id = text_arg(args, "id")?;
    let kind = text_arg(args, "kind")?;
    match (id, kind) {
        ("probe_web", "probe_candidates") => probe(args, id),
        ("open_web", "maintenance_action") => maintenance(args, id),
        _ => Err(invalid()),
    }
}

#[cfg(test)]
mod tests {
    use super::classify_web;

    #[test]
    fn classifies_picaweb_success_and_challenges() {
        assert_eq!(classify_web("<title>PicaWeb - 哔咔漫画网页版</title>"), "available");
        assert_eq!(classify_web("<title>Just a moment...</title>cf-chl-"), "challenge");
        assert_eq!(classify_web("请求过于频繁"), "rate_limited");
        assert_eq!(classify_web("<input type=\"password\">"), "login_required");
        assert_eq!(classify_web("unexpected"), "failed");
    }
}
