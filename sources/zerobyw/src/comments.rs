use super::*;
use koma_source_sdk::comments::{self, OPERATION};
use koma_source_sdk::json_utils::JsonArrayIter;

// The PC endpoint exposes flat work comments with stable plid; it has no reply contract.
pub(super) fn run(input: &[u8]) -> u32 {
    let request = match comments::request(input) {
        Ok(v) => v,
        Err(code) => return write_error(OPERATION, code, "invalid comments request"),
    };
    let args = match json_object_member(input, b"args") {
        Some(v) => v,
        None => return write_error(OPERATION, "invalid_request", "missing args"),
    };
    if request.chapter_id.is_some() || json_object_member(args, b"parentCommentId").is_some() {
        return write_error(
            OPERATION,
            "invalid_request",
            "only work comments are available",
        );
    }
    let id = match request.manga_id.strip_prefix(b"manga:pc-") {
        Some(v) if !v.is_empty() && v.len() <= 20 && v.iter().all(u8::is_ascii_digit) => v,
        _ => return write_error(OPERATION, "invalid_request", "unsupported manga id"),
    };
    let page = match comments::position(request.cursor) {
        Ok(Some(v)) if v > 0 && v <= 100_000 => v,
        Ok(None) => 1,
        _ => return write_error(OPERATION, "invalid_request", "invalid cursor"),
    };
    let mut base_buf = [0; 512];
    let base = current_base_url(input, &mut base_buf);
    if base == LEGACY_BASE_URL {
        return write_error(OPERATION, "invalid_request", "legacy comments unavailable");
    }
    let mut referer_buf = [0; 512];
    let referer = match base_referer(base, &mut referer_buf) {
        Some(v) => v,
        None => return write_error(OPERATION, "internal_error", "referer overflow"),
    };
    let url_buf = scratch_a();
    let mut n = 0;
    if !(write_bytes(url_buf, &mut n, base)
        && write_bytes(
            url_buf,
            &mut n,
            b"/pc/details/index.php?action=get_comments&kuid=",
        )
        && write_bytes(url_buf, &mut n, id)
        && write_bytes(url_buf, &mut n, b"&page=")
        && write_usize(url_buf, &mut n, page))
    {
        return write_error(OPERATION, "internal_error", "url overflow");
    }
    let url =
        unsafe { core::slice::from_raw_parts(core::ptr::addr_of!(SCRATCH_A).cast::<u8>(), n) };
    let len = match fetch_html(url, Some(referer)) {
        Ok(v) => v,
        Err(e) => {
            let (code, msg) = fetch_error_code(e);
            return write_error(OPERATION, code, msg);
        }
    };
    let body =
        unsafe { core::slice::from_raw_parts(core::ptr::addr_of!(BODY_BUF).cast::<u8>(), len) }
            .trim_ascii();
    if !body.starts_with(b"[") || !body.ends_with(b"]") {
        return write_error(OPERATION, "parse_error", "invalid comments response");
    }
    let mut rows = match JsonArrayIter::from_raw_array(body) {
        Some(v) => v,
        None => return write_error(OPERATION, "parse_error", "invalid comments response"),
    };
    let payload = payload_buf();
    let mut c = 0;
    let mut count = 0;
    if !write_bytes(payload, &mut c, br#"{"items":["#) {
        return write_error(OPERATION, "internal_error", "payload overflow");
    }
    while let Some(row) = rows.next_object() {
        let field = |name: &[u8]| {
            json_object_member(row, name).filter(|v| v.starts_with(b"\"") && v.ends_with(b"\""))
        };
        let (id, author, content) = match (field(b"plid"), field(b"username"), field(b"text")) {
            (Some(a), Some(b), Some(d)) => (a, b, d),
            _ => return write_error(OPERATION, "parse_error", "missing comment field"),
        };
        if (count > 0 && !write_bytes(payload, &mut c, b","))
            || !(write_bytes(payload, &mut c, br#"{"id":"#)
                && write_bytes(payload, &mut c, id)
                && write_bytes(payload, &mut c, br#", "author":"#)
                && write_bytes(payload, &mut c, author)
                && write_bytes(payload, &mut c, br#", "content":"#)
                && write_bytes(payload, &mut c, content))
        {
            return write_error(OPERATION, "internal_error", "payload overflow");
        }
        let mut iso = [0u8; 20];
        let mut wrote_created_at = false;
        if let Some(sec) = extract_json_string(row, b"addtime")
            .filter(|v| !v.is_empty() && v.len() <= 16 && v.iter().all(u8::is_ascii_digit))
        {
            let mut ms = [0u8; 19];
            ms[..sec.len()].copy_from_slice(sec);
            ms[sec.len()..sec.len() + 3].copy_from_slice(b"000");
            if let Some(iso_len) = comments::utc_iso_millis(&ms[..sec.len() + 3], &mut iso) {
                if !(write_bytes(payload, &mut c, br#", "createdAt":""#)
                    && write_bytes(payload, &mut c, &iso[..iso_len])
                    && write_bytes(payload, &mut c, b"\""))
                {
                    return write_error(OPERATION, "internal_error", "payload overflow");
                }
                wrote_created_at = true;
            }
        }
        if !wrote_created_at {
            if let Some(time) = field(b"time").filter(|t| {
                find_subslice(t, b"<").is_none()
                    && find_subslice(t, b">").is_none()
                    && find_subslice(t, b"&nbsp;").is_none()
            }) {
                if !(write_bytes(payload, &mut c, br#", "createdAt":"#)
                    && write_bytes(payload, &mut c, time))
                {
                    return write_error(OPERATION, "internal_error", "payload overflow");
                }
            }
        }
        if !write_bytes(payload, &mut c, b"}") {
            return write_error(OPERATION, "internal_error", "payload overflow");
        }
        count += 1;
    }
    if !write_bytes(payload, &mut c, b"]") {
        return write_error(OPERATION, "internal_error", "payload overflow");
    }
    // The site loads ten rows per page and stops when fewer are returned.
    if count >= 10
        && !(write_bytes(payload, &mut c, br#", "nextCursor":""#)
            && write_usize(payload, &mut c, page + 1)
            && write_bytes(payload, &mut c, b"\""))
    {
        return write_error(OPERATION, "internal_error", "payload overflow");
    }
    if !write_bytes(payload, &mut c, b"}") {
        return write_error(OPERATION, "internal_error", "payload overflow");
    }
    write_success_payload(OPERATION, c)
}
