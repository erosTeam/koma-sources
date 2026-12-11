#![no_std]
extern crate alloc;

use koma_source_sdk::source::{SourceCapabilities, SourceInfo};

const SITE: Site = Site(mmlook::Site {
    desktop: "http://www.rumanhua2.com",
    mobile: "http://m.rumanhua2.com",
    legacy_work_id: true,
});

struct Site(mmlook::Site);

impl core::ops::Deref for Site {
    type Target = mmlook::Site;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use port_support::{Node, Result};
use serde_json::{json, Value};

const CATEGORIES: &[(&str, &str)] = &[
    ("1", "冒险"),
    ("2", "热血"),
    ("3", "都市"),
    ("4", "玄幻"),
    ("5", "悬疑"),
    ("6", "耽美"),
    ("7", "恋爱"),
    ("8", "生活"),
    ("9", "搞笑"),
    ("10", "穿越"),
    ("11", "修真"),
    ("12", "后宫"),
    ("13", "女主"),
    ("14", "古风"),
    ("15", "连载"),
    ("16", "完结"),
];

fn category_browse_supported(request: &[u8]) -> bool {
    koma_source_sdk::source_protocol::feature(request, b"source_listing_filter_scope_v1")
        && koma_source_sdk::source_protocol::feature(request, b"source_filter_scope_header_v1")
}

impl Site {
    fn dispatch(&self, operation: &str, request: &[u8]) -> Result<Value> {
        match operation {
            "get_listings" => {
                port_support::input(request)?;
                // Keep the historic popular label and ID for the provider's 精品榜.
                // A second entry for rank/1 would lead to the same results.
                let mut listings = Vec::new();
                for (id, name) in [
                    ("popular", "热门"),
                    ("latest", "最近更新"),
                    ("rank2", "人气榜"),
                    ("rank3", "推荐榜"),
                    ("rank4", "黑马榜"),
                    ("rank6", "新漫画"),
                ] {
                    listings.push(
                        json!({"id":id,"name":name,"supportsPaging":false,"supportsFilters":false}),
                    );
                }
                if category_browse_supported(request) {
                    listings.push(json!({"id":"category","name":"漫画分类","supportsPaging":false,"supportsFilters":true}));
                }
                Ok(json!({"listings":listings}))
            }
            "get_filters" => {
                port_support::input(request)?;
                if category_browse_supported(request) {
                    let mut category =
                        port_support::select("category", "分类", "browse", CATEGORIES);
                    category["default"] = json!("1");
                    Ok(json!({"useSearchForFilters":false,"filters":[category]}))
                } else {
                    Ok(json!({"useSearchForFilters":false,"filters":[]}))
                }
            }
            "get_manga_list" | "search" => self.listing(operation, request),
            _ => self.0.dispatch(operation, request),
        }
    }

