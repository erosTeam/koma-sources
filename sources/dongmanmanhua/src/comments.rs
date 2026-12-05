use super::{body_buf, bytes, fetch_body, number, q, valid_path, BASE};
use koma_source_sdk::{
    comments,
    json_utils::{append_json_unescaped_then_escaped, write_usize, JsonArrayIter},
    source_protocol::{direct, feature, raw_string},
};

type Result<T> = core::result::Result<T, &'static str>;
const PAGE_SIZE: usize = 15;
const REPLY_PAGE_SIZE: usize = 10;

fn param<'a>(path: &'a [u8], key: &[u8]) -> Result<&'a [u8]> {
    let query = path
        .splitn(2, |c| *c == b'?')
        .nth(1)
        .ok_or("invalid request")?;
    let value = query
        .split(|c| *c == b'&')
        .find_map(|field| field.strip_prefix(key));
    value
        .filter(|value| number(value).is_some_and(|n| n > 0))
        .ok_or("invalid request")
}

fn value<'a>(row: &'a [u8], name: &[u8]) -> Result<&'a [u8]> {
    raw_string(row, name)?.ok_or("invalid comment response")
}

fn quote(out: &mut [u8], offset: &mut usize, val: &[u8]) -> Result<()> {
    bytes(out, offset, b"\"")?;
    if !append_json_unescaped_then_escaped(out, offset, val) {
        return Err("payload overflow");
    }
    bytes(out, offset, b"\"")
}

