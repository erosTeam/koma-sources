use alloc::{
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec::Vec,
};
use koma_source_sdk::{
    comments,
    source_protocol::{direct, feature, raw_string},
};
use serde_json::{json, Value};

use super::{api, member_session, port, Result, API};

const PAGE_SIZE: usize = 20;

fn positive(raw: &[u8]) -> Result<u64> {
    let text = core::str::from_utf8(raw).map_err(|_| "invalid_request")?;
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("invalid_request");
    }
    text.parse::<u64>()
        .ok()
        .filter(|value| *value > 0)
        .ok_or("invalid_request")
}

// A cursor or parent belongs to exactly one list; reject mismatches before I/O.
fn parts(raw: &[u8], kind: &str, expected: &[u64], min_last: u64) -> Result<u64> {
    let text = core::str::from_utf8(raw).map_err(|_| "invalid_request")?;
    let mut pieces = text.split(':');
    if pieces.next() != Some(kind) {
        return Err("invalid_request");
    }
    for id in expected {
        if positive(pieces.next().ok_or("invalid_request")?.as_bytes())? != *id {
            return Err("invalid_request");
        }
    }
    let last = positive(pieces.next().ok_or("invalid_request")?.as_bytes())?;
    if last < min_last || pieces.next().is_some() {
        return Err("invalid_request");
    }
    Ok(last)
}

fn page(cursor: Option<&[u8]>, kind: &str, ids: &[u64]) -> Result<u64> {
    cursor.map(|raw| parts(raw, kind, ids, 2)).unwrap_or(Ok(1))
}

fn item(row: &Value, id: String) -> Value {
    let content = row["content"].as_str().unwrap_or("").trim();
    if row["status"].as_i64().is_some_and(|status| status != 0) && content.is_empty() {
        return json!({"id": id, "author": "", "content": "", "deleted": true});
    }
    let author = ["nickname", "name"]
        .into_iter()
        .filter_map(|key| row["member"][key].as_str())
        .map(str::trim)
        .find(|name| !name.is_empty())
        .unwrap_or("匿名");
    let mut result = json!({"id": id, "author": author, "content": content});
    if let Some(created) = row["created_at"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        result["createdAt"] = json!(created);
    }
    result
}

fn replies(rows: &[Value]) -> Result<Vec<Value>> {
    let mut seen = BTreeSet::new();
    let mut items = Vec::new();
    for row in rows {
        let id = row["id"].as_u64().ok_or("parse_error")?;
        if seen.insert(id) {
            items.push(item(row, id.to_string()));
        }
    }
    Ok(items)
}

fn load(input: &[u8]) -> Result<Value> {
    let request = comments::request(input)?;
    let args = direct(input, b"args")?.ok_or("invalid_request")?;
    let parent = raw_string(args, b"parentCommentId")?;
    let threaded = feature(input, b"source_comment_replies_v1");
    if parent.is_some() && !threaded {
        return Err("host_feature_required");
    }
    let manga_id = positive(request.manga_id)?;
    let chapter_id = request.chapter_id.map(positive).transpose()?;

    let (url, page_number, parent_id, cursor_prefix) = match (chapter_id, parent) {
        (None, None) => {
            let page = page(request.cursor, "m", &[manga_id])?;
            (
                format!("{API}/book/{manga_id}/reply?page={page}&rows_per_page={PAGE_SIZE}"),
                page,
                None,
                format!("m:{manga_id}"),
            )
        }
        (None, Some(raw)) => {
            if request.cursor.is_some() {
                return Err("invalid_request");
            }
            let text = core::str::from_utf8(raw).map_err(|_| "invalid_request")?;
            let mut pieces = text.split(':');
            if pieces.next() != Some("m")
                || positive(pieces.next().ok_or("invalid_request")?.as_bytes())? != manga_id
            {
                return Err("invalid_request");
            }
            let page = positive(pieces.next().ok_or("invalid_request")?.as_bytes())?;
            let id = positive(pieces.next().ok_or("invalid_request")?.as_bytes())?;
            if pieces.next().is_some() {
                return Err("invalid_request");
            }
            (
                format!("{API}/book/{manga_id}/reply?page={page}&rows_per_page={PAGE_SIZE}"),
                page,
                Some(id),
                String::new(),
            )
        }
        (Some(chapter), None) => {
            let page = page(request.cursor, "c", &[manga_id, chapter])?;
            (
                format!(
                    "{API}/book/chapter/{chapter}/comment?page={page}&rows_per_page={PAGE_SIZE}"
                ),
                page,
                None,
                format!("c:{manga_id}:{chapter}"),
            )
        }
        (Some(chapter), Some(raw)) => {
            let id = parts(raw, "c", &[manga_id, chapter], 1)?;
            let page = page(request.cursor, "r", &[manga_id, chapter, id])?;
            (
                format!(
                    "{API}/book/chapter/comment/{id}/reply?page={page}&rows_per_page={PAGE_SIZE}"
                ),
                page,
                Some(id),
                format!("r:{manga_id}:{chapter}:{id}"),
            )
        }
    };

    let member = member_session(input, false)?;
    let data = api(&url, member.as_ref())?;
    let rows = data["data"].as_array().ok_or("parse_error")?;
    if chapter_id.is_none() && parent_id.is_some() {
        // Book replies are embedded; the root can move between pages over time.
        let items = match rows.iter().find(|row| row["id"].as_u64() == parent_id) {
            Some(row) => match row["replies"].as_array() {
                Some(rows) => replies(rows)?,
                None => Vec::new(),
            },
            None => Vec::new(),
        };
        return Ok(json!({"items": items}));
    }
    let total = data["total"].as_u64().ok_or("parse_error")?;
    let items = if parent_id.is_some() {
        replies(rows)?
    } else {
        let mut seen = BTreeSet::new();
        let mut items = Vec::new();
        for row in rows {
            let row_id = row["id"]
                .as_u64()
                .filter(|id| *id > 0)
                .ok_or("parse_error")?;
            if !seen.insert(row_id) {
                continue;
            }
            let id = if threaded {
                match chapter_id {
                    Some(chapter) => format!("c:{manga_id}:{chapter}:{row_id}"),
                    None => format!("m:{manga_id}:{page_number}:{row_id}"),
                }
            } else {
                row_id.to_string()
            };
            let mut mapped = item(row, id);
            if threaded {
                // A book's reported reply_count can exceed its readable embedded replies.
                let count = match chapter_id {
                    Some(_) => row["reply_count"].as_u64().unwrap_or(0),
                    None => row["replies"]
                        .as_array()
                        .map(|rows| rows.len() as u64)
                        .unwrap_or(0),
                };
                mapped["replyCount"] = json!(count);
            }
            items.push(mapped);
        }
        items
    };
    let has_next = total > page_number.saturating_mul(PAGE_SIZE as u64) && !items.is_empty();
    let mut output = json!({"items": items});
    if has_next {
        output["nextCursor"] = json!(format!("{cursor_prefix}:{}", page_number + 1));
    }
    Ok(output)
}

pub(super) fn run(request: &[u8]) -> u32 {
    port::write_result(comments::OPERATION, load(request))
}
