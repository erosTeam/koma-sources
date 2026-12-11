use super::port_support::{self as port, Node, Result};
use alloc::{format, string::ToString, vec::Vec};
use koma_source_sdk::{json_utils::request_page_number, source_protocol::feature};
use serde_json::{json, Value};
use url::Url;

const BASE: &str = "https://www.woimh.com";
const UA: &str = "Mozilla/5.0 (Linux; Android 13; Mobile) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36";
const TAGS: &[(&str, &str)] = &[
    ("", "全部"),
    ("恋爱", "恋爱"),
    ("古风", "古风"),
    ("校园", "校园"),
    ("奇幻", "奇幻"),
    ("大女主", "大女主"),
    ("治愈", "治愈"),
    ("穿越", "穿越"),
    ("励志", "励志"),
    ("爆笑", "爆笑"),
    ("萌系", "萌系"),
    ("玄幻", "玄幻"),
    ("日常", "日常"),
    ("都市", "都市"),
    ("彩虹", "彩虹"),
    ("灵异", "灵异"),
    ("悬疑", "悬疑"),
    ("少年", "少年"),
];
const AREAS: &[(&str, &str)] = &[
    ("", "全部"),
    ("1", "国产漫画"),
    ("2", "日本漫画"),
    ("3", "韩国漫画"),
    ("5", "欧美漫画"),
    ("7", "其他漫画"),
    ("8", "日韩小说"),
];
const STATES: &[(&str, &str)] = &[
    ("", "全部"),
    ("last", "最新"),
    ("0", "连载中"),
    ("1", "已完结"),
];

pub fn scoped(req: &[u8]) -> bool {
    feature(req, b"source_listing_filter_scope_v1")
        && feature(req, b"source_filter_scope_header_v1")
}
pub fn listings(req: &[u8]) -> Value {
    if scoped(req) {
        json!({"listings":[
            {"id":"popular","name":"人气榜","supportsPaging":false,"supportsFilters":false},
            {"id":"latest","name":"最近更新","supportsPaging":true,"supportsFilters":false},
            {"id":"rank_new","name":"新番榜","supportsPaging":false,"supportsFilters":false},
            {"id":"rank_completed","name":"完结榜","supportsPaging":false,"supportsFilters":false},
            {"id":"category","name":"漫画分类","supportsPaging":true,"supportsFilters":true}]})
    } else {
        json!({"listings":[{"id":"popular","name":"热门","supportsPaging":false,"supportsFilters":false},{"id":"latest","name":"最近更新","supportsPaging":true,"supportsFilters":false}]})
    }
}
pub fn filters(req: &[u8]) -> Value {
    if scoped(req) {
        json!({"useSearchForFilters":false,"filters":[port::select("category","题材","browse",TAGS),port::select("area","地区","browse",AREAS),port::select("state","进度与更新","browse",STATES)]})
    } else {
        json!({"useSearchForFilters":false,"filters":[]})
    }
}

