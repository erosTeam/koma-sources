//! Shonen Jump+ magazine aggregates and their anonymous issue viewers.

use alloc::{collections::BTreeSet, format, string::String, vec::Vec};
use koma_source_sdk::{
    chapters::{Chapter, ChapterPage, ChapterPlacement, ChapterResult, GroupedChapters},
    host, source_protocol,
};
use serde_json::{json, Value};
use url::Url;

use crate::{giga, payload_buf, port, SITE, VIEWER};
use port::{Node, Result};

pub const WORK_PREFIX: &str = "jump:magazine:";
const KIND: &str = "magazine";
const DESKTOP_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36";

pub struct Magazine {
    id: &'static str,
    title: &'static str,
}

const MAGAZINES: &[Magazine] = &[
    Magazine {
        id: "13933686331636289886",
        title: "週刊少年ジャンプ",
    },
    Magazine {
        id: "3270296674393059011",
        title: "ジャンプSQ.",
    },
    Magazine {
        id: "3270296674393024344",
        title: "ウルトラジャンプ",
    },
];

pub fn is_issue_key(key: &str) -> bool {
    key.split(':').nth(1) == Some(KIND)
}

fn magazine(id: &str) -> Result<&'static Magazine> {
    MAGAZINES
        .iter()
        .find(|entry| entry.id == id)
        .ok_or("invalid_request")
}

fn issue_url(id: &str) -> String {
    format!("{SITE}/magazine/{id}")
}

fn catalog(id: &str, offset: u32) -> Result<Vec<Value>> {
    let body = port::request(
        &format!("{SITE}/api/viewer/pagination_readable_products?type=magazine&aggregate_id={id}&sort_order=desc&offset={offset}"),
        "GET",
        json!({"Accept":"application/json","Referer":format!("{SITE}/"),"X-Requested-With":"XMLHttpRequest"}),
        None,
    )?;
    let rows: Vec<Value> = serde_json::from_str(&body).map_err(|_| "parse_error")?;
    if rows.len() > 100 {
        return Err("parse_error");
    }
    Ok(rows)
}

fn issue_id(row: &Value) -> Result<&str> {
    let id = row["readable_product_id"]
        .as_str()
        .filter(|id| giga::id(id))
        .ok_or("parse_error")?;
    if row["viewer_uri"].as_str() != Some(issue_url(id).as_str()) {
        return Err("parse_error");
    }
    Ok(id)
}

fn latest_item(entry: &Magazine) -> Result<Option<Value>> {
    let rows = catalog(entry.id, 0)?;
    let Some(latest) = rows.first() else {
        return Ok(None);
    };
    // A sale-only issue can still represent the magazine in Browse.
    let url = issue_url(issue_id(latest)?);
    Ok(Some(json!({
        "id":format!("{WORK_PREFIX}{}", entry.id),
        "title":entry.title, "language":"ja",
        "cover":VIEWER.thumbnail(latest["thumbnail_uri"].as_str())?,
        "url":url, "links":[{"kind":"source","url":url}]
    })))
}

pub fn listings(cursor: &Value) -> Result<Value> {
    if !cursor.is_null() {
        return Err("invalid_request");
    }
    let mut items = Vec::new();
    for entry in MAGAZINES {
        if let Some(item) = latest_item(entry)? {
            items.push(item);
        }
    }
    Ok(port::items(items, None))
}

pub fn detail(aggregate: &str) -> Result<Value> {
    let mut item = latest_item(magazine(aggregate)?)?.ok_or("not_found")?;
    item["tags"] = json!(["Manga"]);
    Ok(json!({"manga":item}))
}

