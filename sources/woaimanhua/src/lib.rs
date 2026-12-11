#![no_std]
extern crate alloc;

use koma_source_sdk::source::{SourceCapabilities, SourceInfo};

#[path = "../../mobile_book_site.rs"]
mod book_site;
#[path = "../../port_support.rs"]
mod port_support;

mod browse;

struct SourceSite(book_site::Site);

impl core::ops::Deref for SourceSite {
    type Target = book_site::Site;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl SourceSite {
    fn dispatch(&self, operation: &str, request: &[u8]) -> port_support::Result<serde_json::Value> {
        match operation {
            "get_listings" => {
                port_support::input(request)?;
                Ok(browse::listings(request))
            }
            "get_filters" => {
                port_support::input(request)?;
                Ok(browse::filters(request))
            }
            "get_manga_list" | "search" => {
                let input = port_support::input(request)?;
                let args = &input["args"];
                // URL searches retain the existing shared URL-to-work handling.
                let is_url = operation == "search"
                    && args["query"].as_str().is_some_and(|s| {
                        s.trim().starts_with("http://") || s.trim().starts_with("https://")
                    });
                if is_url {
                    self.0.dispatch(operation, request)
                } else if !browse::scoped(request)
                    && !koma_source_sdk::source_protocol::feature(
                        request,
                        b"source_manga_list_info_v1",
                    )
                {
                    self.0.dispatch(operation, request)
                } else {
                    browse::list(request, args, operation == "search")
                }
            }
            _ => self.0.dispatch(operation, request),
        }
    }
}

const SITE: SourceSite = SourceSite(book_site::Site {
    mirrors: &["https://www.woimh.com"],
    work_prefix: "/book/",
    kind: book_site::Kind::Woai,
});
const SOURCE_INFO: SourceInfo = SourceInfo {
    id: "com.woaimanhua.koma",
    name: "我爱漫画",
    version: env!("CARGO_PKG_VERSION"),
    api_version: "0.2",
    language: "zh",
    author: "erosTeam",
    description: "專注韓國女性向全彩條漫中文譯本的站點（支援原站評論），首頁常見《守護女主的哥哥》《媽媽的契約婚姻》等宮廷奇幻戀愛長篇，部分章節限會員。",
    content_rating: "safe",
};
const SOURCE_CAPS: SourceCapabilities = book_site::CAPABILITIES;
#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;
koma_source_sdk::koma_source_buffers! {
    payload:1024*1024, http_out:4*1024*1024, body:3*1024*1024, http_req:4096, scratch:8192,
}
koma_source_sdk::koma_source_helpers!();
book_site::operations!("woaimanhua");
