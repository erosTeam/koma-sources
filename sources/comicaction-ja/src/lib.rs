#![no_std]
extern crate alloc;

use alloc::{collections::BTreeSet, format, string::String, vec::Vec};
use base64::{engine::general_purpose::STANDARD, Engine};
use koma_source_sdk::source::{SourceCapabilities, SourceInfo};
use serde_json::{json, Map, Value};

#[path = "../../gigaviewer.rs"]
mod giga;
#[path = "../../gigaviewer_browse.rs"]
#[allow(dead_code, unused_imports, unused_macros)]
mod giga_browse;
#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
#[path = "../../port_catalog.rs"]
mod port_catalog;
use giga_browse::{Collection, Sort};
use port::Result;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const METADATA: &[u8] = include_bytes!("../metadata.json");
const VIEWER: giga::Site = giga::Site {
    origin: "https://comic-action.com",
    page_host: "cdn-img.comic-action.com",
    cover_hosts: &["cdn-img.comic-action.com"],
    work_prefix: "comicaction:",
    chapter_prefix: "comicaction-ch:",
    page_prefix: "comicaction-page:",
    metadata: METADATA,
    lock_unavailable_titles: true,
};
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.comicaction.ja.koma",
    name: "webアクション",
    language: "ja",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    description: "webアクションは双葉社の公式ウェブ漫画サイト。『漫画アクション』の連載作品のほか、ウェブ発のオリジナル連載や読み切りを掲載する。",
    author: "Koma source contributors",
    content_rating: "mixed",
};
const SOURCE_CAPS: SourceCapabilities = SourceCapabilities {
    search: true,
    manga_detail: true,
    chapters: true,
    pages: true,
    listings: true,
    manga_list: true,
    filters: false,
    settings: true,
    home: false,
    credentials: false,
    image_request: true,
};
koma_source_sdk::koma_source_buffers! {
    payload: 512 * 1024, http_out: 8 * 1024 * 1024, body: 4 * 1024 * 1024,
    http_req: 4096, scratch: 8192,
}
koma_source_sdk::koma_source_helpers!();

// Keep the pinned upstream collection IDs, including empty legacy groups.
const COLLECTIONS: &[Collection] = &[
    (
        "serial",
        &[
            "14079602755641808866",
            "14079602755641808844",
            "14079602755641808862",
            "14079602755641808870",
            "14079602755641808869",
            "14079602755641808856",
            "14079602755641808865",
            "14079602755641808871",
            "10834108156759733726",
        ],
    ),
    ("magazine", &["10834108156759733716"]),
    ("oneshot", &["10834108156759733722"]),
    ("campaign", &["10834108156759733723"]),
];
const LISTINGS: &[&str] = &["popular", "latest", "oneshot", "magazine", "campaign"];

fn readable_date(value: &str) -> Option<&str> {
    let date = value.get(..10)?;
    let bytes = date.as_bytes();
    if bytes.len() != 10
        || !bytes[..4].iter().all(u8::is_ascii_digit)
        || bytes[4] != b'-'
        || !bytes[5..7].iter().all(u8::is_ascii_digit)
        || bytes[7] != b'-'
        || !bytes[8..10].iter().all(u8::is_ascii_digit)
        || (value.len() > 10 && value.as_bytes().get(10) != Some(&b'T'))
    {
        return None;
    }
    Some(date)
}
fn collection_with_info(ids: &[&str], sort: Sort, request: &[u8]) -> Result<Vec<Value>> {
    // Preserve the shared query and legacy card payload unless listInfo was negotiated.
    if !koma_source_sdk::source_protocol::feature(request, koma_source_sdk::list_info::HOST_FEATURE)
    {
        return giga_browse::collection(&VIEWER, ids, sort);
    }

    match collection_with_optional_info(ids, sort) {
        Ok(items) => Ok(items),
        Err("upstream_error" | "parse_error" | "client_error" | "server_error" | "http_error") => {
            giga_browse::collection(&VIEWER, ids, sort)
        }
        Err(error) => Err(error),
    }
}

