use super::*;
use koma_source_sdk::comments as abi;

fn reply_count(row: &Value, parent: u64) -> Result<usize> {
    if let Some(count) = row["replyCount"].as_u64() {
        return usize::try_from(count).map_err(|_| "parse_error");
    }
    let mut count = row["replies"].as_array().map_or(0, Vec::len);
    if row["repliesHasMore"] == true {
        let mut cursor = row["replyNextCursor"]
            .as_u64()
            .filter(|v| *v > 0)
            .ok_or("parse_error")?;
        // The host displays an exact count, so a preview is not a count.
        // Bound work on unusually large threads and fail rather than invent one.
        for _ in 0..100 {
            let data = fetch(
                &format!("commentReplies?parentId={parent}&afterId={cursor}&limit=20"),
                None,
            )?;
            count = count
                .checked_add(data["records"].as_array().ok_or("parse_error")?.len())
                .ok_or("parse_error")?;
            if data["hasMore"] == false {
                return Ok(count);
            }
            if data["hasMore"] != true {
                return Err("parse_error");
            }
            let next = data["nextCursor"]
                .as_u64()
                .filter(|v| *v > 0 && *v != cursor)
                .ok_or("parse_error")?;
            cursor = next;
        }
        return Err("result_too_large");
    }
    Ok(count)
}

