#![no_std]
extern crate alloc;

use alloc::{format, string::String, vec::Vec};
use koma_source_sdk::source::{SourceCapabilities, SourceInfo};
use serde_json::{json, Value};

#[path = "../../gigaviewer_browse.rs"]
mod shared_browse;

mod browse {
    pub(crate) use super::shared_browse::{
        edges, page, search, selected, series_items, Collection, Sort,
    };
    use super::{format, port_catalog::Labels, Result, Value, Vec};
    use serde_json::json;

    pub(crate) fn listings(labels: &Labels<'_>, ids: &[&str]) -> Result<Value> {
        let mut data = super::shared_browse::listings(labels, ids)?;
        if let Some(listings) = data["listings"].as_array_mut() {
            for listing in listings {
                listing["supportsFilters"] = json!(false);
            }
        }
        Ok(data)
    }

    pub(crate) fn filters(_: &Labels<'_>, _: &[Collection]) -> Result<Value> {
        // Collections are part of browsing. Keyword search uses the site's own search endpoint.
        Ok(json!({"useSearchForFilters":false,"filters":[]}))
    }

    // Only this source retains extra response data. Ordering and deduplication
    // stay in the shared projection; no per-work request is made.
    pub(crate) fn collection(site: &super::giga::Site, ids: &[&str], sort: Sort, req: &[u8]) -> Result<Vec<Value>> {
        use alloc::{collections::BTreeMap, format, string::{String, ToString}, vec::Vec};
        use base64::{engine::general_purpose::STANDARD, Engine};
        use serde_json::Map;
        let mut fields = String::new();
        let mut params = Vec::new();
        let mut variables = Map::new();
        for (i, id) in ids.iter().enumerate() {
            let key = format!("id{i}");
            let node = if id.contains(':') { String::from(*id) } else { format!("SerialGroup:{id}") };
            variables.insert(key.clone(), json!(STANDARD.encode(node)));
            params.push(format!("${key}:ID!"));
            fields.push_str(&format!("{key}:node(id:${key}){{...Collection}} "));
        }
        let series = super::giga::SERIES_FIELDS;
        let data = site.graphql(json!({
            "query":format!("query Collection({}){{{fields}}}
            fragment Collection on Node {{
                ... on SerialGroup {{ series {{ edges {{ node {{ ...Entry }} }} }} }}
                ... on Genre {{ series {{ edges {{ node {{ ...Entry }} }} }} }}
            }}
            fragment Entry on Series {{ {series} likeCount latestEpisode{{publishedAt}} }}",params.join(",")),
            "variables":variables
        }))?;
        let mut nodes = Vec::new();
        let mut dates = BTreeMap::new();
        for i in 0..ids.len() {
            for node in edges(&data[format!("id{i}")]["series"])? {
                if let (Some(id), Some(date)) = (node["databaseId"].as_str(), node["latestEpisode"]["publishedAt"].as_str()) {
                    if let Some(date) = super::japan_update_date(date) {
                        dates.entry(id.to_string()).or_insert(date);
                    }
                }
                nodes.push(node);
            }
        }
        let mut items = series_items(site, nodes, sort)?;
        if koma_source_sdk::source_protocol::feature(req, b"source_manga_list_info_v1") {
            for item in &mut items {
                if let Some(date) = item["id"].as_str().and_then(|id| id.strip_prefix("days:"))
                    .and_then(|id| dates.get(id)) {
                    item["listInfo"] = json!([{"type":"text","text":format!("更新 {date}")}]);
                }
            }
        }
        Ok(items)
    }

    pub(crate) use super::shared_browse::settings;
}
// The site renders dates in Japan time; UTC publications after 15:00 belong
// to the following local day. Unknown formats are omitted, never guessed.
fn japan_update_date(raw: &str) -> Option<String> {
    let b = raw.as_bytes();
    if b.len() != 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T'
        || b[13] != b':' || b[16] != b':' || b[19] != b'Z' { return None; }
    let number = |slice: &[u8]| -> Option<u32> {
        if !slice.iter().all(u8::is_ascii_digit) { return None; }
        core::str::from_utf8(slice).ok()?.parse().ok()
    };
    let mut year = number(&b[..4])?;
    let mut month = number(&b[5..7])?;
    let mut day = number(&b[8..10])?;
    let hour = number(&b[11..13])?;
    if year == 0 || !(1..=12).contains(&month) || hour > 23
        || number(&b[14..16])? > 59 || number(&b[17..19])? > 59 { return None; }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month { 2 if leap => 29, 2 => 28, 4 | 6 | 9 | 11 => 30, _ => 31 };
    if day == 0 || day > days { return None; }
    if hour >= 15 {
        day += 1;
        if day > days { day = 1; month += 1; }
        if month > 12 { month = 1; year += 1; }
    }
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

#[path = "../../gigaviewer.rs"]
mod giga;
#[path = "../../port_support.rs"]
#[allow(dead_code)]
mod port;
#[path = "../../port_catalog.rs"]
mod port_catalog;
use browse::{Collection, Sort};
use port::Result;

#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

const METADATA: &[u8] = include_bytes!("../metadata.json");
const VIEWER: giga::Site = giga::Site {
    origin: "https://comic-days.com",
    page_host: "cdn-img.comic-days.com",
    cover_hosts: &["comic-days.com"],
    work_prefix: "days:",
    chapter_prefix: "days-ch:",
    page_prefix: "days-page:",
    metadata: METADATA,
    lock_unavailable_titles: true,
};
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.comicdays.ja.koma",
    name: "コミックDAYS",
    language: "ja",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    description:
        "コミックDAYSは講談社の公式漫画配信サイト。『モーニング』『アフタヌーン』などの雑誌連載と、サイト独自のオリジナル作品を掲載する。",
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
    filters: true,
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

const SERIAL: &[&str] = &[
    "13932016480029138639",
    "13932016480029138640",
    "13932016480029138641",
    "13932016480029138642",
    "13932016480029138643",
    "13932016480029138644",
    "13932016480029138645",
    "13932016480029255192",
];
const LISTINGS: &[&str] = &["ranking", "latest", "serial", "free", "magazine", "oneshot"];
const COLLECTIONS: &[Collection] = &[
    ("serial", SERIAL),
    ("adaptations", &["Genre:3269754496379892693"]),
    ("romance", &["Genre:3269754496379892700"]),
    ("romcom", &["Genre:3269754496379892701"]),
    ("comedy", &["Genre:3269754496379892706"]),
    ("suspense", &["Genre:3269754496379892707"]),
    ("action", &["Genre:3269754496379892708"]),
    ("historical", &["Genre:3269754496379892709"]),
    ("slice_of_life", &["Genre:3269754496379892710"]),
    ("drama", &["Genre:3269754496379892711"]),
    ("isekai", &["Genre:3269754496379892712"]),
    ("family", &["Genre:3269754496379892713"]),
    ("parenting", &["Genre:3269754496379892714"]),
    ("infidelity", &["Genre:3269754496379892715"]),
    ("underworld", &["Genre:3269754496379892716"]),
    ("survival", &["Genre:3269754496379892717"]),
    ("fanservice", &["Genre:3269754496379892720"]),
    ("sports", &["Genre:3269754496379892723"]),
    ("sf", &["Genre:3269754496379892724"]),
    ("short", &["Genre:3269754496379892725"]),
    ("work", &["Genre:3269754496379892726"]),
    ("medical", &["Genre:3269754496379892727"]),
    ("society", &["Genre:3269754496379892728"]),
    ("arts", &["Genre:3269754496379892737"]),
    ("food", &["Genre:3269754496379892740"]),
    ("military", &["Genre:3269754496379892741"]),
    ("essays", &["Genre:3269754496379892747"]),
    ("animals", &["Genre:3269754496379892748"]),
    ("bl", &["Genre:3269754496379892749"]),
    ("yuri", &["Genre:3269754496379892750"]),
    ("spinoff", &["Genre:3269754496379892753"]),
];

fn query(fields: &str) -> Result<Value> {
    let series = giga::SERIES_FIELDS;
    VIEWER.graphql(json!({"query":format!("{{{fields}}} fragment Work on Series {{{series}}}")}))
}

fn ranking(name: &str) -> Result<Vec<Value>> {
    let data = query(&format!(
        r#"seriesRanking(name:"{name}"){{series(first:100){{edges{{node{{...Work}}}}}}}}"#
    ))?;
    let ranked = browse::edges(&data["seriesRanking"]["series"])?;
    browse::series_items(&VIEWER, ranked, Sort::Site)
}

fn free() -> Result<Vec<Value>> {
    // This is the public campaign collection used by the official homepage.
    let data = query("comicdaysFreeSeriesCampaignList{seriesSlice{seriesList{...Work}}}")?;
    let campaigns = data["comicdaysFreeSeriesCampaignList"]
        .as_array()
        .ok_or("parse_error")?;
    let mut nodes = Vec::new();
    for campaign in campaigns {
        nodes.extend(
            campaign["seriesSlice"]["seriesList"]
                .as_array()
                .ok_or("parse_error")?,
        );
    }
    browse::series_items(&VIEWER, nodes, Sort::Site)
}

fn magazine() -> Result<Vec<Value>> {
    // /magazine offers the individual series in the publishers' current issues.
    // A magazine issue or subscription is not a GigaViewer series.
    let data =
        query("comicdaysMagazineGroup(sort:OPEN_AT_DESC){latestIssue{episodes{series{...Work}}}}")?;
    let groups = data["comicdaysMagazineGroup"]
        .as_array()
        .ok_or("parse_error")?;
    let mut nodes = Vec::new();
    for group in groups {
        if let Some(episodes) = group["latestIssue"]["episodes"].as_array() {
            nodes.extend(
                episodes
                    .iter()
                    .map(|episode| &episode["series"])
                    .filter(|node| !node.is_null()),
            );
        }
    }
    browse::series_items(&VIEWER, nodes, Sort::Site)
}

fn listing(args: &Value, req: &[u8]) -> Result<Vec<Value>> {
    match args["listingId"].as_str().unwrap_or("ranking") {
        "popular" | "ranking" => ranking("ALL"),
        "oneshot" => ranking("ONESHOT_AND_NEWCOMER"),
        "free" => free(),
        "magazine" => magazine(),
        "serial" => browse::collection(&VIEWER, browse::selected(args, COLLECTIONS)?, Sort::Site, req),
        "latest" => browse::collection(
            &VIEWER,
            browse::selected(args, COLLECTIONS)?,
            Sort::Published,
            req,
        ),
        _ => Err("invalid_request"),
    }
}

// The request-aware export is kept within this source.
macro_rules! days_exports {
    ($name:literal) => {
        days_exports!($name, |req| VIEWER.chapters(req));
    };
    // A provider may opt into a documented catalogue access policy without
    // changing the default reader, exports or access rules of existing sites.
    ($name:literal, $chapters:expr) => {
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
                browse::search(&VIEWER, &input["args"], COLLECTIONS)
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
            ($chapters)(req).map_err(|code| (code, port_catalog::failure(METADATA, req, code)))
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
days_exports!("comicdays_ja");
