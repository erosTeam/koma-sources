#![no_std]
extern crate alloc;

use koma_source_sdk::source::{SourceCapabilities, SourceInfo};

#[path = "../../mobile_book_site.rs"]
mod book_site;
#[path = "../../port_support.rs"]
mod port_support;

struct SourceSite(book_site::Site);

impl core::ops::Deref for SourceSite {
    type Target = book_site::Site;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl SourceSite {
    fn dispatch(&self, operation: &str, request: &[u8]) -> port_support::Result<serde_json::Value> {
        // The shared adapter only applies these filters on category feeds.
        // Keep its requests intact and omit those controls for this source.
        // The mobile category bar exposes these area links. Keep the
        // existing default feed and search intact, and route each area through
        // the shared adapter's existing validated category parameters.
        if operation == "get_manga_list" {
            let mut input = port_support::input(request)?;
            let area = match input["args"]["listingId"].as_str().unwrap_or("") {
                "area:3" => Some("3"),
                "area:2" => Some("2"),
                "area:1" => Some("1"),
                _ => None,
            };
            if let Some(area) = area {
                input["args"]["filters"] = serde_json::json!({"area": area});
                let encoded = serde_json::to_vec(&input).map_err(|_| "internal_error")?;
                return self.0.dispatch(operation, &encoded);
            }
        }
        let mut result = self.0.dispatch(operation, request)?;
        match operation {
            "get_listings" => {
                if let Some(listings) = result["listings"].as_array_mut() {
                    for listing in listings.iter_mut() {
                        listing["supportsFilters"] = serde_json::Value::Bool(false);
                    }
                    for (id, name) in [("3", "韩漫"), ("2", "日漫"), ("1", "国漫")] {
                        listings.push(serde_json::json!({"id":alloc::format!("area:{id}"), "name":name,
                            "supportsPaging":true, "supportsFilters":false}));
                    }
                }
            }
            "get_filters" => {
                result = serde_json::json!({"useSearchForFilters": false, "filters": []})
            }
            _ => {}
        }
        Ok(result)
    }
}

const SITE: SourceSite = SourceSite(book_site::Site {
    mirrors: &[
        "https://hxy4.com",
        "https://qimeitj.com",
        "https://hxy10.com",
    ],
    work_prefix: "/manhua/",
    kind: book_site::Kind::Buding,
});
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.budingmanhua.koma",
    name: "布丁漫画",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "zh",
    author: "erosTeam",
    description: "繁體中文綜合性網路漫畫站點，收錄日本異世界、穿越戀愛及校園日常漫畫與韓國條漫譯本，兼含國產連載與原站章節評論。",
    content_rating: "nsfw",
};
const SOURCE_CAPS: SourceCapabilities = book_site::CAPABILITIES;
#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;
koma_source_sdk::koma_source_buffers! {
    payload:1024*1024, http_out:4*1024*1024, body:3*1024*1024, http_req:4096, scratch:8192,
}
koma_source_sdk::koma_source_helpers!();
book_site::operations!("budingmanhua");
