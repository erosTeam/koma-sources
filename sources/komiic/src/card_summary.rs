//! Optional fields already used by the provider's directory cards.
use alloc::{format, string::String, vec::Vec};
use koma_source_sdk::{
    json_utils::{append_json_escaped, write_bytes},
    list_info::{self, ListInfo},
    runtime::Context,
    source_protocol,
};
use serde_json::Value;

use super::{gql_body_buf, post_graphql, FetchError};

fn supported(request: &[u8]) -> bool {
    source_protocol::feature(request, list_info::HOST_FEATURE)
}

pub(super) fn append_query(dst: &mut [u8], at: &mut usize, query: &[u8], enhanced: bool) -> bool {
    if !enhanced {
        return append_json_escaped(dst, at, query);
    }
    let Some(prefix) = query.strip_suffix(b" } }") else {
        return false;
    };
    append_json_escaped(dst, at, prefix)
        && write_bytes(
            dst,
            at,
            b" lastChapterUpdate lastBookUpdate favoriteCount } }",
        )
}

pub(super) fn fetch(
    request: &[u8],
    build_query: impl Fn(bool) -> Option<usize>,
) -> Option<Result<&'static [u8], FetchError>> {
    let enhanced = supported(request);
    let length = build_query(enhanced)?;
    let result = post_graphql(request, &gql_body_buf()[..length]);
    // Mirrors may run different GraphQL schemas. Retry only an optional
    // selection rejection, using the same route and original field set.
    if enhanced && matches!(result, Err(FetchError::Graphql)) {
        let length = build_query(false)?;
        return Some(post_graphql(request, &gql_body_buf()[..length]));
    }
    Some(result)
}

fn names<'a>(object: &'a Value, field: &str, limit: usize) -> impl Iterator<Item = &'a str> {
    object[field]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry["name"].as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 96)
        .take(limit)
}

fn serial<'a>(object: &'a Value, field: &str) -> Option<&'a str> {
    object[field].as_str().map(str::trim).filter(|value| {
        !value.is_empty() && value.len() <= 24 && !value.chars().any(char::is_control)
    })
}

pub(super) fn append(dst: &mut [u8], at: &mut usize, object: &[u8], request: &[u8], status: &[u8]) {
    if !supported(request)
        || ![
            b"lastChapterUpdate".as_slice(),
            b"lastBookUpdate",
            b"favoriteCount",
        ]
        .iter()
        .any(|key| {
            source_protocol::direct(object, key)
                .ok()
                .flatten()
                .is_some()
        })
    {
        return;
    }
    let Ok(object) = serde_json::from_slice::<Value>(object) else {
        return;
    };

    let context = Context::from_request(request);
    let environment = context.environment();
    let locale = environment.as_ref().map_or("", |env| env.ui_locale());
    let simplified = locale.starts_with("zh-hans");
    let english = !locale.starts_with("zh") && !locale.is_empty();
    let status_text = match (status, simplified, english) {
        (b"ongoing", _, true) => "Ongoing",
        (b"completed", _, true) => "Completed",
        (b"ongoing", true, false) => "连载中",
        (b"ongoing", false, false) => "連載中",
        (b"completed", true, false) => "完结",
        (b"completed", false, false) => "完結",
        _ => "",
    };
    let mut stats: Vec<String> = Vec::with_capacity(3);
    if let Some(chapter) = serial(&object, "lastChapterUpdate") {
        stats.push(if english {
            format!("▤ Ch. {chapter}")
        } else if simplified {
            format!("▤ 第{chapter}话")
        } else {
            format!("▤ 第{chapter}話")
        });
    }
    if let Some(volume) = serial(&object, "lastBookUpdate") {
        stats.push(if english {
            format!("Vol. {volume}")
        } else {
            format!("第{volume}卷")
        });
    }
    if let Some(favorites) = object["favoriteCount"].as_u64().filter(|value| *value > 0) {
        stats.push(format!("♡ {favorites}"));
    }
    if stats.is_empty() {
        return;
    }
    let stats = stats.join(" · ");
    let mut people_and_status = names(&object, "authors", 4).collect::<Vec<_>>();
    if !status_text.is_empty() {
        people_and_status.push(status_text);
    }
    let authors = people_and_status.join(" · ");
    let tags = names(&object, "categories", 8)
        .map(str::as_bytes)
        .collect::<Vec<_>>();
    let mut items = Vec::with_capacity(3);
    if !authors.is_empty() {
        items.push(ListInfo::Text {
            text: authors.as_bytes(),
            label: None,
        });
    }
    if !tags.is_empty() {
        items.push(ListInfo::Tags { items: &tags });
    }
    items.push(ListInfo::Text {
        text: stats.as_bytes(),
        label: None,
    });
    let _ = list_info::append(dst, at, request, &items);
}
