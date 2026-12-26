//! XCOMIC filter schema and request-variable mapping shared by both language sources.
use super::*;

#[allow(dead_code)]
pub const LEGACY_FORMATS: &[&[u8]] = &[
    b"1_koma",
    b"2_koma",
    b"3_koma",
    b"4_koma",
    b"adaptation",
    b"anthology",
    b"artbook",
    b"award_winning",
    b"doujinshi",
    b"fan_colored",
    b"fanbook",
    b"fanwork",
    b"full_color",
    b"guidebook",
    b"illustbook",
    b"illustration_book",
    b"japanese_novel",
    b"light_novel",
    b"long_strip",
    b"longstrip",
    b"novels",
    b"official_colored",
    b"oneshot",
    b"original_doujinshi",
    b"partially_colored",
    b"partially_colored_webtoon",
    b"web_comic",
    b"web_novel",
    b"webtoon",
];

pub fn host_feature(r: &[u8], name: &[u8]) -> bool {
    member(r, b"hostFeatures")
        .ok()
        .flatten()
        .and_then(|v| Array::new(v).ok())
        .map_or(false, |mut array| {
            while let Ok(Some(value)) = array.next() {
                if value.len() == name.len() + 2
                    && value.first() == Some(&b'"')
                    && value.last() == Some(&b'"')
                    && &value[1..value.len() - 1] == name
                {
                    return true;
                }
            }
            false
        })
}

pub fn dynamic_enabled(r: &[u8]) -> bool {
    filter_host(r)
        && tristate_host(r)
        && host_feature(r, b"source_filter_fetching_v1")
}

fn static_field<'a>(filters: &'a [u8], wanted: &[u8]) -> Result<Option<&'a [u8]>, E> {
    let mut array = Array::new(filters)?;
    while let Some(element) = array.next()? {
        if text(element, b"id")? == wanted {
            return Ok(Some(element));
        }
    }
    Ok(None)
}

fn comma(out: &mut [u8], n: &mut usize, first: &mut bool) -> Result<(), E> {
    if !*first {
        bytes(out, n, b",")?;
    }
    *first = false;
    Ok(())
}

fn write_field(
    out: &mut [u8],
    n: &mut usize,
    first: &mut bool,
    id: &[u8],
    name: &[u8],
    kind: &[u8],
    group: Option<&[u8]>,
    categories: Option<&[qwik::Category]>,
) -> Result<(), E> {
    comma(out, n, first)?;
    bytes(out, n, b"{\"id\":")?;
    q(out, n, id)?;
    bytes(out, n, b",\"scope\":\"search\",\"name\":")?;
    q(out, n, name)?;
    bytes(out, n, b",\"type\":")?;
    q(out, n, kind)?;
    if let Some(group_kind) = group {
        if let Some(categories) = categories {
            bytes(out, n, b",\"options\":[")?;
            let mut option_first = true;
            for category in categories {
                if category.kind != group_kind {
                    continue;
                }
                if !option_first {
                    bytes(out, n, b",")?;
                }
                option_first = false;
                bytes(out, n, b"{\"value\":")?;
                q(out, n, &category.key)?;
                bytes(out, n, b",\"label\":")?;
                q(out, n, &category.text)?;
                bytes(out, n, b"}")?;
            }
            bytes(out, n, b"]")?;
        }
    }
    bytes(out, n, b"}")
}

fn write_modes(
    out: &mut [u8],
    n: &mut usize,
    first: &mut bool,
    hant: bool,
) -> Result<(), E> {
    let (include_name, exclude_name): (&[u8], &[u8]) = if hant {
        ("包含條件".as_bytes(), "排除條件".as_bytes())
    } else {
        ("包含条件".as_bytes(), "排除条件".as_bytes())
    };
    for (id, name, default) in [
        (b"genresIncludeMode".as_slice(), include_name, b"and".as_slice()),
        (b"genresExcludeMode".as_slice(), exclude_name, b"or".as_slice()),
    ] {
        comma(out, n, first)?;
        bytes(out, n, b"{\"id\":")?;
        q(out, n, id)?;
        bytes(out, n, b",\"scope\":\"search\",\"name\":")?;
        q(out, n, name)?;
        bytes(out, n, b",\"type\":\"select\",\"default\":")?;
        q(out, n, default)?;
        bytes(
            out,
            n,
            ",\"options\":[{\"value\":\"and\",\"label\":\"全部符合\"},{\"value\":\"or\",\"label\":\"任一符合\"}]}"
                .as_bytes(),
        )?;
    }
    Ok(())
}