pub(super) fn load(request: &[u8], out: &mut [u8]) -> Result<usize> {
    let query = comments::request(request)?;
    let manga = query
        .manga_id
        .strip_prefix(b"manga:")
        .ok_or("invalid request")?;
    let chapter = query
        .chapter_id
        .and_then(|id| id.strip_prefix(b"chapter:"))
        .and_then(|id| id.strip_prefix(query.manga_id))
        .and_then(|id| id.strip_prefix(b":"))
        .ok_or("invalid request")?;
    // Search yields /episodeList?titleNo=; the canonical list URL uses title_no=.
    let title = param(manga, b"title_no=").or_else(|_| param(manga, b"titleNo="))?;
    let episode = param(chapter, b"episode_no=")?;
    if !valid_path(manga) || title != param(chapter, b"title_no=")? {
        return Err("invalid request");
    }
    let args = direct(request, b"args")?.ok_or("invalid request")?;
    let parent = raw_string(args, b"parentCommentId")?;
    let replies_available = feature(request, b"source_comment_replies_v1");
    if let Some(parent) = parent {
        if !replies_available {
            return Err("host_feature_required");
        }
        if !comment_id(parent) {
            return Err("invalid request");
        }
    }

    let mut route = [0; 256];
    let mut offset = 0;
    let mut reply_prefix = [0; 256];
    let mut prefix_len = 0;
    let (cursor, page_size, rows_key): (_, _, &[u8]) = if let Some(parent) = parent {
        // The website's expansion request accepts just the parent ID. Validate
        // chapter ownership on every returned row and bind the paging cursor
        // to the chapter and parent before making the request.
        bytes(&mut reply_prefix, &mut prefix_len, b"reply:")?;
        bytes(&mut reply_prefix, &mut prefix_len, title)?;
        bytes(&mut reply_prefix, &mut prefix_len, b":")?;
        bytes(&mut reply_prefix, &mut prefix_len, episode)?;
        bytes(&mut reply_prefix, &mut prefix_len, b":")?;
        bytes(&mut reply_prefix, &mut prefix_len, parent)?;
        bytes(&mut reply_prefix, &mut prefix_len, b":")?;
        let cursor = query
            .cursor
            .map(|cursor| {
                cursor
                    .strip_prefix(&reply_prefix[..prefix_len])
                    .ok_or("invalid request")
            })
            .transpose()?;
        bytes(&mut route, &mut offset, b"/v1/comment_reply?commentId=")?;
        bytes(&mut route, &mut offset, parent)?;
        bytes(&mut route, &mut offset, b"&limit=10&pageNo=")?;
        (cursor, REPLY_PAGE_SIZE, b"commentReplyList")
    } else {
        // Keep the original newest-order root page and its numeric cursor.
        bytes(&mut route, &mut offset, b"/v2/comment?titleNo=")?;
        bytes(&mut route, &mut offset, title)?;
        bytes(&mut route, &mut offset, b"&episodeNo=")?;
        bytes(&mut route, &mut offset, episode)?;
        bytes(&mut route, &mut offset, b"&sortBy=new&limit=15&pageNo=")?;
        (query.cursor, PAGE_SIZE, b"commentList")
    };
    let page = comments::position(cursor)?.unwrap_or(1);
    if page == 0 {
        return Err("invalid request");
    }
    if !write_usize(&mut route, &mut offset, page) {
        return Err("invalid request");
    }
    let len = fetch_body(BASE, &route[..offset])?;
    let data = &body_buf()[..len];
    if direct(data, b"code")? != Some(b"200") {
        return Err("invalid comment response");
    }
    let data = direct(data, b"data")?.ok_or("invalid comment response")?;
    let mut offset = 0;
    bytes(out, &mut offset, br#"{"items":["#)?;
    if direct(data, b"hide")? == Some(b"true") {
        bytes(out, &mut offset, b"]}")?;
        return Ok(offset);
    }
    let mut rows =
        JsonArrayIter::from_raw_array(direct(data, rows_key)?.ok_or("invalid comment list")?)
            .ok_or("invalid comment list")?;
    let mut count = 0;
    for row in core::iter::from_fn(|| rows.next_object()) {
        if value(row, b"titleNo")? != title
            || value(row, b"episodeNo")?
                .strip_prefix(title)
                .and_then(|rest| rest.strip_prefix(b"-"))
                != Some(episode)
        {
            return Err("comment owner mismatch");
        }
        if let Some(parent) = parent {
            if value(row, b"parentId")? != parent {
                return Err("comment parent mismatch");
            }
        }
        if direct(row, b"visible")? != Some(b"true")
            || direct(row, b"secret")? == Some(b"true")
            || direct(row, b"forbid")? == Some(b"true")
            || direct(row, b"deleted")? == Some(b"true")
        {
            continue;
        }
        if count > 0 {
            bytes(out, &mut offset, b",")?;
        }
        let id = value(row, b"_id")?;
        bytes(out, &mut offset, br#"{"id":"#)?;
        quote(out, &mut offset, id)?;
        bytes(out, &mut offset, br#", "author":"#)?;
        quote(out, &mut offset, value(row, b"userName")?)?;
        bytes(out, &mut offset, br#", "content":"#)?;
        quote(out, &mut offset, value(row, b"contents")?)?;
        let mut iso = [0; 20];
        if let Some(len) =
            direct(row, b"createTime")?.and_then(|raw| comments::utc_iso_millis(raw, &mut iso))
        {
            bytes(out, &mut offset, br#", "createdAt":"#)?;
            q(out, &mut offset, &iso[..len])?;
        }
        if replies_available && parent.is_none() && comment_id(id) {
            if let Some(count) = direct(row, b"replyCount")?
                .and_then(number)
                .filter(|&count| count > 0)
            {
                bytes(out, &mut offset, br#", "replyCount":"#)?;
                if !write_usize(out, &mut offset, count) {
                    return Err("payload overflow");
                }
            }
        }
        bytes(out, &mut offset, b"}")?;
        count += 1;
    }
    bytes(out, &mut offset, b"]")?;
    let total = direct(data, b"count")?
        .and_then(number)
        .ok_or("invalid comment count")?;
    if count > 0 && page.saturating_mul(page_size) < total {
        bytes(out, &mut offset, br#", "nextCursor":""#)?;
        bytes(out, &mut offset, &reply_prefix[..prefix_len])?;
        if !write_usize(out, &mut offset, page + 1) {
            return Err("payload overflow");
        }
        bytes(out, &mut offset, b"\"")?;
    }
    bytes(out, &mut offset, b"}")?;
    Ok(offset)
}

fn comment_id(id: &[u8]) -> bool {
    id.len() == 24 && id.iter().all(u8::is_ascii_hexdigit)
}