    fn listing(&self, operation: &str, request: &[u8]) -> Result<Value> {
        let input = port_support::input(request)?;
        let args = &input["args"];
        // MMLook's actual ranking, category and search routes are single-page.
        // A cursor cannot safely be interpreted as another page or route.
        if !args["page"]["cursor"].is_null() {
            return Err("invalid_request");
        }
        let query = args["query"].as_str().unwrap_or("").trim();
        let search_text = operation == "search" && !query.is_empty();
        let body = if search_text {
            let keyword: String = query.chars().take(12).collect();
            let form: String = url::form_urlencoded::Serializer::new(String::new())
                .append_pair("k", &keyword)
                .finish();
            port_support::request(
                &format!("{}/s", self.desktop),
                "POST",
                json!({"Referer":self.desktop,"Content-Type":"application/x-www-form-urlencoded","Accept":"text/html"}),
                Some(&form),
            )?
        } else {
            let category_browse = operation == "get_manga_list"
                && args["listingId"] == "category"
                && category_browse_supported(request);
            let path = if category_browse {
                let selected = port_support::filter(args, "category", CATEGORIES)?;
                let category = if selected.is_empty() { "1" } else { selected };
                format!("/sort/{category}")
            } else {
                let rank = if operation == "search" {
                    "1"
                } else {
                    match args["listingId"].as_str().unwrap_or("popular") {
                        "popular" => "1",
                        "rank2" => "2",
                        "rank3" => "3",
                        "rank4" => "4",
                        "latest" => "5",
                        "rank6" => "6",
                        _ => return Err("invalid_request"),
                    }
                };
                format!("/rank/{rank}")
            };
            port_support::get(&format!("{}{path}", self.desktop))?
        };
        let document = Node::parse(&body)?;
        let desktop = url::Url::parse(self.desktop).map_err(|_| "parse_error")?;
        let mobile = url::Url::parse(self.mobile).map_err(|_| "parse_error")?;
        let mut items = Vec::new();
        for entry in document.all(if search_text {
            ".item-data > div"
        } else {
            ".likedata"
        })? {
            let link = entry.require("a[href]")?.attr("href")?;
            let url = port_support::absolute(self.desktop, &link)?;
            let slug = url.path().trim_matches('/');
            if slug.is_empty()
                || slug.len() > 64
                || !slug.bytes().all(|b| b.is_ascii_alphanumeric())
                || (url.host_str() != desktop.host_str() && url.host_str() != mobile.host_str())
            {
                return Err("parse_error");
            }
            let title = entry
                .require(if search_text {
                    ".e-title, .title"
                } else {
                    ".le-t"
                })?
                .text()?;
            let author = entry
                .one(if search_text { ".tip" } else { ".likeinfo > p" })
                .map(|n| n.text())
                .transpose()?
                .unwrap_or_default();
            let mut item = json!({"id":format!("/{slug}/"),"title":title,"authors":[author.trim_start_matches("作者：")],
                "links":[{"kind":"source","url":format!("{}/{slug}/",self.mobile)}]});
            if let Some(image) = entry.one("img") {
                let raw = image.attr("data-src").unwrap_or_default();
                if !raw.trim().is_empty() {
                    item["cover"] = json!({"kind":"url","url":port_support::absolute(self.desktop,&raw)?.as_str()});
                }
            }
            if let Some(desc) = entry.one(".le-j") {
                item["description"] = json!(desc.text()?);
            }
            if koma_source_sdk::source_protocol::feature(
                request,
                koma_source_sdk::list_info::HOST_FEATURE,
            ) {
                let chapter = if search_text {
                    None
                } else {
                    let mut found = None;
                    for node in entry.all(".likeinfo > p")? {
                        if let Ok(text) = node.text() {
                            if let Some(value) = text.strip_prefix("最新：") {
                                found = Some(value.trim().to_string());
                                break;
                            }
                        }
                    }
                    found
                };
                if let Some(chapter) = chapter {
                    let chapter = chapter.trim();
                    if !chapter.is_empty() && chapter.len() <= 508 {
                        // Explicit listInfo replaces the host's author fallback; keep
                        // the existing author alongside the new chapter summary.
                        let mut info =
                            alloc::vec![json!({"type":"text","text":format!("▤ {chapter}")})];
                        let author = author.trim_start_matches("作者：").trim();
                        if !author.is_empty() && author.len() <= 512 {
                            info.push(json!({"type":"text","text":author}));
                        }
                        item["listInfo"] = json!(info);
                    }
                }
            }
            items.push(item);
        }
        Ok(port_support::items(items, None))
    }
    fn chapters(
        &self,
        request: &[u8],
    ) -> koma_source_sdk::chapters::ChapterResult<'static, &'static str> {
        self.0.chapters(request)
    }
}

const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.rumanhua.koma",
    name: "如漫画",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "zh",
    author: "erosTeam",
    description: "國內玄幻與都市題材中文網路漫畫站點（rumanhua2.com，支援原站章節評論），匯集長篇連載與節奏輕快的短篇漫畫。",
    content_rating: "safe",
};

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

#[path = "../../mmlook.rs"]
mod mmlook;
#[path = "../../port_support.rs"]
mod port_support;

const SOURCE_CAPS: SourceCapabilities = mmlook::CAPABILITIES;
koma_source_sdk::koma_source_buffers! {
    payload: 1024 * 1024,
    http_out: 4 * 1024 * 1024,
    body: 3 * 1024 * 1024,
    http_req: 4096,
    scratch: 8192,
}
koma_source_sdk::koma_source_helpers!();
mmlook::operations!("rumanhua");

mod comments;
koma_source_sdk::koma_source_comments_export!(comments::run);