pub fn chapters(
    request: &[u8],
    input: &Value,
    aggregate: &str,
) -> ChapterResult<'static, &'static str> {
    let entry = magazine(aggregate)?;
    let args = &input["args"];
    let work = format!("{WORK_PREFIX}{aggregate}");
    let exact = args["chapterId"].as_str();
    let continuation = args["page"]["cursor"].as_str();
    let (offset, width, anchor) = if args["page"]["cursor"].is_null() {
        (0, 0, None)
    } else {
        let mut fields = continuation.ok_or("invalid_request")?.split(':');
        let scope = fields.next();
        let offset = fields
            .next()
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|n| *n > 0)
            .ok_or("invalid_request")?;
        let width = fields
            .next()
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|n| (1..=100).contains(n))
            .ok_or("invalid_request")?;
        let anchor = fields
            .next()
            .filter(|s| giga::id(s))
            .ok_or("invalid_request")?;
        if scope != Some(aggregate) || fields.next().is_some() {
            return Err("invalid_request");
        }
        (offset, width, Some(anchor))
    };

    // Overlap the previous issue across host pages. A shifted archive must
    // fail explicitly instead of silently dropping an issue during refresh.
    let mut rows = catalog(aggregate, offset.saturating_sub(1))?;
    let mut more = !rows.is_empty();
    let mut width = width;
    let mut begin = 0;
    if let Some(anchor) = anchor {
        let previous = rows.first().ok_or("catalog_changed")?;
        if issue_id(previous)? != anchor {
            return Err("catalog_changed");
        }
        if width == 1 {
            rows = catalog(aggregate, offset)?;
            more = rows.len() >= width;
        } else {
            more = rows.len() >= width;
            begin = 1;
        }
    } else {
        width = rows.len();
    }

    let mut output = GroupedChapters::new(payload_buf(), request).map_err(port::chapter_error)?;
    let mut seen = BTreeSet::new();
    seen.extend(anchor);
    let mut last = "";
    for (index, row) in rows[begin..].iter().enumerate() {
        if host::check_cancel() {
            return Err("cancelled");
        }
        let id = issue_id(row)?;
        if !seen.insert(id) {
            return Err("catalog_changed");
        }
        last = id;
        let purchase = &row["purchase_info"];
        match (
            purchase["can_read"].as_bool(),
            purchase["unavailable"].as_bool(),
        ) {
            (Some(true), Some(false)) => {}
            // Magazine archives are sold by issue. Match upstream and expose
            // only the issues readable to an anonymous request, in every host.
            (Some(_), Some(true)) | (Some(false), Some(false)) => continue,
            _ => return Err("parse_error"),
        }
        let chapter_id = format!("{}{aggregate}:magazine:{id}", VIEWER.chapter_prefix);
        if exact.is_some_and(|exact| exact != chapter_id) {
            continue;
        }
        let raw = row["title"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .ok_or("parse_error")?;
        let title = raw
            .strip_prefix(entry.title)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(raw);
        let url = issue_url(id);
        let mut chapter = Chapter::new(chapter_id.as_bytes(), work.as_bytes(), title.as_bytes());
        chapter.url = Some(url.as_bytes());
        chapter.language = Some(b"ja");
        chapter.published_at = row["display_open_at"].as_str().map(str::as_bytes);
        chapter.locked = Some(false);
        let rank = offset.checked_add(index as u32).ok_or("catalog_changed")?;
        output
            .push(
                chapter,
                ChapterPlacement::InGroup {
                    group: b"magazine",
                    position: u64::from(u32::MAX - rank),
                },
            )
            .map_err(port::chapter_error)?;
        if exact.is_some() {
            return output
                .finish(ChapterPage::Complete)
                .map_err(port::chapter_error);
        }
    }
    let cursor;
    let page = if more {
        let next = offset
            .checked_add((rows.len() - begin) as u32)
            .ok_or("catalog_changed")?;
        cursor = format!("{aggregate}:{next}:{width}:{last}");
        ChapterPage::NextCursor(cursor.as_bytes())
    } else {
        ChapterPage::Complete
    };
    output.finish(page).map_err(port::chapter_error)
}

fn identity(key: &str) -> Result<(&str, &str)> {
    let (aggregate, issue) = key.split_once(":magazine:").ok_or("invalid_request")?;
    magazine(aggregate)?;
    if !giga::id(issue) {
        return Err("invalid_request");
    }
    Ok((aggregate, issue))
}