fn add_text(info: &mut Vec<Value>, node: Option<Node>) -> Result<()> {
    if let Some(node) = node {
        let s = node.text()?;
        if !s.is_empty() && s.len() <= 512 {
            info.push(json!({"type":"text","text":s}));
        }
    }
    Ok(())
}
fn card(
    loc: &Url,
    link: &Node,
    container: &Node,
    titled: bool,
    rich: bool,
    kind: &str,
) -> Result<Value> {
    let raw = link.attr("href")?;
    let id = raw
        .strip_prefix("/book/")
        .filter(|s| {
            !s.is_empty()
                && s.len() <= 100
                && s.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        })
        .ok_or("parse_error")?;
    let path = format!("/book/{id}");
    let title = if titled {
        link.attr("title").unwrap_or_default()
    } else {
        link.text()?
    };
    if title.is_empty() {
        return Err("parse_error");
    }
    let mut item = json!({"id":path,"title":title,"links":[{"kind":"source","url":port::absolute(loc.as_str(),&path)?.as_str()}]});
    if let Some(img) = container.one("img") {
        if let Ok(mut url) =
            port::absolute(loc.as_str(), &img.attr("data-original").unwrap_or_default())
        {
            // `/rank` emits `pic.woimh.com` (CF 403 challenge), while `/booklist`
            // serves the same `/book/<id>/cover.jpg/0` assets from `tu.petatt.cn`.
            if url.host_str() == Some("pic.woimh.com") && url.path().starts_with("/book/") {
                let _ = url.set_host(Some("tu.petatt.cn"));
            }
            item["cover"] = json!({"kind":"url","url":url.as_str()});
        }
    }
    if rich {
        let mut info = Vec::new();
        match kind {
            "category" => add_text(&mut info, container.one(".manga-list-2-tip"))?,
            "search" => {
                add_text(&mut info, container.one(".book-list-info-bottom-item"))?;
                add_text(
                    &mut info,
                    container.one(".book-list-info-bottom-right-font"),
                )?;
            }
            _ => add_text(&mut info, container.one(".rank-list-info-right-subtitle"))?,
        }
        if !info.is_empty() {
            item["listInfo"] = json!(info);
        }
    }
    Ok(item)
}
pub fn list(req: &[u8], args: &Value, search: bool) -> Result<Value> {
    let keyword = args["query"].as_str().unwrap_or("").trim();
    let listing = args["listingId"].as_str().unwrap_or("popular");
    let page = request_page_number(req);
    let rich = feature(req, b"source_manga_list_info_v1");
    let mut url = Url::parse(BASE).map_err(|_| "parse_error")?;
    // A partial host may support summaries without scoped filters. Preserve the
    // original adapter's filter routing in that case, including popular fallback.
    let (tag, area, state) = if !scoped(req) || listing == "category" {
        (
            port::filter(args, "category", TAGS)?,
            port::filter(args, "area", AREAS)?,
            port::filter(args, "state", STATES)?,
        )
    } else {
        ("", "", "")
    };
    let unfiltered = tag.is_empty() && area.is_empty() && state.is_empty();
    let kind;
    if search && !keyword.is_empty() {
        kind = "search";
        url.set_path("/search");
        url.query_pairs_mut().append_pair("keyword", keyword);
    } else if !search
        && (matches!(listing, "rank_new" | "rank_completed")
            || (listing == "popular" && (scoped(req) || unfiltered)))
    {
        kind = "rank";
        url.set_path("/rank");
    } else {
        kind = "category";
        url.set_path("/booklist");
        // The site uses one mutually exclusive latest/status selector.
        let latest = state == "last" || (listing == "latest" && !search && state.is_empty());
        let mut q = url.query_pairs_mut();
        q.append_pair("tag", if tag.is_empty() { "全部" } else { tag })
            .append_pair("area", if area.is_empty() { "-1" } else { area })
            .append_pair(
                "end",
                if state.is_empty() || latest {
                    "-1"
                } else {
                    state
                },
            );
        if latest {
            q.append_pair("last", "1");
        }
        q.append_pair("page", &page.to_string());
    }
    let html = port::request(
        url.as_str(),
        "GET",
        json!({"Accept":"text/html","User-Agent":UA}),
        None,
    )?;
    let doc = Node::parse(&html)?;
    let mut items = Vec::new();
    match kind {
        "search" => {
            for node in doc.all("ul.book-list > li")? {
                if let Some(link) = node.one("div.book-list-cover a[href]") {
                    items.push(card(&url, &link, &node, true, rich, kind)?);
                }
            }
        }
        "rank" => {
            let selector = match listing {
                "rank_new" => "#rankList_1 > a[href]",
                "rank_completed" => "#rankList_3 > a[href]",
                _ => "#rankList_2 > a[href]",
            };
            for link in doc.all(selector)? {
                items.push(card(&url, &link, &link, true, rich, kind)?);
            }
        }
        _ => {
            for node in doc.all("ul.manga-list-2 li")? {
                if let Some(link) = node.one("p.manga-list-2-title a") {
                    items.push(card(&url, &link, &node, false, rich, kind)?);
                }
            }
        }
    }
    if kind != "search"
        && items.is_empty()
        && doc
            .one("ul.manga-list-2, #rankList_1, #rankList_2, #rankList_3")
            .is_none()
    {
        return Err("parse_error");
    }
    let next = kind == "category" && doc.one("a.paginate-btn[title='下一页']").is_some();
    Ok(port::items(
        items,
        if next { page.checked_add(1) } else { None },
    ))
}
