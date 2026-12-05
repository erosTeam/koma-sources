// Read-only forum adapter. JM's page total counts roots, not their replies.
use super::{number_id, req_id, Context, E, R};
use alloc::{
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec::Vec,
};
use koma_source_sdk::source_protocol as protocol;
use koma_source_sdk::{comments, host};
use serde_json::{json, Value};

const THREADS: &[u8] = b"source_comment_replies_v1";
const MAX_DEPTH: usize = 8;
const MAX_ROWS: usize = 500;

fn text(raw: &str) -> R<String> {
    let document = host::html_parse(raw.as_bytes()).map_err(|_| E::from("parse_error"))?;
    let mut buffer = alloc::vec![0; 64 * 1024];
    let result = host::html_text(document, &mut buffer);
    let _ = host::html_close(document);
    let length = result.map_err(|_| E::from("parse_error"))?;
    if length >= buffer.len() {
        return Err("capacity_exceeded".into());
    }
    buffer.truncate(length);
    String::from_utf8(buffer)
        .map(|s| s.trim().to_string())
        .map_err(|_| "parse_error".into())
}
fn unsigned(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str()?.parse().ok())
}
fn author(row: &Value) -> &str {
    row["nickname"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| row["username"].as_str())
        .unwrap_or("")
}

fn parse_item(row: &Value, id: String, parent: Option<&str>) -> R<Value> {
    let author = author(row);
    let mut content = text(
        row["content"]
            .as_str()
            .ok_or_else(|| E::from("parse_error"))?,
    )?;
    if let Some(name) = parent {
        content = format!("回复 {}：{}", name, content);
    }
    if row["is_spoiler"] == true
        || matches!(row["is_spoiler"].as_str(), Some("1" | "2" | "true"))
        || unsigned(&row["is_spoiler"]).is_some_and(|n| n > 0)
        || row["spoiler"].as_str() == Some("2")
        || row["spoiler"].as_u64() == Some(2)
    {
        content = format!("【剧透】{}", content);
    }
    let mut item = json!({"id":id,"author":author,"content":content});
    if let Some(stamp) = unsigned(&row["addtime"]).filter(|v| *v > 0) {
        let millis = if stamp < 1_000_000_000_000 {
            stamp.checked_mul(1000)
        } else {
            Some(stamp)
        };
        let mut iso = [0; 20];
        if let Some(length) =
            millis.and_then(|v| comments::utc_iso_millis(v.to_string().as_bytes(), &mut iso))
        {
            item["createdAt"] =
                json!(core::str::from_utf8(&iso[..length]).map_err(|_| E::from("parse_error"))?);
        }
    } else if let Some(date) = row["addtime"].as_str().filter(|s| !s.is_empty()) {
        item["createdAt"] = json!(date);
    }
    Ok(item)
}

fn children(row: &Value) -> R<&[Value]> {
    match row.get("replys") {
        None | Some(Value::Null) => Ok(&[]),
        Some(Value::Array(replies)) => Ok(replies),
        _ => Err("parse_error".into()),
    }
}

fn walk_thread<'a>(
    row: &'a Value,
    parent: Option<&'a str>,
    depth: usize,
    seen: &mut BTreeSet<String>,
    visit: &mut impl FnMut(&'a Value, String, Option<&'a str>) -> R<()>,
) -> R<()> {
    if host::check_cancel() {
        return Err("cancelled".into());
    }
    if depth > MAX_DEPTH || seen.len() >= MAX_ROWS {
        return Err("capacity_exceeded".into());
    }
    let id = number_id(&row["CID"])?;
    if !seen.insert(id.clone()) {
        return Ok(());
    }
    visit(row, id, parent)?;
    for child in children(row)? {
        walk_thread(child, Some(author(row)), depth + 1, seen, visit)?;
    }
    Ok(())
}

fn page_number(raw: Option<&[u8]>) -> R<usize> {
    let page = comments::position(raw).map_err(E::from)?.unwrap_or(1);
    if page == 0 || page > i32::MAX as usize {
        return Err("invalid_request".into());
    }
    Ok(page)
}