fn issue_viewer(aggregate: &str, id: &str) -> Result<Value> {
    let url = issue_url(id);
    let body = port::request(
        &url,
        "GET",
        json!({"Accept":"text/html","User-Agent":DESKTOP_UA}),
        None,
    )?;
    let doc = Node::parse(&body)?;
    let archive =
        doc.require(".js-readable-products-pagination[data-type=magazine][data-aggregate-id]")?;
    if archive.attr("data-aggregate-id")? != aggregate {
        return Err("parse_error");
    }
    let data = doc
        .require("script#episode-json[data-value]")?
        .attr_bounded("data-value", 1024 * 1024)?;
    let mut config: Value = serde_json::from_str(&data).map_err(|_| "parse_error")?;
    let product = &mut config["readableProduct"];
    if product["id"].as_str() != Some(id)
        || product["typeName"].as_str() != Some(KIND)
        || product["permalink"].as_str() != Some(url.as_str())
    {
        return Err("parse_error");
    }
    // Use the same anonymous full-reader gate as episodes. A preview or
    // purchase page may carry images while the issue itself is locked.
    if product["isPublic"].as_bool() != Some(true) {
        return Err("chapter_locked");
    }
    let structure = product["pageStructure"].take();
    if !structure.is_object() {
        return Err("chapter_unavailable");
    }
    Ok(structure)
}

fn issue_image(raw: &str) -> Result<Url> {
    let url = port::absolute(SITE, raw)?;
    if url.origin().ascii_serialization() != format!("https://{}", VIEWER.page_host)
        || url.fragment().is_some()
        || !url.path().starts_with("/public/page/")
    {
        return Err("parse_error");
    }
    Ok(url)
}

fn readable_pages(structure: &Value) -> Result<(Vec<&str>, &str, bool)> {
    let rows = structure["pages"].as_array().ok_or("chapter_unavailable")?;
    // Magazine publisher layouts include image-bearing pages of other types.
    let pages: Vec<_> = rows
        .iter()
        .filter_map(|row| row["src"].as_str())
        .filter(|src| !src.is_empty())
        .collect();
    if pages.is_empty() {
        return Err("chapter_unavailable");
    }
    let direction = structure["readingDirection"]
        .as_str()
        .filter(|value| matches!(*value, "rtl" | "ltr" | "ttb"))
        .ok_or("parse_error")?;
    let baku = match structure["choJuGiga"].as_str() {
        Some("baku") => true,
        Some("none" | "") => false,
        _ => return Err("unsupported_scramble"),
    };
    Ok((pages, direction, baku))
}

pub fn pages(chapter: &str, key: &str) -> Result<Value> {
    let (aggregate, issue) = identity(key)?;
    let structure = issue_viewer(aggregate, issue)?;
    let (pages, direction, _) = readable_pages(&structure)?;
    let pages = pages
        .into_iter()
        .enumerate()
        .map(|(index, raw)| {
            let url = issue_image(raw)?;
            Ok(json!({
                "id":format!("{}{key}:{index}", VIEWER.page_prefix), "index":index,
                "image":{"kind":"url","url":url.as_str()}
            }))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({"chapterId":chapter,"pages":pages,"readingDirection":direction}))
}

pub fn image_request(request: &[u8], input: &Value, key: &str) -> Result<Value> {
    let (identity_key, index) = key.rsplit_once(':').ok_or("invalid_request")?;
    let (aggregate, issue) = identity(identity_key)?;
    let index = index.parse::<usize>().map_err(|_| "invalid_request")?;
    let url = issue_image(input["args"]["url"].as_str().ok_or("invalid_request")?)?;
    let structure = issue_viewer(aggregate, issue)?;
    let (pages, _, baku) = readable_pages(&structure)?;
    let current = pages.get(index).ok_or("page_unavailable")?;
    if issue_image(current)? != url {
        return Err("page_unavailable");
    }
    let mut result =
        json!({"imageRequest":{"url":url.as_str(),"headers":{"Referer":issue_url(issue)}}});
    if baku {
        if !source_protocol::feature(request, b"source_required_image_decode_wasm_v1") {
            return Err("host_feature_required");
        }
        result["requiredImageDecode"] =
            json!({"kind":"wasm_image_v1","pixels":r#"{"mode":"baku"}"#});
    }
    Ok(result)
}
