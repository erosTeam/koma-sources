use super::{identity, port, Result, MOBILE};
use alloc::{collections::BTreeSet, format, vec::Vec};
use koma_source_sdk::{
    comments,
    source_protocol::{direct, feature, raw_string, text},
};
use serde_json::{json, Value};
use url::Url;

const REPLIES: &[u8] = b"source_comment_replies_v1";
const PAGE_SIZE: &str = "20";

pub(super) fn load(request: &[u8]) -> Result<Value> {
    let query = comments::request(request)?;
    let manga = core::str::from_utf8(query.manga_id).map_err(|_| "invalid_request")?;
    let chapter = query.chapter_id.ok_or("unsupported_operation")?;
    let chapter = core::str::from_utf8(chapter).map_err(|_| "invalid_request")?;
    let (kind, title, episode) = identity(chapter, true)?;
    let (manga_kind, manga_title, _) = identity(manga, false)?;
    if (kind, title) != (manga_kind, manga_title) {
        return Err("invalid_request");
    }
    let episode = episode.ok_or("invalid_request")?;
    // The Korean reader uses WCC, with the same challenge ticket for both
    // Challenge categories. These requests follow its anonymous read paths.
    let (ticket, page_id) = if kind == "webtoon" {
        ("comic_webtoon", format!("webtoon_{title}_{episode}"))
    } else {
        ("comic_challenge", format!("challenge_{title}_{episode}"))
    };

    let args = direct(request, b"args")?.ok_or("invalid_request")?;
    let parent_id = raw_string(args, b"parentCommentId")?;
    let replies_available = feature(request, REPLIES);
    let parent_id = match parent_id {
        Some(_) if !replies_available => return Err("host_feature_required"),
        Some(id) => {
            let id = core::str::from_utf8(id).map_err(|_| "invalid_request")?;
            if !root_id(id, ticket, &page_id) {
                return Err("invalid_request");
            }
            Some(id)
        }
        None => None,
    };
    // Keep NAVER's cursor opaque while binding it to the exact chapter and
    // root or reply list. Passing a cursor from another list fails before I/O.
    let cursor_prefix = format!("{page_id}|{}|", parent_id.unwrap_or_default());
    let mut cursor_buffer = [0; 768];
    let cursor = text(args, b"cursor", &mut cursor_buffer)?
        .map(|cursor| {
            core::str::from_utf8(cursor)
                .ok()
                .and_then(|cursor| cursor.strip_prefix(&cursor_prefix))
                .filter(|cursor| cursor_token(cursor))
                .ok_or("invalid_request")
        })
        .transpose()?;

    let mut url =
        Url::parse(&format!("{MOBILE}/comment/api/community/v2/")).map_err(|_| "internal_error")?;
    {
        let mut path = url.path_segments_mut().map_err(|_| "internal_error")?;
        path.pop_if_empty();
        match parent_id {
            Some(parent) => {
                path.extend(["post", parent, "child-posts"]);
            }
            None => {
                path.push("posts");
            }
        }
    }
    {
        let mut params = url.query_pairs_mut();
        match parent_id {
            Some(_) => {
                params.append_pair("sort", "oldest");
            }
            None => {
                params.append_pair("pageId", &page_id);
                params.append_pair("pinRepresentation", "distinct");
            }
        }
        params
            .append_pair("displayBlindCommentAsService", "false")
            .append_pair("prevSize", "0")
            .append_pair("nextSize", PAGE_SIZE);
        if let Some(cursor) = cursor {
            params.append_pair("cursor", cursor);
        }
    }
    let referer = format!("{MOBILE}/{kind}/detail?titleId={title}&no={episode}");
    let body = port::request(
        url.as_str(),
        "GET",
        json!({"Accept":"application/json","Service-Ticket-Id":ticket,"Referer":referer}),
        None,
    )?;
    let response: Value = serde_json::from_str(&body).map_err(|_| "parse_error")?;
    if response["status"] != "success" {
        return Err("parse_error");
    }
    let result = &response["result"];
    let posts = result["posts"].as_array().ok_or("parse_error")?;
    let pagination = result["pagination"].as_object().ok_or("parse_error")?;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    // Initial roots include the site's pinned and best posts. NAVER may repeat
    // them in the ordinary feed, so preserve their first occurrence and order.
    let featured = ["pins", "tops"]
        .into_iter()
        .filter(|_| parent_id.is_none() && cursor.is_none())
        .filter_map(|key| result[key].as_array())
        .flatten();
    for row in featured.chain(posts) {
        let id = row["id"].as_str().ok_or("parse_error")?;
        if row["serviceTicketId"] != ticket
            || row["pageId"] != page_id
            || !match parent_id {
                Some(parent) => {
                    row["parentId"] == parent && row["rootId"] == parent && id != parent
                }
                None => {
                    row["parentId"].is_null()
                        && row["rootId"] == id
                        && root_id(id, ticket, &page_id)
                }
            }
        {
            return Err("parse_error");
        }
        if row["status"] != "SERVICE" || !seen.insert(id) {
            continue;
        }
        let content = row["body"].as_str().ok_or("parse_error")?;
        let author = row["createdBy"]["name"].as_str().unwrap_or_default();
        let mut item = json!({"id":id,"author":author,"content":content});
        if let Some(stamp) = row["createdAt"].as_u64() {
            let mut iso = [0; 20];
            if let Some(len) = comments::utc_iso_millis(format!("{stamp}").as_bytes(), &mut iso) {
                item["createdAt"] =
                    json!(core::str::from_utf8(&iso[..len]).map_err(|_| "parse_error")?);
            }
        }
        if replies_available && parent_id.is_none() {
            if let Some(count) = row["activeChildPostCount"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
            {
                item["replyCount"] = json!(count);
            }
        }
        items.push(item);
    }

    let mut page = json!({"items":items});
    match pagination.get("next") {
        None | Some(Value::Null) => {}
        Some(Value::String(next))
            if cursor_token(next) && Some(next.as_str()) != cursor && !items.is_empty() =>
        {
            page["nextCursor"] = json!(format!("{cursor_prefix}{next}"));
        }
        _ => return Err("parse_error"),
    }
    Ok(page)
}

fn cursor_token(value: &str) -> bool {
    !value.is_empty() && value.len() <= 512 && !value.chars().any(char::is_control)
}

fn root_id(id: &str, ticket: &str, page_id: &str) -> bool {
    let Some((shard, key)) = id
        .strip_prefix("KW-")
        .and_then(|id| id.strip_prefix(ticket))
        .and_then(|id| id.strip_prefix(':'))
        .and_then(|id| id.split_once('-'))
    else {
        return false;
    };
    id.len() <= 128
        && !shard.is_empty()
        && shard.bytes().all(|c| c.is_ascii_digit())
        && key
            .strip_prefix(page_id)
            .and_then(|key| key.strip_prefix('-'))
            .is_some_and(|key| !key.is_empty() && key.bytes().all(|c| c.is_ascii_alphanumeric()))
}