fn thread_location<'a>(aid: &str, parent: &'a [u8]) -> R<(usize, &'a str)> {
    let parent = core::str::from_utf8(parent).map_err(|_| E::from("invalid_request"))?;
    let (work, location) = parent
        .split_once(':')
        .ok_or_else(|| E::from("invalid_request"))?;
    let (page, cid) = location
        .split_once(':')
        .ok_or_else(|| E::from("invalid_request"))?;
    if work != aid || cid.is_empty() || cid.len() > 20 || !cid.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid_request".into());
    }
    Ok((page_number(Some(page.as_bytes()))?, cid))
}

fn replies(rows: &[Value], cid: &str) -> R<Value> {
    // The provider embeds replies only in its root page. Use the page as a
    // locator, then verify the stable CID before quoting any reply.
    let root = rows
        .iter()
        .find(|row| number_id(&row["CID"]).is_ok_and(|id| id == cid))
        .ok_or_else(|| E {
            code: "not_found",
            message: "这条评论的位置已更新，请重新打开评论列表。".into(),
        })?;
    let mut seen = BTreeSet::from([cid.to_string()]);
    let mut items = Vec::new();
    for row in children(root)? {
        walk_thread(row, None, 1, &mut seen, &mut |row, id, parent| {
            items.push(parse_item(row, id, parent)?);
            Ok(())
        })?;
    }
    Ok(json!({"items":items}))
}

pub(super) fn get(r: &[u8], input: &Value) -> R<Value> {
    let request = comments::request(r).map_err(E::from)?;
    if request.chapter_id.is_some() {
        return Err("unsupported_operation".into());
    }
    let aid = req_id(input, "mangaId", "jmcomic:")?;
    let args = protocol::direct(r, b"args")
        .map_err(E::from)?
        .ok_or_else(|| E::from("invalid_request"))?;
    let threaded = protocol::feature(r, THREADS);
    let parent = protocol::raw_string(args, b"parentCommentId").map_err(E::from)?;
    let (page, cid) = match parent {
        Some(_) if !threaded => return Err("host_feature_required".into()),
        Some(_) if request.cursor.is_some() => return Err("invalid_request".into()),
        Some(parent) => {
            let (page, cid) = thread_location(&aid, parent)?;
            (page, Some(cid))
        }
        None => (page_number(request.cursor)?, None),
    };
    if host::check_cancel() {
        return Err("cancelled".into());
    }
    let context = Context::new(r, input)?;
    let response = context.api(
        "forum",
        &[
            ("mode", "all".to_string()),
            ("aid", aid.clone()),
            ("page", page.to_string()),
        ],
    )?;
    if host::check_cancel() {
        return Err("cancelled".into());
    }
    let rows = response["list"]
        .as_array()
        .ok_or_else(|| E::from("parse_error"))?;
    if let Some(cid) = cid {
        return replies(rows, cid);
    }

    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for row in rows {
        if !threaded {
            walk_thread(row, None, 0, &mut seen, &mut |row, id, parent| {
                items.push(parse_item(row, id, parent)?);
                Ok(())
            })?;
            continue;
        }
        let cid = number_id(&row["CID"])?;
        if !seen.insert(cid.clone()) {
            continue;
        }
        let mut thread_ids = BTreeSet::new();
        walk_thread(row, None, 0, &mut thread_ids, &mut |_, _, _| Ok(()))?;
        let id = format!("{aid}:{page}:{cid}");
        let mut item = parse_item(row, id, None)?;
        item["replyCount"] = json!(thread_ids.len() - 1);
        items.push(item);
    }
    let has_more = !rows.is_empty()
        && match response.get("total") {
            Some(Value::Null) | None => rows.len() == 10,
            Some(total) => {
                (page as u64)
                    .checked_mul(10)
                    .ok_or_else(|| E::from("parse_error"))?
                    < unsigned(total).ok_or_else(|| E::from("parse_error"))?
            }
        };
    let mut result = json!({"items":items});
    if has_more {
        result["nextCursor"] = json!(page
            .checked_add(1)
            .ok_or_else(|| E::from("capacity_exceeded"))?
            .to_string());
    }
    Ok(result)
}
pub(super) fn run(r: &[u8]) -> u32 {
    super::run("get_comments", r)
}