// The site has work threads and per-image threads, not a single chapter feed.
// Walk only images reported by its chapter summary, in page order; cursors bind
// the work, chapter and parent so pages from distinct threads cannot be mixed.
fn load(input: &[u8]) -> Result<Value> {
    let request = abi::request(input)?;
    let raw = protocol::direct(input, b"args")?.ok_or("invalid_request")?;
    let args: Value = serde_json::from_slice(raw).map_err(|_| "invalid_request")?;
    let mid = manga_id(core::str::from_utf8(request.manga_id).map_err(|_| "invalid_request")?)?;
    let (prefix, chapter) = if let Some(id) = request.chapter_id {
        let id = core::str::from_utf8(id).map_err(|_| "invalid_request")?;
        let (owner, cid) =
            chapter_owner(&json!({"mangaId":format!("utifa:{mid}"),"chapterId":id}))?;
        let data = detail(owner)?;
        if !data["chapters"]
            .as_array()
            .ok_or("parse_error")?
            .iter()
            .any(|c| c["id"].as_u64() == Some(cid))
        {
            return Err("invalid_request");
        }
        (format!("c:{mid}:{cid}:"), Some(cid))
    } else {
        (format!("m:{mid}:"), None)
    };
    let parent = match args.get("parentCommentId") {
        Some(value) => {
            if !protocol::feature(input, b"source_comment_replies_v1") {
                return Err("invalid_request");
            }
            let id = value
                .as_str()
                .and_then(|s| s.strip_prefix(&prefix))
                .ok_or("invalid_request")?;
            Some(positive(id)?)
        }
        None => None,
    };
    let cursor = request
        .cursor
        .map(|s| core::str::from_utf8(s).map_err(|_| "invalid_request"))
        .transpose()?;
    let cursor_prefix = if let Some(parent) = parent {
        format!("{prefix}r:{parent}:")
    } else {
        format!("{prefix}p:")
    };
    let position = match cursor {
        Some(value) => value
            .strip_prefix(&cursor_prefix)
            .ok_or("invalid_request")?,
        None => "",
    };
    let (data, next) = if let Some(parent) = parent {
        let after = if position.is_empty() {
            0
        } else {
            positive(position)?
        };
        let data = fetch(
            &format!("commentReplies?parentId={parent}&afterId={after}&limit=20"),
            None,
        )?;
        let next = if data["hasMore"] == true {
            let next = data["nextCursor"]
                .as_u64()
                .filter(|v| *v > 0 && *v != after)
                .ok_or("parse_error")?;
            Some(format!("{cursor_prefix}{next}"))
        } else {
            None
        };
        (data, next)
    } else if let Some(cid) = chapter {
        let (start_image, page) = if position.is_empty() {
            (0, 1)
        } else {
            let (image, page) = position.split_once(':').ok_or("invalid_request")?;
            (positive(image)?, positive(page)?)
        };
        if page > 100_000 {
            return Err("invalid_request");
        }
        let summary = fetch(&format!("imageCommentSummary?chapterId={cid}"), None)?;
        let mut images: Vec<u64> = summary
            .as_array()
            .ok_or("parse_error")?
            .iter()
            .filter(|entry| entry["commentCount"].as_u64().unwrap_or(0) > 0)
            .filter_map(|entry| entry["imageId"].as_u64().filter(|id| *id > 0))
            .collect();
        images.sort_unstable();
        images.dedup();
        if start_image > 0 && !images.contains(&start_image) {
            return Err("invalid_request");
        }
        let mut index = images
            .iter()
            .position(|id| *id >= start_image)
            .unwrap_or(images.len());
        let mut current_page = page;
        loop {
            let Some(image) = images.get(index) else {
                return Ok(json!({"items":[]}));
            };
            let data = fetch(&format!("imageCommentsPage?chapterId={cid}&imageId={image}&pageNum={current_page}&pageSize=20&sort=latest&replyPreview=true"), None)?;
            let current = data["current"].as_u64().ok_or("parse_error")?;
            let pages = data["pages"].as_u64().ok_or("parse_error")?;
            if current != current_page {
                return Err("parse_error");
            }
            let empty = data["records"].as_array().ok_or("parse_error")?.is_empty();
            if empty && current < pages {
                return Err("parse_error");
            }
            if empty {
                index += 1;
                current_page = 1;
                continue;
            }
            let next = if current < pages {
                Some(format!("{cursor_prefix}{image}:{}", current_page + 1))
            } else {
                images
                    .get(index + 1)
                    .map(|next| format!("{cursor_prefix}{next}:1"))
            };
            break (data, next);
        }
    } else {
        let page = if position.is_empty() {
            1
        } else {
            positive(position)?
        };
        if page > 100_000 {
            return Err("invalid_request");
        }
        let data = fetch(&format!("commentsPage?mangaId={mid}&pageNum={page}&pageSize=20&sort=latest&replyPreview=true"), None)?;
        let current = data["current"].as_u64().ok_or("parse_error")?;
        let pages = data["pages"].as_u64().ok_or("parse_error")?;
        if current != page {
            return Err("parse_error");
        }
        let next = (current < pages).then(|| format!("{cursor_prefix}{}", page + 1));
        (data, next)
    };
    let mut items = Vec::new();
    for row in data["records"].as_array().ok_or("parse_error")? {
        let id = provider_id(row, "id")?;
        let author = row["user"]["nickName"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("匿名用户");
        let content = row["content"].as_str().unwrap_or("");
        let content = if content.trim().is_empty()
            && row["imageUrl"].as_str().is_some_and(|s| !s.is_empty())
        {
            "[图片评论]"
        } else {
            content
        };
        let mut item = json!({"id":format!("{prefix}{id}"),"author":author,"content":content});
        if let Some(time) = row["createTime"]
            .as_str()
            .and_then(chapters::date)
            .filter(|v| *v >= 0)
        {
            let mut iso = [0; 20];
            if let Some(n) = abi::utc_iso_millis(time.to_string().as_bytes(), &mut iso) {
                if let Ok(text) = core::str::from_utf8(&iso[..n]) {
                    item["createdAt"] = json!(text);
                }
            }
        }
        if parent.is_none() && protocol::feature(input, b"source_comment_replies_v1") {
            let count = reply_count(row, id)?;
            if count > 0 {
                item["replyCount"] = json!(count);
            }
        }
        items.push(item);
    }
    let mut result = json!({"items":items});
    if items.is_empty() && next.is_some() {
        return Err("parse_error");
    }
    if let Some(next) = next {
        result["nextCursor"] = json!(next);
    }
    Ok(result)
}

pub(super) fn run(input: &[u8]) -> u32 {
    match load(input) {
        Ok(value) => match serde_json::to_vec(&value) {
            Ok(bytes) if bytes.len() <= payload_buf().len() => {
                payload_buf()[..bytes.len()].copy_from_slice(&bytes);
                write_success_payload("get_comments", bytes.len())
            }
            _ => write_error("get_comments", "result_too_large", "评论结果过大。"),
        },
        Err(code) => write_error("get_comments", code, "获取评论失败，请稍后重试。"),
    }
}
