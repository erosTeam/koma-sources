use super::{api, chapter_owner, positive, Node, Result, Value, BASE};
use alloc::{format, vec::Vec};
use koma_source_sdk::{
    comments,
    source_protocol::{direct, feature, raw_string},
};
use serde_json::json;

pub(super) fn load(request: &[u8], args: &Value) -> Result<Value> {
    // Preserve the original validation order: the reply fields precede cursor
    // validation, while the shared parser remains the authority for the request.
    if !feature(request, b"source_comments_v1") {
        return Err("host_feature_required");
    }
    let request_args = direct(request, b"args")?.ok_or("invalid_request")?;
    raw_string(request_args, b"mangaId")?
        .filter(|id| !id.is_empty())
        .ok_or("invalid_request")?;
    let chapter_id = raw_string(request_args, b"chapterId")?;
    match (raw_string(request_args, b"scope")?, chapter_id) {
        (Some(b"manga"), None) => {}
        (Some(b"chapter"), Some(id)) if !id.is_empty() => {}
        _ => return Err("invalid_request"),
    }
    // Reply negotiation is Tapas-specific; other sources retain their contract.
    let replies_available = feature(request, b"source_comment_replies_v1");
    let parent_comment_id = raw_string(request_args, b"parentCommentId")?;
    if let Some(parent) = parent_comment_id {
        if !replies_available {
            return Err("host_feature_required");
        }
        if parent.is_empty() {
            return Err("invalid_request");
        }
    }
    let query = comments::request(request)?;
    let (_, episode) = chapter_owner(args)?;
    let parent = parent_comment_id
        .map(|raw| positive(core::str::from_utf8(raw).map_err(|_| "invalid_request")?))
        .transpose()?;

    // Root cursors retain the legacy page:since shape. Thread cursors bind
    // the site's separate page and since to the exact episode and comment.
    let prefix = parent.map(|id| format!("reply:{episode}:{id}:"));
    let (page, since) = match query.cursor {
        None => (1, 0),
        Some(raw) => {
            let cursor = core::str::from_utf8(raw).map_err(|_| "invalid_request")?;
            let cursor = cursor
                .strip_prefix(prefix.as_deref().unwrap_or(""))
                .ok_or("invalid_request")?;
            let (page, since) = cursor.split_once(':').ok_or("invalid_request")?;
            (positive(page)?, positive(since)?)
        }
    };

    let api_url = match parent {
        Some(id) if query.cursor.is_some() => {
            format!("{BASE}/comment/{episode}/{id}/replies?page={page}&since={since}")
        }
        Some(id) => format!("{BASE}/comment/{episode}/{id}/replies"),
        None => {
            format!("{BASE}/comment/{episode}?page={page}&sort=NEWEST&since={since}&init_load=0")
        }
    };
    let response = api(&api_url)?;
    match response["code"].as_u64() {
        Some(200) => {}
        Some(401) => return Err("auth_required"),
        Some(403) => return Err("forbidden"),
        Some(404) => return Err("not_found"),
        _ => return Err("parse_error"),
    }
    let data = &response["data"];
    let html = data["html"].as_str().ok_or("parse_error")?;
    let pagination = &data["pagination"];
    let mut items = Vec::new();
    if !html.trim().is_empty() {
        let document = Node::parse(html.as_bytes())?;
        let (row_selector, body_selector) = if parent.is_some() {
            (
                ".js-comment-reply[id^='comment-row-']",
                ".reply__body > .js-comment-body",
            )
        } else {
            (
                ".js-comment-parent-row[id^='comment-row-']",
                ".body__row > .js-comment-body",
            )
        };
        let rows = document.all(row_selector)?;
        if parent.is_some() && rows.is_empty() {
            return Err("parse_error");
        }
        for row in rows {
            let attr = row.attr("id")?.ok_or("parse_error")?;
            let id = attr.strip_prefix("comment-row-").ok_or("parse_error")?;
            positive(id).map_err(|_| "parse_error")?;
            let Some(body) = row.one(body_selector) else {
                continue;
            };
            let content = body.whole()?;
            let author = row.require(".body__writer .writer__name")?.text()?;
            let mut item = json!({"id":id,"author":author,"content":content.trim()});
            if let Some(date) = row.one(".body__writer .writer__date") {
                item["createdAt"] = json!(date.text()?);
            }
            if replies_available && parent.is_none() {
                // A missing or invalid optional count should not hide the root.
                let count = row
                    .one(".js-toggle-reply-btn[data-reply-cnt]")
                    .and_then(|toggle| toggle.attr("data-reply-cnt").ok().flatten())
                    .and_then(|count| count.parse::<u32>().ok());
                if let Some(count) = count {
                    item["replyCount"] = json!(count);
                }
            }
            items.push(item);
        }
    }
    let more = pagination["has_next"].as_bool().ok_or("parse_error")?;
    if more && items.is_empty() && parent.is_some() {
        return Err("parse_error");
    }
    let mut result = json!({"items":items});
    if more && !items.is_empty() {
        let next = pagination["page"]
            .as_u64()
            .filter(|n| *n > page)
            .ok_or("parse_error")?;
        let since = pagination["since"]
            .as_u64()
            .filter(|n| *n > 0)
            .ok_or("parse_error")?;
        result["nextCursor"] = json!(format!("{}{next}:{since}", prefix.as_deref().unwrap_or("")));
    }
    Ok(result)
}
