#![no_std]
extern crate alloc;
use alloc::{
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec::Vec,
};
use koma_source_sdk::{
    chapters::{
        Chapter, ChapterNumber, ChapterOrder, ChapterResponse, ChapterResult, DecimalChapterNumber,
    },
    host,
    source::{SourceCapabilities, SourceInfo},
    source_protocol,
};
use md5::{Digest, Md5};
use serde_json::{json, Value};
use url::Url;
#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
#[path = "../../port_catalog.rs"]
mod port_catalog;
use port::{Node, Result};
use port_catalog::Labels;
#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;
const SITE: &str = "https://mangataro.org/";
const METADATA: &[u8] = include_bytes!("../metadata.json");
const SOURCE_INFO:SourceInfo=SourceInfo{id:"com.mangataro.en.koma",name:"MangaTaro",language:"en",version:env!("CARGO_PKG_VERSION"),api_version:"0.2",description:"English multi-region manga library compiling ongoing and completed translations of Japanese manga (e.g., One Piece, Gachiakuta), Korean murim webtoons, and Chinese cultivation series (novels excluded).",author:"erosTeam",content_rating:"mixed"};
const SOURCE_CAPS: SourceCapabilities = SourceCapabilities {
    search: true,
    manga_detail: true,
    chapters: true,
    pages: true,
    listings: true,
    manga_list: true,
    filters: true,
    settings: false,
    home: false,
    credentials: false,
    image_request: true,
};
const SORT: &[(&str, &str)] = &[
    ("post_desc", "Latest updates"),
    ("post_asc", "Oldest updates"),
    ("release_desc", "Newest releases"),
    ("release_asc", "Oldest releases"),
    ("title_asc", "Title A–Z"),
    ("title_desc", "Title Z–A"),
    ("popular_desc", "Most popular"),
    ("popular_asc", "Least popular"),
];
const TYPES: &[(&str, &str)] = &[
    ("", "Any"),
    ("Manga", "Manga"),
    ("Manhwa", "Manhwa"),
    ("Manhua", "Manhua"),
];
const STATUS: &[(&str, &str)] = &[
    ("", "Any"),
    ("Ongoing", "Ongoing"),
    ("Completed", "Completed"),
];
// Stable site tag IDs; keep the original values when translating labels.
const GENRES: &[(&str, &str)] = &[
    ("", "Any"),
    ("7", "Action"),
    ("12", "Adventure"),
    ("20", "Comedy"),
    ("8", "Drama"),
    ("2", "Fantasy"),
    ("44", "Horror"),
    ("3", "Isekai"),
    ("4", "Martial Arts"),
    ("24", "Mystery"),
    ("29", "Romance"),
    ("73", "School Life"),
    ("15", "Sci-Fi"),
    ("47", "Slice of Life"),
    ("25", "Sports"),
    ("9", "Supernatural"),
];
const SEARCH_RESULT_LIMIT: usize = 50;
const MAX_SELECTED_GENRES: usize = 128;
const MAX_DYNAMIC_YEARS: usize = 200;
const MAX_DYNAMIC_STATUSES: usize = 32;
const MAX_DYNAMIC_GENRES: usize = 512;
const ZERO_WIDTH_SPACE: &[u8] = b"\xE2\x80\x8B";
const DAY_MS: i64 = 86_400_000;
const DAY_MS_U64: u64 = 86_400_000;
koma_source_sdk::koma_source_buffers! {payload: 2 * 1024 * 1024,http_out: 8 * 1024 * 1024,body:4 * 1024 * 1024,http_req:4096,scratch:8192,}
koma_source_sdk::koma_source_helpers!();
fn feature(request: &[u8], name: &[u8]) -> bool {
    source_protocol::feature(request, name)
}
fn modern_filter_features(request: &[u8]) -> bool {
    feature(request, b"source_filter_scope_header_v1")
        && feature(request, b"source_filter_fetching_v1")
}
fn field<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str().ok_or("parse_error")
}
fn digits(s: &str) -> bool {
    !s.is_empty() && s.len() <= 12 && s.bytes().all(|b| b.is_ascii_digit()) && !s.starts_with('0')
}
fn slug(s: &str) -> bool {
    if s.is_empty() || s.len() > 200 || matches!(s, "." | "..") {
        return false;
    }
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            i += 1;
        } else if byte == b'%'
            && i + 2 < bytes.len()
            && bytes[i + 1].is_ascii_hexdigit()
            && bytes[i + 2].is_ascii_hexdigit()
        {
            i += 3;
        } else {
            return false;
        }
    }
    true
}
fn manga_slug(u: &Url) -> Option<&str> {
    let path = u.path().trim_end_matches('/');
    let rest = path
        .strip_prefix("/manga/")
        .or_else(|| path.strip_prefix("/read/"))?;
    if rest.is_empty() || rest.contains('/') {
        None
    } else {
        Some(rest)
    }
}
fn chapter_slug(u: &Url) -> Result<&str> {
    let path = u.path().trim_end_matches('/');
    let rest = path.strip_prefix("/read/").ok_or("parse_error")?;
    let (work_slug, chapter) = rest.split_once('/').ok_or("parse_error")?;
    if !slug(work_slug)
        || !slug(chapter)
        || !chapter.rsplit_once('-').is_some_and(|(_, id)| digits(id))
    {
        return Err("parse_error");
    }
    Ok(chapter)
}
fn work(args: &Value) -> Result<(&str, &str)> {
    let (id, s) = args["mangaId"]
        .as_str()
        .and_then(|s| s.strip_prefix("manga:"))
        .and_then(|s| s.split_once(':'))
        .ok_or("invalid_request")?;
    if !digits(id) || !slug(s) {
        return Err("invalid_request");
    }
    Ok((id, s))
}
fn site(raw: &str) -> Result<Url> {
    let u = port::absolute(SITE, raw)?;
    if u.scheme() != "https"
        || u.host_str() != Some("mangataro.org")
        || u.port().is_some()
        || u.fragment().is_some()
    {
        return Err("invalid_request");
    }
    Ok(u)
}
fn media(raw: &str, pages: bool) -> Result<Url> {
    let u = port::absolute(SITE, raw)?;
    let allowed = if pages {
        u.host_str() == Some("mangataro.yachts") && u.path().starts_with("/storage/chapters/")
    } else {
        u.host_str() == Some("mangataro.org") && u.path().starts_with("/content/media/")
    };
    if u.scheme() != "https"
        || !allowed
        || u.port().is_some()
        || u.fragment().is_some()
        || !u
            .path()
            .rsplit_once('.')
            .is_some_and(|(_, e)| matches!(e, "webp" | "jpg" | "jpeg" | "png" | "avif"))
    {
        return Err("parse_error");
    }
    Ok(u)
}
fn api(path: &str, body: Option<&Value>) -> Result<Value> {
    let url = site(path)?;
    let encoded = body
        .map(serde_json::to_string)
        .transpose()
        .map_err(|_| "internal_error")?;
    let s = port::request(
        url.as_str(),
        if body.is_some() { "POST" } else { "GET" },
        json!({"Accept":"application/json","Referer":SITE,"Content-Type":"application/json"}),
        encoded.as_deref(),
    )?;
    serde_json::from_str(&s).map_err(|_| "parse_error")
}
fn text(raw: &str) -> Result<String> {
    let mut s = raw.to_string();
    for _ in 0..3 {
        let t = Node::parse(&s)?.text()?;
        if t == s {
            return Ok(t);
        }
        s = t;
    }
    Ok(s)
}
fn cover_value(cover: &str) -> Result<Value> {
    // The live catalogue uses this external placeholder for missing artwork.
    // Preserve the work without fetching the placeholder host.
    if cover == "https://via.placeholder.com/300x400" || cover.is_empty() {
        Ok(json!({"kind":"none"}))
    } else {
        let cover = media(cover, false)?;
        Ok(json!({"kind":"url","url":cover.as_str(),"headers":{"Referer":SITE}}))
    }
}
fn card(id: &str, s: &str, title: &str, cover: &str) -> Result<Value> {
    if !digits(id) || !slug(s) {
        return Err("parse_error");
    }
    let cover = cover_value(cover)?;
    Ok(
        json!({"id":format!("manga:{id}:{s}"),"title":text(title)?,"url":format!("{SITE}manga/{s}"),"language":"en","contentRating":"mixed","cover":cover}),
    )
}
fn choice<'a>(a: &'a Value, k: &str, opts: &[(&str, &str)], default: &'a str) -> Result<&'a str> {
    match &a["filters"][k] {
        Value::Null => Ok(default),
        Value::String(v) if opts.iter().any(|(s, _)| s == v) => Ok(v),
        _ => Err("invalid_request"),
    }
}
fn page(a: &Value) -> Result<usize> {
    match &a["page"]["cursor"] {
        Value::Null => Ok(1),
        Value::String(s) => s
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=100_000).contains(n) && s == &n.to_string())
            .ok_or("invalid_request"),
        _ => Err("invalid_request"),
    }
}
fn result_id(value: &Value) -> Result<String> {
    let id = match value {
        Value::Number(number) => number.as_u64().ok_or("parse_error")?.to_string(),
        Value::String(text) => text.clone(),
        _ => return Err("parse_error"),
    };
    if digits(&id) {
        Ok(id)
    } else {
        Err("parse_error")
    }
}
fn selected_genres(a: &Value) -> Result<Vec<u64>> {
    match a["filters"].get("genre") {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::String(value)) => {
            if value.is_empty() {
                return Ok(Vec::new());
            }
            if !digits(value) {
                return Err("invalid_request");
            }
            let id = value.parse::<u64>().map_err(|_| "invalid_request")?;
            let mut out = Vec::new();
            out.push(id);
            Ok(out)
        }
        Some(Value::Array(values)) => {
            if values.len() > MAX_SELECTED_GENRES {
                return Err("invalid_request");
            }
            let mut out: Vec<u64> = Vec::new();
            for value in values {
                let text = value.as_str().ok_or("invalid_request")?;
                if !digits(text) {
                    return Err("invalid_request");
                }
                let id = text.parse::<u64>().map_err(|_| "invalid_request")?;
                if !out.contains(&id) {
                    out.push(id);
                }
            }
            Ok(out)
        }
        _ => Err("invalid_request"),
    }
}
fn selected_year(a: &Value) -> Result<Option<u32>> {
    match a["filters"].get("year") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(value)) if value.is_empty() => Ok(None),
        Some(Value::String(value)) => {
            if !digits(value) || value.len() > 4 {
                return Err("invalid_request");
            }
            let year: u32 = value.parse().map_err(|_| "invalid_request")?;
            if year == 0 || year > 9999 {
                return Err("invalid_request");
            }
            Ok(Some(year))
        }
        _ => Err("invalid_request"),
    }
}
fn tag_match(a: &Value) -> Result<&'static str> {
    let value = match a["filters"].get("tagMatch") {
        Some(Value::String(value)) => value.as_str(),
        Some(Value::Null) | None => match a["filters"].get("genreMatchMode") {
            Some(Value::String(value)) => value.as_str(),
            Some(Value::Null) | None => return Ok("any"),
            _ => return Err("invalid_request"),
        },
        _ => return Err("invalid_request"),
    };
    match value {
        "any" => Ok("any"),
        "all" => Ok("all"),
        _ => Err("invalid_request"),
    }
}
fn valid_status_filter(value: &str) -> bool {
    matches!(
        value,
        "" | "Ongoing" | "Completed" | "Hiatus" | "Cancelled"
    )
}
fn search_with_filters(a: &Value) -> Result<bool> {
    match a["filters"].get("searchWithFilters") {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(value)) => Ok(*value),
        _ => Err("invalid_request"),
    }
}
fn search_titles(query: &str) -> Result<Value> {
    let root = api(
        "auth/search",
        Some(&json!({"limit": SEARCH_RESULT_LIMIT, "query": query})),
    )?;
    let rows = root["results"].as_array().ok_or("parse_error")?;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for r in rows {
        if r["type"].as_str() == Some("Novel") {
            continue;
        }
        let id = result_id(&r["id"])?;
        let slug_value = field(r, "slug")?;
        if seen.insert(id.clone()) {
            let mut m = card(
                &id,
                slug_value,
                field(r, "title")?,
                field(r, "thumbnail")?,
            )?;
            m["status"] = json!(status(r["status"].as_str().unwrap_or("")));
            items.push(m);
        }
    }
    Ok(port::items(items, None))
}
fn list(a: &Value, request: &[u8], search: bool) -> Result<Value> {
    let page_number = page(a)?;
    let listing = a["listingId"].as_str().unwrap_or("popular");
    let listing = listing.strip_prefix("listing:").unwrap_or(listing);
    let sort = if search {
        choice(a, "sort", SORT, "post_desc")?
    } else {
        match listing {
            "popular" => "popular_desc",
            "latest" => "post_desc",
            "recent" => "release_desc",
            _ if listing.starts_with("genre:")
                || listing.starts_with("type:")
                || listing == "completed" =>
            {
                "popular_desc"
            }
            _ => return Err("invalid_request"),
        }
    };
    let q = if search {
        a["query"].as_str().unwrap_or("").trim()
    } else {
        ""
    };
    if q.len() > 512 || q.chars().any(char::is_control) {
        return Err("invalid_request");
    }
    let toggle = search_with_filters(a)?;
    let as_list = |s: &str| {
        if s.is_empty() {
            String::from("[]")
        } else {
            json!([s]).to_string()
        }
    };
    let facet_value = |key: &str, options: &[(&str, &str)]| -> Result<String> {
        if !search {
            if let Some((kind, id)) = listing.split_once(':') {
                if kind == key {
                    if options[1..].iter().any(|(value, _)| *value == id) {
                        return Ok(id.to_string());
                    }
                    return Err("invalid_request");
                }
            }
        }
        choice(a, key, options, "").map(str::to_string)
    };
    let genre_ids = if !search && listing.split_once(':').is_some_and(|(kind, _)| kind == "genre") {
        let id = listing.split_once(':').map(|(_, id)| id).unwrap_or("");
        if !GENRES[1..].iter().any(|(value, _)| *value == id) {
            return Err("invalid_request");
        }
        let mut out = Vec::new();
        out.push(id.parse::<u64>().map_err(|_| "invalid_request")?);
        out
    } else {
        selected_genres(a)?
    };
    let type_filter = facet_value("type", TYPES)?;
    let status_filter: String = if !search && listing == "completed" {
        String::from("Completed")
    } else if !search && listing.split_once(':').is_some_and(|(kind, _)| kind == "status") {
        let id = listing.split_once(':').map(|(_, id)| id).unwrap_or("");
        if STATUS[1..].iter().any(|(value, _)| *value == id) {
            id.to_string()
        } else {
            return Err("invalid_request");
        }
    } else {
        match a["filters"].get("status") {
            None | Some(Value::Null) => String::new(),
            Some(Value::String(value)) if valid_status_filter(value) => value.clone(),
            _ => return Err("invalid_request"),
        }
    };
    let year = selected_year(a)?;
    let genre_match = tag_match(a)?;
    // Browse IDs bind one catalogue facet. Keyword searches keep combinable filters.
    let mut years_values: Vec<u32> = Vec::new();
    if let Some(value) = year {
        years_values.push(value);
    }
    let years_json = serde_json::to_string(&years_values).map_err(|_| "internal_error")?;
    let genres_json = serde_json::to_string(&genre_ids).map_err(|_| "internal_error")?;
    let types_json = as_list(&type_filter);
    let statuses_json = as_list(&status_filter);
    if search && modern_filter_features(request) && !q.is_empty() && !toggle {
        return search_titles(q);
    }
    let root = api(
        "wp-json/manga/v1/load",
        Some(
            &json!({"page":page_number,"search":q,"years":years_json,"genres":genres_json,"types":types_json,"statuses":statuses_json,"sort":sort,"genreMatchMode":genre_match}),
        ),
    )?;
    let rows = root.as_array().ok_or("parse_error")?;
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for r in rows {
        if r["type"].as_str() == Some("Novel") {
            continue;
        }
        let id = field(r, "id")?;
        let Ok(u) = site(field(r, "url")?) else {
            continue;
        };
        let Some(s) = manga_slug(&u) else {
            continue;
        };
        if seen.insert(id) {
            let mut m = card(id, s, field(r, "title")?, field(r, "cover")?)?;
            m["status"] = json!(status(r["status"].as_str().unwrap_or("")));
            items.push(m);
        }
    }
    Ok(port::items(
        items,
        (rows.len() == 24).then_some(page_number + 1),
    ))
}
fn status(s: &str) -> &'static str {
    match s {
        "Ongoing" | "ongoing" => "ongoing",
        "Completed" | "completed" => "completed",
        "Hiatus" | "hiatus" => "hiatus",
        "Cancelled" | "cancelled" => "cancelled",
        _ => "unknown",
    }
}
fn split_alt_titles(value: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut rest = value;
    loop {
        let mut cut: Option<(usize, &str)> = None;
        for separator in [" / ", " | ", " ; "] {
            if let Some(index) = rest.find(separator) {
                if cut.map_or(true, |(best, _)| index < best) {
                    cut = Some((index, separator));
                }
            }
        }
        match cut {
            Some((index, separator)) => {
                let part = rest[..index].trim();
                if !part.is_empty() {
                    parts.push(part.to_string());
                }
                rest = &rest[index + separator.len()..];
            }
            None => {
                let part = rest.trim();
                if !part.is_empty() {
                    parts.push(part.to_string());
                }
                break;
            }
        }
    }
    parts
}
fn author_from_html(html: &str) -> Option<String> {
    let mut marker_at = None;
    for marker in ["Author & Artist", "Author &amp; Artist"] {
        if let Some(position) = html.find(marker) {
            if marker_at.map_or(true, |current| position < current) {
                marker_at = Some(position);
            }
        }
    }
    let marker_at = marker_at?;
    let before = &html[..marker_at];
    let label_start = before.rfind("<div")?;
    let prior = &html[..label_start];
    let value_end = prior.rfind("</div>")?;
    let value_start = prior[..value_end].rfind("<div")?;
    let open_end = prior[value_start..].find('>')? + value_start + 1;
    if open_end >= value_end {
        return None;
    }
    text(&prior[open_end..value_end])
        .ok()
        .filter(|value| !value.is_empty())
}
fn detail_author(doc: &Node, html: &str) -> Result<String> {
    if let Some(node) = doc.one("div.text-sm.text-neutral-200") {
        if let Ok(value) = node.text() {
            if !value.is_empty() {
                return Ok(value);
            }
        }
    }
    Ok(author_from_html(html).unwrap_or_default())
}
fn detail_type(doc: &Node) -> Result<String> {
    if let Some(node) = doc.one("span:has(+ .capitalize)") {
        if let Ok(value) = node.text() {
            if !value.is_empty() {
                return Ok(value);
            }
        }
    }
    for node in doc.all("span")? {
        if let Ok(class) = node.attr("class") {
            if class.split_whitespace().any(|part| part == "capitalize") {
                continue;
            }
        }
        if let Ok(value) = node.text() {
            if matches!(
                value.as_str(),
                "Manga" | "Manhwa" | "Manhua" | "Novel" | "One-shot" | "Light Novel"
            ) {
                return Ok(value);
            }
        }
    }
    Ok(String::new())
}
fn detail(a: &Value) -> Result<Value> {
    let (id, stored_slug) = work(a)?;
    let short_link = site(&format!("?p={id}"))?;
    let html = port::get(short_link.as_str())?;
    let doc = Node::parse(&html)?;
    let page_id = doc.require("body")?.attr("data-manga-id")?;
    if !digits(&page_id) {
        return Err("parse_error");
    }
    if page_id != id {
        return Err("not_found");
    }
    let canonical_href = doc.require("link[rel='canonical']")?.attr("href")?;
    let canonical = site(&canonical_href)?;
    let canonical_slug = manga_slug(&canonical)
        .filter(|value| slug(value))
        .ok_or("parse_error")?;
    let kind = detail_type(&doc)?;
    if kind == "Novel" {
        return Err("unsupported");
    }
    let title = doc.require("h1")?.text()?;
    let alt_titles = match doc.one("h1 + p") {
        Some(node) => {
            let value = node.text()?;
            split_alt_titles(&value)
        }
        None => Vec::new(),
    };
    let cover = match doc.one("img[alt^='Cover for']") {
        Some(node) => cover_value(&node.attr("src").unwrap_or_default())?,
        None => cover_value("")?,
    };
    let author = detail_author(&doc, &html)?;
    let status_text = doc
        .one("span.capitalize")
        .and_then(|node| node.text().ok())
        .unwrap_or_default();
    let description = {
        let mut parts: Vec<String> = Vec::new();
        for selector in ["#description-content-tab", "#description-content-tab + div"] {
            if let Some(node) = doc.one(selector) {
                let value = node.text()?;
                if !value.is_empty() {
                    parts.push(value);
                }
            }
        }
        parts.join("\n\n")
    };
    let mut tags: Vec<String> = Vec::new();
    if !kind.is_empty() {
        tags.push(kind);
    }
    for node in doc.all("a[href*='/tag/']")? {
        let value = node.text()?;
        if !value.is_empty() && !tags.contains(&value) {
            tags.push(value);
        }
    }
    let mut authors = Vec::new();
    if !author.is_empty() {
        authors.push(author);
    }
    let mut m = json!({
        "id": format!("manga:{id}:{stored_slug}"),
        "title": title,
        "description": description,
        "cover": cover,
        "authors": authors,
        "status": status(&status_text),
        "contentRating": "mixed",
        "language": "en",
        "tags": tags,
        "url": format!("{SITE}manga/{canonical_slug}"),
    });
    if !alt_titles.is_empty() {
        m["alternateTitles"] = json!(alt_titles);
    }
    Ok(json!({"manga":m}))
}
// Generate the site's public chapter-list token from its current HTTP Date.
// No device clock, cookies or account credentials enter the token or output.
fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}
fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (if month <= 2 { year + 1 } else { year }, month, day)
}
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
fn subtract_months_ms(now_ms: u64, months: u64) -> Option<u64> {
    if months > 120_000 {
        return None;
    }
    let now = i64::try_from(now_ms).ok()?;
    let months = i64::try_from(months).ok()?;
    let days = now.div_euclid(DAY_MS);
    let time_of_day = now.rem_euclid(DAY_MS);
    let (year, month, day) = civil_from_days(days);
    let total = year
        .checked_mul(12)?
        .checked_add(month - 1)?
        .checked_sub(months)?;
    let new_year = total.div_euclid(12);
    let new_month = total.rem_euclid(12) + 1;
    let new_day = day.min(days_in_month(new_year, new_month));
    let new_days = days_from_civil(new_year, new_month, new_day);
    if new_days < 0 {
        return None;
    }
    let value = new_days.checked_mul(DAY_MS)?.checked_add(time_of_day)?;
    u64::try_from(value).ok()
}
fn relative_date_ms(date: &str, now_ms: u64) -> Option<u64> {
    if date.is_empty() || date.len() > 64 {
        return None;
    }
    let mut fields = date.split(' ');
    let amount = fields.next()?;
    let unit = fields.next()?;
    if fields.next() != Some("ago") || fields.next().is_some() {
        return None;
    }
    if amount.is_empty() || amount.len() > 12 || !amount.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let amount: u64 = amount.parse().ok()?;
    let unit = unit.strip_suffix('s').unwrap_or(unit);
    match unit {
        "second" => now_ms.checked_sub(amount.checked_mul(1_000)?),
        "minute" => now_ms.checked_sub(amount.checked_mul(60_000)?),
        "hour" => now_ms.checked_sub(amount.checked_mul(3_600_000)?),
        "day" => now_ms.checked_sub(amount.checked_mul(DAY_MS_U64)?),
        "week" => now_ms.checked_sub(amount.checked_mul(604_800_000)?),
        "month" => subtract_months_ms(now_ms, amount),
        "year" => subtract_months_ms(now_ms, amount.checked_mul(12)?),
        _ => None,
    }
}
fn clock(date: &str) -> Result<(i64, String)> {
    let p: Vec<_> = date.split_whitespace().collect();
    if p.len() != 6 || p[5] != "GMT" {
        return Err("parse_error");
    }
    let n = |s: &str| s.parse::<i64>().map_err(|_| "parse_error");
    let day = n(p[1])?;
    let month = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .position(|m| *m == p[2])
    .ok_or("parse_error")? as i64
        + 1;
    let year = n(p[3])?;
    let t: Vec<_> = p[4].split(':').collect();
    if t.len() != 3 || !(2000..=2200).contains(&year) || !(1..=31).contains(&day) {
        return Err("parse_error");
    }
    let (h, m, s) = (n(t[0])?, n(t[1])?, n(t[2])?);
    if !(0..24).contains(&h) || !(0..60).contains(&m) || !(0..60).contains(&s) {
        return Err("parse_error");
    }
    let y = year - i64::from(month <= 2);
    let era = y / 400;
    let yoe = y - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let days =
        era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * mp + 2) / 5 + day - 1 - 719468;
    Ok((
        days * 86400 + h * 3600 + m * 60 + s,
        format!("{year:04}{month:02}{day:02}{h:02}"),
    ))
}
fn chapter_page(id: &str, offset: usize) -> Result<Value> {
    let mut base = site("auth/manga-chapters")?;
    base.query_pairs_mut().extend_pairs([
        ("manga_id", id),
        ("offset", &offset.to_string()),
        ("limit", "500"),
        ("order", "DESC"),
    ]);
    let mut url = base.clone();
    for attempt in 0..2 {
        if host::check_cancel() {
            return Err("cancelled");
        }
        let req=serde_json::to_vec(&json!({"version":1,"method":"GET","url":url.as_str(),"responseKind":"bodyText","responseMetadata":{"headers":true},"headers":{"Accept":"application/json","Referer":SITE},"timeoutMs":15000})).map_err(|_|"internal_error")?;
        let len = host::http_request(&req, http_out()).map_err(|_| "network_error")?;
        let env: Value = serde_json::from_slice(&http_out()[..len]).map_err(|_| "network_error")?;
        if attempt == 0 && env["ok"].as_bool() == Some(true) && env["status"].as_u64() == Some(403)
        {
            let headers = env["headers"].as_object().ok_or("host_feature_required")?;
            let date = headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("date"))
                // Koma returns header values as string arrays; the dev runner
                // returns strings. Use the first nonempty server value only,
                // never a local/device-clock fallback for the chapter token.
                .and_then(|(_, v)| match v {
                    Value::String(s) => Some(s.trim()).filter(|s| !s.is_empty()),
                    Value::Array(values) => values
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::trim)
                        .find(|s| !s.is_empty()),
                    _ => None,
                })
                .ok_or("host_feature_required")?;
            let (ts, hour) = clock(date)?;
            let hash = Md5::digest(format!("{ts}mng_ch_{hour}").as_bytes());
            let token = hash
                .iter()
                .take(8)
                .map(|b| format!("{b:02x}"))
                .collect::<String>();
            url = base.clone();
            url.query_pairs_mut()
                .extend_pairs([("_t", token.as_str()), ("_ts", &ts.to_string())]);
            continue;
        }
        let len = source_protocol::body(&http_out()[..len], body_buf())?;
        let v: Value = serde_json::from_slice(&body_buf()[..len]).map_err(|_| "parse_error")?;
        if v["success"].as_bool() != Some(true) {
            return Err("parse_error");
        }
        return Ok(v);
    }
    Err("network_error")
}
fn chapter_key(a: &str) -> Result<(&str, &str)> {
    let (w, c) = a
        .strip_prefix("chapter:")
        .and_then(|s| s.split_once('/'))
        .ok_or("invalid_request")?;
    if !slug(w) || !slug(c) || !c.rsplit_once('-').is_some_and(|(_, id)| digits(id)) {
        return Err("invalid_request");
    }
    Ok((w, c))
}
fn run_get_chapters(req: &[u8]) -> ChapterResult<'static, (&'static str, String)> {
    let go = || {
        let v = port::input(req)?;
        let a = &v["args"];
        if !a["page"]["cursor"].is_null() {
            return Err("invalid_request");
        };
        let (id, s) = work(a)?;
        let owner = format!("manga:{id}:{s}");
        let now_ms = koma_source_sdk::runtime::unix_time_ms().ok();
        let mut rows = Vec::new();
        let mut seen = BTreeSet::new();
        let mut offset = 0;
        loop {
            if offset >= 20000 {
                return Err("result_too_large");
            };
            let page = chapter_page(id, offset)?;
            let batch = page["chapters"].as_array().ok_or("parse_error")?;
            let more = page["has_more"].as_bool().ok_or("parse_error")?;
            if more && batch.is_empty() {
                return Err("catalog_changed");
            };
            let mut added = 0usize;
            let mut skipped_unreadable = 0usize;
            for row in batch {
                let readable = row["url"].as_str().is_some_and(|value| !value.is_empty())
                    && row["chapter_type"].as_str() == Some("media");
                if !readable {
                    skipped_unreadable += 1;
                    continue;
                }
                let u = site(row["url"].as_str().ok_or("parse_error")?)?;
                let c = chapter_slug(&u)?;
                chapter_key(&format!("chapter:{s}/{c}"))?;
                if seen.insert(u.path().to_string()) {
                    added += 1;
                    if row["language"]
                        .as_str()
                        .is_some_and(|l| l.eq_ignore_ascii_case("en"))
                    {
                        rows.push(row.clone());
                    }
                }
            }
            if more && added == 0 && skipped_unreadable == 0 {
                return Err("catalog_changed");
            }
            offset = offset.checked_add(batch.len()).ok_or("result_too_large")?;
            if !more {
                break;
            }
        }
        let label = Labels::new(METADATA, req)?.text("chapter.title", "Chapter {number}")?;
        let mut data = Vec::new();
        for row in &rows {
            let u = site(field(row, "url")?)?;
            let c = chapter_slug(&u)?;
            let number = field(row, "chapter")?;
            // Gachiakuta's live catalogue includes a whitespace-only title.
            // Treat it as absent before HTML decoding, preserving its chapter.
            let title = field(row, "title").unwrap_or("").trim();
            let title = if title.is_empty() || matches!(title, "N/A" | "—") {
                label.replace("{number}", number)
            } else {
                format!("{}: {}", label.replace("{number}", number), text(title)?)
            };
            let date = row["date"]
                .as_str()
                .and_then(|value| now_ms.and_then(|now| relative_date_ms(value, now)));
            data.push((
                format!("chapter:{s}/{c}"),
                u,
                title,
                number,
                row["group_name"]
                    .as_str()
                    .filter(|s| !s.trim().is_empty() && !matches!(*s, "N/A" | "—")),
                date,
            ));
        }
        let has_scanlator = data.iter().any(|row| row.4.is_some());
        let chapters = data
            .iter()
            .map(|(id, u, title, num, group, date)| {
                let mut c = Chapter::new(id.as_bytes(), owner.as_bytes(), title.as_bytes());
                c.url = Some(u.as_str().as_bytes());
                c.language = Some(b"en");
                c.scanlator = group.map(str::as_bytes).or(if has_scanlator {
                    Some(ZERO_WIDTH_SPACE)
                } else {
                    None
                });
                c.chapter_number = num
                    .parse::<usize>()
                    .ok()
                    .map(ChapterNumber::Integer)
                    .or_else(|| {
                        DecimalChapterNumber::new(num.as_bytes()).map(ChapterNumber::Decimal)
                    });
                c.updated_at_millis = *date;
                c
            })
            .collect::<Vec<_>>();
        // DESC is provider order across the whole catalogue. Do not derive reading
        // positions from display chapter numbers, which may repeat or be fractional.
        ChapterResponse::ordered(payload_buf(), req, ChapterOrder::NewestFirst, &chapters)
            .map_err(port::chapter_error)
    };
    go().map_err(|c| (c, port_catalog::failure(METADATA, req, c)))
}
fn pages(a: &Value) -> Result<Value> {
    let id = field(a, "chapterId")?;
    let (w, c) = chapter_key(id)?;
    if !a["mangaId"].is_null() && work(a)?.1 != w {
        return Err("invalid_request");
    };
    let cid = c.rsplit_once('-').ok_or("invalid_request")?.1;
    let r = api(&format!("auth/chapter-content?chapter_id={cid}"), None)?;
    if r["success"].as_bool() != Some(true) {
        return Err("chapter_unavailable");
    };
    let rows = r["images"].as_array().ok_or("chapter_unavailable")?;
    if rows.is_empty() {
        return Err("chapter_unavailable");
    };
    let mut seen = BTreeSet::new();
    let mut pages = Vec::new();
    for row in rows {
        let image = media(row.as_str().ok_or("parse_error")?, true)?;
        if seen.insert(image.as_str().to_string()) {
            let mut p = port::page(pages.len(), id, image);
            p["image"]["headers"] = json!({"Referer":SITE});
            pages.push(p);
        }
    }
    Ok(json!({"pages":pages}))
}
fn call(op: &str, r: &[u8], f: impl FnOnce(&Value) -> Result<Value>) -> u32 {
    let out = port::input(r).and_then(|v| f(&v["args"]));
    port_catalog::write_localized(METADATA, r, op, out)
}
fn run_get_manga_list(r: &[u8]) -> u32 {
    call("get_manga_list", r, |a| list(a, r, false))
}
fn run_search(r: &[u8]) -> u32 {
    call("search", r, |a| list(a, r, true))
}
fn run_get_manga(r: &[u8]) -> u32 {
    call("get_manga", r, detail)
}
fn run_get_pages(r: &[u8]) -> u32 {
    call("get_pages", r, pages)
}
fn run_get_image_request(r: &[u8]) -> u32 {
    call("get_image_request", r, |a| {
        let raw = field(a, "url")?;
        let u = media(raw, true).or_else(|_| media(raw, false))?;
        Ok(json!({"imageRequest":{"url":u.as_str(),"headers":{"Referer":SITE}}}))
    })
}
fn run_get_listings(r: &[u8]) -> u32 {
    call("get_listings", r, |_| {
        let l = Labels::new(METADATA, r)?;
        let mut listings = alloc::vec![
            json!({"id":"popular","name":l.text("listing.popular","Popular")?,"supportsPaging":true,"supportsFilters":false}),
            json!({"id":"latest","name":l.text("listing.latest","Latest updates")?,"supportsPaging":true,"supportsFilters":false}),
            json!({"id":"recent","name":l.text("option.sort.release_desc","Newest releases")?,"supportsPaging":true,"supportsFilters":false}),
            json!({"id":"completed","name":l.text("option.status.Completed","Completed")?,"supportsPaging":true,"supportsFilters":false}),
        ];
        for (kind, choices) in [("genre", GENRES), ("type", TYPES)] {
            for (id, name) in &choices[1..] {
                listings.push(json!({"id":format!("{kind}:{id}"),"name":l.text(&format!("option.{kind}.{id}"),name)?,
                    "supportsPaging":true,"supportsFilters":false}));
            }
        }
        Ok(json!({"listings":listings}))
    })
}
struct DynamicFilters {
    years: Vec<String>,
    statuses: Vec<String>,
    genres: Vec<(String, String)>,
}
fn parse_dynamic_filters(html: &str) -> Option<DynamicFilters> {
    let doc = Node::parse(html).ok()?;
    let mut years = Vec::new();
    for node in doc.all("button.year-btn").ok()? {
        let value = node.attr("data-value").ok()?;
        if value.is_empty() {
            continue;
        }
        if !digits(&value) || value.len() > 4 {
            return None;
        }
        let year: u32 = value.parse().ok()?;
        if year == 0 || year > 9999 {
            return None;
        }
        if years.len() >= MAX_DYNAMIC_YEARS {
            break;
        }
        years.push(year.to_string());
    }
    let mut statuses = Vec::new();
    for node in doc.all("button.status-btn").ok()? {
        let value = node.attr("data-value").ok()?;
        if value.is_empty() {
            continue;
        }
        if value.len() > 64 || value.bytes().any(|b| b < 32 || b == 127) {
            return None;
        }
        if statuses.len() >= MAX_DYNAMIC_STATUSES {
            break;
        }
        statuses.push(value);
    }
    let mut genres = Vec::new();
    for node in doc.all("button.genre-btn").ok()? {
        let value = node.attr("data-value").ok()?;
        if !digits(&value) || value.len() > 10 {
            return None;
        }
        let label = node.one("div")?.text().ok()?;
        if label.len() > 512 {
            return None;
        }
        let label = if label.is_empty() { value.clone() } else { label };
        if genres.len() >= MAX_DYNAMIC_GENRES {
            break;
        }
        genres.push((value, label));
    }
    if years.is_empty() && statuses.is_empty() && genres.is_empty() {
        return None;
    }
    Some(DynamicFilters {
        years,
        statuses,
        genres,
    })
}
fn fetch_dynamic_filters() -> Result<DynamicFilters> {
    let html = port::get(&format!("{SITE}browse"))?;
    parse_dynamic_filters(&html).ok_or("parse_error")
}
fn localized_select_options(l: &Labels, id: &str, opts: &[(&str, &str)]) -> Result<Vec<Value>> {
    let mut out = Vec::new();
    for (value, fallback) in opts {
        let label = l.text(&format!("option.{id}.{value}"), fallback)?;
        out.push(json!({"value": value, "label": label}));
    }
    Ok(out)
}
fn legacy_filters(l: &Labels) -> Result<Value> {
    let mut filters = Vec::new();
    for (id, opts) in [
        ("genre", GENRES),
        ("type", TYPES),
        ("status", STATUS),
        ("sort", SORT),
    ] {
        let options = opts
            .iter()
            .map(|(value, fallback)| {
                let label = l.text(&format!("option.{id}.{value}"), fallback)?;
                Ok(json!({"value": value, "label": label}))
            })
            .collect::<Result<Vec<_>>>()?;
        filters.push(json!({
            "type":"select","scope":"search","id":id,
            "name": l.text(&format!("filter.{id}"), id)?,
            "default": if id == "sort" { "post_desc" } else { "" },
            "options": options
        }));
    }
    Ok(json!({"filters":filters,"useSearchForFilters":false}))
}
fn modern_filters_schema(l: &Labels, dynamic: Option<&DynamicFilters>) -> Result<Value> {
    let mut filters: Vec<Value> = Vec::new();
    filters.push(json!({
        "id":"searchWithFilters","type":"boolean","scope":"search","default":false,
        "name": l.text("filter.searchWithFilters", "Apply filters to Text Search")?
    }));
    filters.push(json!({
        "id":"sort","type":"select","scope":"search","default":"post_desc",
        "name": l.text("filter.sort", "Sort order")?,
        "options": localized_select_options(l, "sort", SORT)?
    }));
    filters.push(json!({
        "id":"type","type":"select","scope":"search","default":"",
        "name": l.text("filter.type", "Comic type")?,
        "options": localized_select_options(l, "type", TYPES)?
    }));
    let mut status = json!({
        "id":"status","type":"select","scope":"search","default":"",
        "name": l.text("filter.status", "Publication status")?
    });
    if let Some(data) = dynamic {
        if !data.statuses.is_empty() {
            let mut options = Vec::new();
            options.push(json!({"value":"","label": l.text("option.status.", "Any")?}));
            for value in &data.statuses {
                options.push(json!({
                    "value": value,
                    "label": l.text(&format!("option.status.{value}"), value)?
                }));
            }
            status["options"] = json!(options);
        }
    }
    filters.push(status);
    let mut year = json!({
        "id":"year","type":"select","scope":"search","default":"",
        "name": l.text("filter.year", "Year")?
    });
    if let Some(data) = dynamic {
        if !data.years.is_empty() {
            let mut options = Vec::new();
            options.push(json!({"value":"","label": l.text("option.year.", "Any")?}));
            for value in &data.years {
                options.push(json!({"value": value, "label": value}));
            }
            year["options"] = json!(options);
        }
    }
    filters.push(year);
    let mut genre = json!({
        "id":"genre","type":"multiselect","scope":"search","default":[],
        "name": l.text("filter.genre", "Genre")?
    });
    if let Some(data) = dynamic {
        if !data.genres.is_empty() {
            let mut options = Vec::new();
            for (value, page_label) in &data.genres {
                options.push(json!({
                    "value": value,
                    "label": l.text(&format!("option.genre.{value}"), page_label)?
                }));
            }
            genre["options"] = json!(options);
        }
    }
    filters.push(genre);
    filters.push(json!({
        "id":"tagMatch","type":"select","scope":"search","default":"any",
        "name": l.text("filter.tagMatch", "Tag Match")?,
        "options": [
            {"value":"any","label": l.text("option.tagMatch.any", "Any")?},
            {"value":"all","label": l.text("option.tagMatch.all", "All")?}
        ]
    }));
    Ok(json!({"filters":filters,"useSearchForFilters":false,"supportsFilterFetching":true}))
}
fn run_get_filters(r: &[u8]) -> u32 {
    call("get_filters", r, |args| {
        let l = Labels::new(METADATA, r)?;
        if !modern_filter_features(r) {
            return legacy_filters(&l);
        }
        let fetch = args["fetchFilterData"].as_bool() == Some(true);
        let dynamic = if fetch { Some(fetch_dynamic_filters()?) } else { None };
        modern_filters_schema(&l, dynamic.as_ref())
    })
}
fn run_get_settings(r: &[u8]) -> u32 {
    call("get_settings", r, |_| Ok(json!({"settings":[]})))
}
fn run_get_home(r: &[u8]) -> u32 {
    call("get_home", r, |_| Err("not_implemented"))
}
fn write_chapter_failure((c, m): (&str, String)) -> u32 {
    write_error("get_chapters", c, &m)
}
koma_source_sdk::koma_source_exports!("mangataro-en", typed_chapters, write_chapter_failure);