pub fn dynamic_schema(
    legacy: &[u8],
    hant: bool,
    categories: Option<&[qwik::Category]>,
) -> Result<usize, E> {
    valid_json(legacy)?;
    let filters = member(legacy, b"filters")?.ok_or("invalid filter schema")?;
    let sort = static_field(filters, b"sort")?.ok_or("invalid filter schema")?;
    let year = static_field(filters, b"year")?.ok_or("invalid filter schema")?;
    let chap_min = static_field(filters, b"chapMin")?.ok_or("invalid filter schema")?;
    let chap_max = static_field(filters, b"chapMax")?.ok_or("invalid filter schema")?;
    let original_status =
        static_field(filters, b"originalStatus")?.ok_or("invalid filter schema")?;
    let original_language =
        static_field(filters, b"originalLanguage")?.ok_or("invalid filter schema")?;
    let out = payload_buf();
    let mut n = 0usize;
    bytes(
        out,
        &mut n,
        b"{\"useSearchForFilters\":false,\"supportsFilterFetching\":true,\"filters\":[",
    )?;
    let mut first = true;
    comma(out, &mut n, &mut first)?;
    bytes(out, &mut n, sort)?;
    let (content_rating, types, demographics, genres, formats) = if hant {
        (
            "內容分級".as_bytes(),
            "類型".as_bytes(),
            "受眾".as_bytes(),
            "題材".as_bytes(),
            "格式".as_bytes(),
        )
    } else {
        (
            "内容分级".as_bytes(),
            "类型".as_bytes(),
            "受众".as_bytes(),
            "题材".as_bytes(),
            "格式".as_bytes(),
        )
    };
    write_field(
        out,
        &mut n,
        &mut first,
        b"contentRating",
        content_rating,
        b"multiselect",
        Some(b"content_rating"),
        categories,
    )?;
    write_field(
        out,
        &mut n,
        &mut first,
        b"types",
        types,
        b"multiselect",
        Some(b"type"),
        categories,
    )?;
    write_field(
        out,
        &mut n,
        &mut first,
        b"demographics",
        demographics,
        b"multiselect",
        Some(b"demographic"),
        categories,
    )?;
    write_field(
        out,
        &mut n,
        &mut first,
        b"genres",
        genres,
        b"tristate",
        Some(b""),
        categories,
    )?;
    write_field(
        out,
        &mut n,
        &mut first,
        b"formats",
        formats,
        b"tristate",
        Some(b"format"),
        categories,
    )?;
    write_modes(out, &mut n, &mut first, hant)?;
    for raw in [
        original_status,
        original_language,
        chap_min,
        chap_max,
        year,
    ] {
        comma(out, &mut n, &mut first)?;
        bytes(out, &mut n, raw)?;
    }
    bytes(out, &mut n, b"]}")?;
    Ok(n)
}

fn safe_value(value: &[u8]) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.iter().all(|b| {
            b.is_ascii_alphanumeric() || matches!(*b, b'_' | b'-' | b'.')
        })
}

pub fn append_multiselect(
    filters: &[u8],
    out: &mut [u8],
    n: &mut usize,
    id: &[u8],
    variable: &[u8],
    error: E,
) -> Result<(), E> {
    let Some(raw) = member(filters, id)?.filter(|value| *value != b"null") else {
        return Ok(());
    };
    let mut values = Array::new(raw)?;
    let mut first = true;
    while let Some(value) = values.next()? {
        let value = quoted(value)?;
        if !safe_value(value) {
            return Err(error);
        }
        if first {
            bytes(out, n, b",")?;
            q(out, n, variable)?;
            bytes(out, n, b":[")?;
            first = false;
        } else {
            bytes(out, n, b",")?;
        }
        q(out, n, value)?;
    }
    if !first {
        bytes(out, n, b"]")?;
    }
    Ok(())
}

pub fn append_tristate(
    filters: &[u8],
    out: &mut [u8],
    n: &mut usize,
    groups: &[&[u8]],
    legacy_allowed: Option<&[&[u8]]>,
    error: E,
) -> Result<(), E> {
    let mut included: Vec<&[u8]> = Vec::new();
    let mut excluded: Vec<&[u8]> = Vec::new();
    for group in groups {
        let Some(raw) = member(filters, group)?.filter(|value| *value != b"null") else {
            continue;
        };
        let mut values = Array::new(raw)?;
        while let Some(value) = values.next()? {
            let value = quoted(value)?;
            let (negated, id) = match value.strip_prefix(b"!") {
                Some(id) => (true, id),
                None => (false, value),
            };
            if let Some(allowed) = legacy_allowed {
                if !allowed.contains(&id) {
                    return Err(error);
                }
            } else if !safe_value(id) {
                return Err(error);
            }
            if included.iter().any(|existing| *existing == id)
                || excluded.iter().any(|existing| *existing == id)
            {
                return Err(error);
            }
            if negated {
                excluded.push(id);
            } else {
                included.push(id);
            }
        }
    }
    for (name, values) in [
        (b"incGenres".as_slice(), &included),
        (b"excGenres".as_slice(), &excluded),
    ] {
        if values.is_empty() {
            continue;
        }
        bytes(out, n, b",")?;
        q(out, n, name)?;
        bytes(out, n, b":[")?;
        for (index, value) in values.iter().enumerate() {
            if index > 0 {
                bytes(out, n, b",")?;
            }
            q(out, n, value)?;
        }
        bytes(out, n, b"]")?;
    }
    for (id, name, default, enabled) in [
        (
            b"genresIncludeMode".as_slice(),
            b"incGenresMode".as_slice(),
            b"and".as_slice(),
            !included.is_empty(),
        ),
        (
            b"genresExcludeMode".as_slice(),
            b"excGenresMode".as_slice(),
            b"or".as_slice(),
            !excluded.is_empty(),
        ),
    ] {
        if !enabled {
            continue;
        }
        let value = optional_text(filters, id)?.unwrap_or(default);
        if value != b"and" && value != b"or" {
            return Err("invalid genre mode");
        }
        bytes(out, n, b",")?;
        q(out, n, name)?;
        bytes(out, n, b":")?;
        q(out, n, value)?;
    }
    Ok(())
}