fn collection_with_optional_info(ids: &[&str], sort: Sort) -> Result<Vec<Value>> {
    let mut fields = String::new();
    let mut params = Vec::new();
    let mut variables = Map::new();
    let series_fields = giga::SERIES_FIELDS;
    for (index, id) in ids.iter().enumerate() {
        let key = format!("id{index}");
        let node = if id.contains(':') {
            String::from(*id)
        } else {
            format!("SerialGroup:{id}")
        };
        variables.insert(key.clone(), json!(STANDARD.encode(node)));
        params.push(format!("${key}:ID!"));
        fields.push_str(&format!("{key}:node(id:${key}){{...Collection}} "));
    }
    let data = VIEWER.graphql(json!({
        "query":format!("query Collection({}){{{fields}}}
            fragment Collection on Node {{
                ... on SerialGroup {{ series {{ edges {{ node {{ ...Entry }} }} }} }}
                ... on Genre {{ series {{ edges {{ node {{ ...Entry }} }} }} }}
            }}
            fragment Entry on Series {{ {series_fields} likeCount author{{name}} latestEpisode{{title publishedAt}} }}",params.join(",")),
        "variables":variables
    }))?;

    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for index in 0..ids.len() {
        for node in giga_browse::edges(&data[format!("id{index}")]["series"])? {
            if let Some(series) = giga::Series::read(node)? {
                if seen.insert(series.id) {
                    rows.push((series, node));
                }
            }
        }
    }
    match sort {
        Sort::Site => (),
        Sort::Likes => rows.sort_by(|(_, node), (_, other)| {
            other["likeCount"]
                .as_u64()
                .unwrap_or(0)
                .cmp(&node["likeCount"].as_u64().unwrap_or(0))
        }),
        Sort::Published => rows.sort_by(|(_, node), (_, other)| {
            other["latestEpisode"]["publishedAt"]
                .as_str()
                .cmp(&node["latestEpisode"]["publishedAt"].as_str())
        }),
    }
    rows.iter()
        .map(|(series, node)| {
            let mut item = VIEWER.series_item(series)?;
            if let Some(author) = node["author"]["name"]
                .as_str()
                .filter(|author| !author.trim().is_empty() && author.len() <= 512)
            {
                item["authors"] = json!([author]);
            }
            let mut info = Vec::new();
            if let Some(chapter) = node["latestEpisode"]["title"].as_str().filter(|title| {
                !title.trim().is_empty() && title.len() <= 508 && *title != series.title
            }) {
                info.push(json!({"type":"text","text":format!("▤ {chapter}")}));
            }
            if let Some(updated) = node["latestEpisode"]["publishedAt"]
                .as_str()
                .and_then(readable_date)
            {
                info.push(json!({"type":"text","text":format!("◷ {updated}")}));
            }
            if !info.is_empty() {
                item["listInfo"] = json!(info);
            }
            Ok(item)
        })
        .collect()
}

fn listing(args: &Value, request: &[u8]) -> Result<Vec<Value>> {
    let (ids, sort) = match args["listingId"].as_str().unwrap_or("popular") {
        "popular" => (giga_browse::selected(args, COLLECTIONS)?, Sort::Likes),
        "latest" => (giga_browse::selected(args, COLLECTIONS)?, Sort::Published),
        "oneshot" => (COLLECTIONS[2].1, Sort::Site),
        "magazine" => (COLLECTIONS[1].1, Sort::Site),
        "campaign" => (COLLECTIONS[3].1, Sort::Site),
        _ => return Err("invalid_request"),
    };
    collection_with_info(ids, sort, request)
}
mod browse {
    use super::{
        collection_with_info, giga, giga_browse, port_catalog::Labels, Collection, Result, Sort,
        Value,
    };
    pub(crate) use giga_browse::{page, settings};

    pub(crate) fn search(
        site: &giga::Site,
        args: &Value,
        collections: &[Collection],
        request: &[u8],
    ) -> Result<Value> {
        let query = args["query"].as_str().unwrap_or("").trim();
        if query.is_empty() {
            let ids = giga_browse::selected(args, collections)?;
            return page(
                collection_with_info(ids, Sort::Site, request)?,
                &args["page"]["cursor"],
            );
        }
        if !args["page"]["cursor"].is_null() {
            return Err("invalid_request");
        }
        site.search(query)
    }

    pub(crate) fn listings(labels: &Labels<'_>, ids: &[&str]) -> Result<Value> {
        let mut result = giga_browse::listings(labels, ids)?;
        if let Some(rows) = result["listings"].as_array_mut() {
            for row in rows {
                row["supportsFilters"] = Value::Bool(false);
            }
        }
        Ok(result)
    }

    // GigaViewer collections are used by browse and empty-query search only.
    // Keep accepting legacy requests without presenting a no-op keyword filter.
    pub(crate) fn filters(_: &Labels<'_>, _: &[Collection]) -> Result<Value> {
        Ok(serde_json::json!({"filters":[],"useSearchForFilters":false}))
    }
}

// The shared export macro does not pass the raw request into list construction.
// This source-local adapter preserves that dispatch contract and forwards it only
// to negotiate listInfo without changing legacy card fields.
macro_rules! comicaction_exports {
    ($name:literal) => {
        use koma_source_sdk::chapters::ChapterResult;
        use port_catalog::Labels;

        fn dispatch(
            operation: &str,
            request: &[u8],
            f: impl FnOnce(&Value) -> Result<Value>,
        ) -> u32 {
            port_catalog::write_localized(
                METADATA,
                request,
                operation,
                port::input(request).and_then(|input| f(&input)),
            )
        }
        fn run_search(req: &[u8]) -> u32 {
            dispatch("search", req, |input| {
                browse::search(&VIEWER, &input["args"], COLLECTIONS, req)
            })
        }
        fn run_get_manga_list(req: &[u8]) -> u32 {
            dispatch("get_manga_list", req, |input| {
                let args = &input["args"];
                browse::page(listing(args, req)?, &args["page"]["cursor"])
            })
        }
        fn run_get_manga(req: &[u8]) -> u32 {
            dispatch("get_manga", req, |input| VIEWER.detail(input))
        }
        fn run_get_pages(req: &[u8]) -> u32 {
            dispatch("get_pages", req, |input| VIEWER.pages(input))
        }
        fn run_get_image_request(req: &[u8]) -> u32 {
            dispatch("get_image_request", req, |input| {
                VIEWER.image_request(req, input)
            })
        }
        fn run_get_chapters(
            req: &[u8],
        ) -> ChapterResult<'static, (&'static str, alloc::string::String)> {
            VIEWER
                .chapters(req)
                .map_err(|code| (code, port_catalog::failure(METADATA, req, code)))
        }
        fn write_chapter_failure((code, message): (&str, alloc::string::String)) -> u32 {
            write_error("get_chapters", code, &message)
        }
        fn run_get_listings(req: &[u8]) -> u32 {
            dispatch("get_listings", req, |_| {
                browse::listings(&Labels::new(METADATA, req)?, LISTINGS)
            })
        }
        fn run_get_filters(req: &[u8]) -> u32 {
            dispatch("get_filters", req, |_| {
                browse::filters(&Labels::new(METADATA, req)?, COLLECTIONS)
            })
        }
        fn run_get_settings(req: &[u8]) -> u32 {
            dispatch("get_settings", req, |_| {
                browse::settings(&Labels::new(METADATA, req)?)
            })
        }
        fn run_get_home(req: &[u8]) -> u32 {
            dispatch("get_home", req, |_| Err("not_implemented"))
        }

        koma_source_sdk::koma_source_exports!($name, typed_chapters, write_chapter_failure);
    };
}

comicaction_exports!("comicaction_ja");
