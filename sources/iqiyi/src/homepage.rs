use super::*;
use koma_source_sdk::list_info::{self, ListInfo};

pub(super) const LISTINGS: &str = r#"{"listings":[{"id":"listing:popular","name":"人气榜","kind":"popular","supportsPaging":false,"supportsFilters":false},{"id":"listing:recommended","name":"编辑推荐","supportsPaging":false,"supportsFilters":false},{"id":"listing:rising","name":"新晋黑马","supportsPaging":false,"supportsFilters":false},{"id":"listing:new","name":"新作推荐","supportsPaging":false,"supportsFilters":false}]}"#;

#[link(wasm_import_module = "koma_host")]
unsafe extern "C" {
    #[link_name = "html_select_all"]
    fn select_all(
        document: i32,
        selector: *const u8,
        len: u32,
        out: *mut i32,
        capacity: u32,
    ) -> i32;
}

struct Document(host::HtmlDescriptor);
impl Drop for Document {
    fn drop(&mut self) {
        let _ = host::html_close(self.0);
    }
}

fn selector(id: &[u8]) -> Option<&'static [u8]> {
    match id {
        b"listing:recommended" => Some(b"section[rblock='h5400101'] .card_block[data-clickevent]"),
        b"listing:rising" => Some(b"section[rblock='h5400201'] .card_block[data-clickevent]"),
        b"listing:new" => Some(b"section[rblock='h5400107'] .card_block[data-clickevent]"),
        _ => None,
    }
}

fn page() -> Result<Document, E> {
    let req = build_get_request(
        http_req_buf(),
        b"https://bud.m.iqiyi.com/comic/home",
        None,
        &[],
    )
    .ok_or("home request capacity")?;
    let len = host::http_request(&http_req_buf()[..req], http_out())
        .map_err(|_| "HTTP transport failure")?;
    if len == 0 || len > MAX {
        return Err("HTTP response capacity");
    }
    let response = &http_out()[..len];
    let status = field_num(response, b"status")?;
    if !(200..300).contains(&status) {
        return Err("HTTP status failure");
    }
    let size = koma_source_sdk::decode_json_body_into(response, body_buf())
        .map_err(|_| "HTTP body failure")?;
    host::html_parse(&body_buf()[..size])
        .map(Document)
        .map_err(|_| "invalid home page")
}

fn decode_attr<'a>(input: &[u8], output: &'a mut [u8]) -> Result<&'a [u8], E> {
    fn digit(b: u8) -> Option<u8> {
        (b as char).to_digit(16).map(|n| n as u8)
    }
    let mut left = input;
    let mut n = 0;
    while let Some((&b, rest)) = left.split_first() {
        let (byte, tail) = if b == b'%' {
            let hi = rest
                .first()
                .copied()
                .and_then(digit)
                .ok_or("invalid home card escape")?;
            let lo = rest
                .get(1)
                .copied()
                .and_then(digit)
                .ok_or("invalid home card escape")?;
            (hi * 16 + lo, &rest[2..])
        } else {
            (b, rest)
        };
        bytes(output, &mut n, &[byte])?;
        left = tail;
    }
    Ok(&output[..n])
}

fn emit_card(card: &[u8], request: &[u8], output: &mut [u8], n: &mut usize) -> Result<(), E> {
    let id = scalar(required(card, b"comicId")?)?;
    numeric(id)?;
    bytes(output, n, b"{\"id\":\"")?;
    work_id(output, n, id)?;
    bytes(output, n, b"\",\"url\":\"")?;
    work_route(output, n, id)?;
    bytes(output, n, b"\",\"title\":")?;
    let title = required(card, b"title")?;
    quoted(title)?;
    bytes(output, n, title)?;
    if let Some(raw_cover) = member(card, b"cover")?.filter(|value| *value != b"null") {
        let mut cover = [0; 4096];
        image_url(unescape(quoted(raw_cover)?, &mut cover)?)?;
        bytes(output, n, b",\"cover\":{\"kind\":\"url\",\"url\":")?;
        bytes(output, n, raw_cover)?;
        bytes(output, n, b"}")?;
    }
    emit_string_field(card, b"brief", b"description", output, n)?;
    let mut authors_buf = [0; 512];
    let author = optional_text(card, b"authors", &mut authors_buf);
    if !author.is_empty() {
        bytes(output, n, b",\"authors\":[")?;
        q(output, n, author)?;
        bytes(output, n, b"]")?;
    }

    let mut tags_buf = [0; 1024];
    let mut tags = [b"".as_slice(); 8];
    let mut tag_count = 0;
    for tag in optional_text(card, b"comicTags", &mut tags_buf).split(|b| *b == b',') {
        let tag = trim_ascii(tag);
        if !tag.is_empty() && tag.len() <= 96 && !tags[..tag_count].contains(&tag) {
            tags[tag_count] = tag;
            tag_count += 1;
            if tag_count == tags.len() {
                break;
            }
        }
    }
    let mut score_buf = [0; 16];
    let score = optional_text(card, b"comicMark", &mut score_buf);
    let mut rating = [0; 24];
    let mut rating_len = 0;
    let mut entries = [ListInfo::Tags { items: &[] }; 3];
    let mut count = 0;
    if !author.is_empty() {
        entries[count] = ListInfo::Text {
            text: author,
            label: Some("作者".as_bytes()),
        };
        count += 1;
    }
    if let Ok(score_string) = core::str::from_utf8(score) {
        if score_string
            .parse::<f32>()
            .is_ok_and(|value| value > 0.0 && value <= 10.0)
        {
            bytes(&mut rating, &mut rating_len, "★ ".as_bytes())?;
            bytes(&mut rating, &mut rating_len, score)?;
            entries[count] = ListInfo::Text {
                text: &rating[..rating_len],
                label: None,
            };
            count += 1;
        }
    }
    if tag_count > 0 {
        entries[count] = ListInfo::Tags {
            items: &tags[..tag_count],
        };
        count += 1;
    }
    if count > 0 {
        let _ = list_info::append(output, n, request, &entries[..count]);
    }
    bytes(output, n, b"}")
}

fn optional_text<'a>(card: &[u8], key: &[u8], out: &'a mut [u8]) -> &'a [u8] {
    member(card, key)
        .ok()
        .flatten()
        .and_then(|value| quoted(value).ok())
        .and_then(|value| unescape(value, out).ok())
        .map(trim_ascii)
        .unwrap_or(b"")
}

pub(super) fn list(id: &[u8], request: &[u8]) -> Result<usize, E> {
    let selector = selector(id).ok_or("unknown catalogue listing")?;
    let root = page()?;
    let mut handles = [0; 32];
    let count = unsafe {
        select_all(
            root.0.raw(),
            selector.as_ptr(),
            selector.len() as u32,
            handles.as_mut_ptr(),
            (handles.len() * 4) as u32,
        )
    };
    if count < 0 {
        return Err("home selection failed");
    }
    let docs = &handles[..(count as usize).min(handles.len())];
    let result = (|| {
        if count == 0 || count as usize >= handles.len() {
            return Err("missing or oversized home section");
        }
        let output = payload_buf();
        let mut n = 0;
        bytes(output, &mut n, b"{\"items\":[")?;
        for (index, &raw) in docs.iter().enumerate() {
            let mut attr = [0; 16384];
            let mut data = [0; 16384];
            let len = host::html_attr(
                host::HtmlDescriptor::from_raw(raw),
                b"data-clickevent",
                &mut attr,
            )
            .map_err(|_| "missing home card data")?;
            let decoded = decode_attr(&attr[..len], &mut data)?;
            valid_json(decoded)?;
            let card = required(decoded, b"eventParam")?;
            if index > 0 {
                bytes(output, &mut n, b",")?;
            }
            emit_card(card, request, output, &mut n)?;
        }
        bytes(
            output,
            &mut n,
            b"],\"page\":{\"nextCursor\":null,\"hasMore\":false}}",
        )?;
        Ok(n)
    })();
    for &raw in docs {
        let _ = host::html_close(host::HtmlDescriptor::from_raw(raw));
    }
    result
}
