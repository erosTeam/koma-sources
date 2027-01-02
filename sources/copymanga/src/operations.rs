use super::*;
fn page(v: &Value) -> R<u32> {
    match &v["args"]["page"]["cursor"] {
        Value::Null => Ok(1),
        Value::String(s) => {
            let n = s.parse::<u32>().map_err(|_| E::from("invalid_request"))?;
            if n == 0 || n > 100000 || n.to_string() != *s {
                return Err("invalid_request".into());
            }
            Ok(n)
        }
        _ => Err("invalid_request".into()),
    }
}
fn browse(
    values: &Value,
    limit: u32,
    offset: u32,
    latest: bool,
) -> R<(String, Vec<(&'static str, String)>, bool)> {
    let key = |k: &str| {
        if latest {
            format!("latest_{}", k)
        } else {
            k.to_string()
        }
    };
    let mut rank = setting(values, &key("ranking"), "")?;
    let mut channel = setting(values, &key("ranking_channel"), "male")?;
    // Persisted latest preferences use the reference's allowedValue fallback.
    // Explicit search-filter input remains strict and is never silently changed.
    if latest {
        if !["", "day", "week", "month", "total"].contains(&rank) {
            rank = "";
        }
        if !["male", "female"].contains(&channel) {
            channel = "male";
        }
    }
    if !["", "day", "week", "month", "total"].contains(&rank)
        || !["male", "female"].contains(&channel)
    {
        return Err("invalid_request".into());
    }
    if !rank.is_empty() {
        return Ok((
            "ranks".to_string(),
            alloc::vec![
                ("date_type", rank.to_string()),
                ("audience_type", channel.to_string()),
                ("limit", limit.to_string()),
                ("offset", offset.to_string())
            ],
            false,
        ));
    }
    let mut region = setting(values, &key("region"), "")?.to_string();
    let mut status = setting(values, &key("status"), "")?.to_string();
    if latest {
        if let Some(top) = values["latest_top"].as_str() {
            let (a, b) = match top {
                "japan" => ("0", ""),
                "korea" => ("1", ""),
                "west" => ("2", ""),
                "finish" => ("", "1"),
                _ => ("", ""),
            };
            region = a.to_string();
            status = b.to_string();
        }
    }
    let mut theme = setting(values, &key("theme"), "")?;
    if latest {
        if !["", "0", "1", "2"].contains(&region.as_str()) {
            region.clear();
        }
        if !["", "0", "1", "2"].contains(&status.as_str()) {
            status.clear();
        }
        let choices = options()?;
        if !choices["LATEST_THEME_OPTIONS"]
            .as_array()
            .ok_or_else(|| E::from("internal_error"))?
            .iter()
            .any(|entry| entry["value"].as_str() == Some(theme))
        {
            theme = "";
        }
    }
    let ordering = if latest {
        if let Some(ui) = values["latest_sort_ui"].as_str() {
            match ui {
                "datetime_updated_ascending" => "datetime_updated",
                "popular_descending" => "-popular",
                "popular_ascending" => "popular",
                _ => "-datetime_updated",
            }
        } else {
            match (
                setting(values, "latest_sort", "datetime_updated")?,
                setting(values, "latest_sort_direction", "descending")?,
            ) {
                ("popular", "ascending") => "popular",
                ("popular", _) => "-popular",
                (_, "ascending") => "datetime_updated",
                _ => "-datetime_updated",
            }
        }
    } else {
        setting(values, "sort", "-datetime_updated")?
    };
    if ![
        "-datetime_updated",
        "datetime_updated",
        "-popular",
        "popular",
    ]
    .contains(&ordering)
        || !["", "0", "1", "2"].contains(&region.as_str())
        || !["", "0", "1", "2"].contains(&status.as_str())
    {
        return Err("invalid_request".into());
    }
    let top = if region.is_empty() && status == "1" {
        Some("finish")
    } else {
        None
    };
    let html = top.is_none() && (!region.is_empty() || !status.is_empty() || !theme.is_empty());
    let mut pairs = alloc::vec![
        ("ordering", ordering.to_string()),
        ("_update", "true".to_string()),
        ("limit", limit.to_string()),
        ("offset", offset.to_string())
    ];
    if html {
        if !region.is_empty() {
            pairs.push(("region", region))
        }
        if !status.is_empty() {
            pairs.push(("status", status))
        }
    } else if let Some(top) = top {
        pairs.push(("top", top.to_string()))
    }
    if !theme.is_empty() {
        pairs.push(("theme", theme.to_string()))
    }
    Ok(("comics".to_string(), pairs, html))
}
fn html_page(cx: &Context, pairs: &[(&str, String)]) -> R<ApiData> {
    let query = pairs
        .iter()
        .filter(|(k, _)| *k != "_update" && *k != "top")
        .map(|(k, v)| format!("{}={}", encoded(k), encoded(v)))
        .collect::<Vec<_>>()
        .join("&");
    let (_, b) = cx.http(&format!("{}/comics?{}", cx.web, query), false)?;
    let d = Node::parse(&b)?;
    let box_ = d.required(".exemptComicList .exemptComic-box")?;
    let total = box_
        .attr("total")?
        .ok_or_else(|| E::from("parse_error"))?
        .parse::<i64>()
        .map_err(|_| E::from("parse_error"))?;
    let raw = box_.attr("list")?.ok_or_else(|| E::from("parse_error"))?;
    if raw.trim().is_empty() {
        return Err("parse_error".into());
    }
    let values = literal::literal(&raw)?;
    let mut rows = Vec::new();
    for v in values.as_array().ok_or_else(|| E::from("parse_error"))? {
        let Some(path) = v["path_word"].as_str().filter(|s| !s.trim().is_empty()) else {
            continue;
        };
        let Some(name) = v["name"].as_str().filter(|s| !s.trim().is_empty()) else {
            continue;
        };
        let mut authors = Vec::new();
        if let Some(a) = v["author"].as_array() {
            for author in a {
                if let Some(name) = author["name"].as_str() {
                    authors.push(
                        json!({"name":name,"path_word":author["path_word"].as_str().unwrap_or("")}),
                    )
                }
            }
        }
        let mut row = json!({"path_word":path,"name":name,"author":authors,"cover":v["cover"].as_str().unwrap_or("")});
        let status = v["status"]
            .as_i64()
            .or_else(|| v["status"].as_f64().map(|n| n as i64))
            .or_else(|| v["status"].as_str().and_then(|s| s.parse().ok()));
        if let Some(status) = status {
            row["status"] = json!({"value":status,"display":match status{0=>"連載中",1=>"已完結",2=>"短篇",_=>""}})
        }
        rows.push(row)
    }
    Ok(ApiData {
        json: json!({"list":rows,"total":total,"offset":pairs.iter().find(|(k,_)|*k=="offset").and_then(|(_,v)|v.parse::<u32>().ok()).unwrap_or(0)}),
        groups: None,
    })
}
// Presets never feed into latest_* preferences. The ranking channel is shared.
const PRESETS: &[(&str, &str, &str, &str)] = &[
    ("rank:day", "日榜", "ranking", "day"),
    ("rank:week", "周榜", "ranking", "week"),
    ("rank:month", "月榜", "ranking", "month"),
    ("rank:total", "总榜", "ranking", "total"),
    ("region:0", "日漫", "region", "0"),
    ("region:1", "韩漫", "region", "1"),
    ("region:2", "美漫", "region", "2"),
    ("status:1", "已完结", "status", "1"),
    ("status:2", "短篇", "status", "2"),
];

fn listings() -> Value {
    let mut rows = Vec::new();
    let mut add = |id: &str, name: &str| {
        rows.push(json!({"id":id,"name":name,"supportsPaging":true,"supportsFilters":false}));
    };
    add("latest", "最新");
    add("popular", "热门");
    for &(id, name, _, _) in PRESETS {
        add(id, name);
    }
    json!({"listings":rows})
}

fn list_card(cx: &Context, row: &Value, include_list_info: bool, rank: Option<u64>) -> R<Value> {
    let mut item = comic(cx, row)?;
    if !include_list_info {
        return Ok(item);
    }
    let updated = row["datetime_updated"]
        .as_str()
        .and_then(|time| time.get(..10))
        .filter(|day| date(day).is_some());
    let popularity = row["popular"].as_u64().filter(|&count| count > 0);


    let mut info = Vec::new();
    let mut credit = item["authors"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|name| !name.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    let status = match item["status"].as_str() {
        _ if row["status"]["value"] == 2 => "短篇",
        Some("ongoing") => "連載中",
        Some("completed") => "已完結",
        _ => "",
    };
    if !status.is_empty() {
        if !credit.is_empty() {
            credit.push_str(" · ");
        }
        credit.push_str(&cx.display(status));
    }
    if !credit.is_empty() && credit.len() <= 512 {
        info.push(json!({"type":"text","text":credit}));
    }

    // The provider gives a date and a popularity value, with no view-count unit.
    let mut stats = Vec::new();
    if let Some(n) = rank.filter(|n| *n > 0) {
        stats.push(format!("第 {} 名", n));
    }
    if let Some(day) = updated {
        stats.push(format!("{} {}", cx.display("更新"), day));
    }
    if let Some(count) = popularity {
        stats.push(format!("{} {}", cx.display("人氣"), count));
    }
    if !stats.is_empty() {
        info.push(json!({"type":"text","text":stats.join(" · ")}));
    }
    let mut tags = Vec::new();
    for name in item["tags"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        let name = name.trim();
        if !name.is_empty() && name.len() <= 96 && !tags.contains(&name) {
            tags.push(name);
            if tags.len() == 8 {
                break;
            }
        }
    }
    if !tags.is_empty() {
        info.push(json!({"type":"tags","items":tags}));
    }
    if !info.is_empty() {
        item["listInfo"] = json!(info);
    }
    Ok(item)
}

fn list(cx: &Context, v: &Value, search: bool, request: &[u8]) -> R<Value> {
    let include_list_info = protocol::feature(request, koma_source_sdk::list_info::HOST_FEATURE);
    let p = page(v)?;
    let offset = (p - 1)
        .checked_mul(21)
        .ok_or_else(|| E::from("invalid_request"))?;
    let query = if search {
        v["args"]["query"].as_str().unwrap_or("")
    } else {
        ""
    };
    if Url::parse(query).is_ok_and(|u| matches!(u.scheme(), "http" | "https")) {
        let slug = by_url(query)?;
        let detail = manga_detail_comic(cx, &slug)?;
        return Ok(
            json!({"items":[comic(cx,&detail)?],"page":{"hasMore":false,"nextCursor":null}}),
        );
    }
    let (path, pairs, html) = if search && !query.trim().is_empty() {
        (
            "search/comic".to_string(),
            alloc::vec![
                ("q", query.to_string()),
                ("q_type", "".to_string()),
                ("_update", "true".to_string()),
                ("limit", "21".to_string()),
                ("offset", offset.to_string())
            ],
            false,
        )
    } else if !search && v["args"]["listingId"].as_str() == Some("popular") {
        (
            "recs".to_string(),
            alloc::vec![
                ("pos", "3200102".to_string()),
                ("limit", "21".to_string()),
                ("offset", offset.to_string())
            ],
            false,
        )
    } else if search {
        browse(&v["args"]["filters"], 21, offset, false)?
    } else if let Some(id) = v["args"]["listingId"].as_str().filter(|id| *id != "latest") {
        let &(_, _, key, value) = PRESETS.iter().find(|p| p.0 == id)
            .ok_or_else(|| E::from("invalid_request"))?;
        let mut preset = json!({});
        preset[key] = json!(value);
        if key == "ranking" && v["settings"]["latest_ranking_channel"] == "female" {
            preset["ranking_channel"] = json!("female");
        }
        browse(&preset, 21, offset, false)?
    } else {
        browse(&v["settings"], 21, offset, true)?
    };
    let result = if html {
        html_page(cx, &pairs)?
    } else {
        list_api(cx, &path, &pairs)?
    };
    let mut items = Vec::new();
    for item in array(&result, "list")? {
        let row = if path == "recs" || path == "ranks" {
            &item["comic"]
        } else {
            item
        };
        let rank = if path == "ranks" { item["sort"].as_u64() } else { None };
        items.push(list_card(cx, row, include_list_info, rank)?);
    }
    let actual = result["offset"]
        .as_u64()
        .ok_or_else(|| E::from("parse_error"))?;
    let total = result["total"]
        .as_u64()
        .ok_or_else(|| E::from("parse_error"))?;
    if actual != offset as u64 {
        return Err("parse_error".into());
    }
    let more = items.len() >= 21 && actual + (items.len() as u64) < total;
    Ok(
        json!({"items":items,"page":{"hasMore":more,"nextCursor":if more{Some((p+1).to_string())}else{None}}}),
    )
}
// Bounded mirror retry for list/search 210/521/transport failures, plus the
// existing HTML browse parser for ordinary comic lists if all API mirrors fail.
fn list_api(cx: &Context, path: &str, pairs: &[(&str, String)]) -> R<ApiData> {
    match cx.api(path, pairs) {
        Ok(r) => Ok(r),
        Err(first) => {
            if !cx.api_transport {
                return Err(first);
            }
            for (api_base, _) in DOMAINS.iter().filter(|(a, _)| *a != cx.api) {
                if host::check_cancel() {
                    return Err("cancelled".into());
                }
                if let Ok(r) = cx.api_on(api_base, path, pairs) {
                    return Ok(r);
                }
            }
            if path == "comics" {
                if let Ok(r) = html_page(cx, pairs) {
                    return Ok(r);
                }
            }
            Err(first)
        }
    }
}

fn manga_detail_comic(cx: &Context, slug: &str) -> R<Value> {
    if cx.api_transport {
        if let Ok(data) = cx.api(&format!("comic2/{}", slug), &[]) {
            if encoded(field(&data["comic"], "path_word")?) == slug {
                return Ok(data["comic"].clone());
            }
        }
    }
    let detail = web::web_detail_comic(cx, slug)?;
    if encoded(field(&detail, "path_word")?) != slug {
        return Err("parse_error".into());
    }
    Ok(detail)
}

pub fn get_chapters_rows(request: &[u8], v: &Value) -> R<Vec<Value>> {
    let cx = Context::new(
        v,
        false,
        protocol::feature(request, b"source_http_copymanga_api_v1")
            || protocol::feature(request, b"source_http_profiles_v1"),
        protocol::feature(request, b"source_public_cover_client_headers_v1"),
    )?;
    chapters(&cx, v)
}

fn chapters(cx: &Context, v: &Value) -> R<Vec<Value>> {
    let slug = manga_id(v)?;
    let mut empty_api: Option<Vec<Value>> = None;
    if cx.api_transport {
        match api_chapters(&cx, &slug) {
            Ok(rows) if !rows.is_empty() => return Ok(rows),
            Ok(rows) => empty_api = Some(rows),
            Err(_) => {}
        }
    }
    match web::web_chapters(&cx, &slug) {
        Ok(rows) => Ok(rows),
        Err(web_err) => {
            if let Some(rows) = empty_api {
                return Ok(rows);
            }
            Err(web_err)
        }
    }
}

fn api_chapters(cx: &Context, slug: &str) -> R<Vec<Value>> {
    let result = cx.api(&format!("comic2/{}", slug), &[])?;
    let root = field(&result["comic"], "path_word")?;
    if encoded(root) != slug {
        return Err("parse_error".into());
    }
    let groups = result
        .groups
        .as_ref()
        .ok_or_else(|| E::from("parse_error"))?;
    let mut order = alloc::vec![("default".to_string(), String::new())];
    for g in groups {
        let path = field(g, "path_word")?;
        if path != "default" {
            order.push((path.to_string(), field(g, "name")?.to_string()))
        }
    }
    let mut out = Vec::new();
    for (group, name) in order {
        if group.trim().is_empty() {
            continue;
        }
        let mut offset = 0;
        let mut entries = Vec::new();
        loop {
            let r = cx.api(
                &format!("comic/{}/group/{}/chapters", slug, encoded(&group)),
                &[
                    ("limit", "500".to_string()),
                    ("offset", offset.to_string()),
                    ("_update", "true".to_string()),
                ],
            )?;
            let list = array(&r, "list")?;
            if list.is_empty() {
                break;
            }
            for c in list {
                let uuid = encoded(field(c, "uuid")?);
                path_id(&uuid).map_err(|_| E::from("parse_error"))?;
                let raw_name = cx.display(field(c, "name")?);
                let title = if name.trim().is_empty() {
                    raw_name
                } else {
                    format!("{}：{}", cx.display(&name), raw_name)
                };
                let mut row = json!({"id":format!("copymanga-read:{}:{}",slug,uuid),"mangaId":format!("copymanga:{}",slug),"title":title,"url":format!("{}/comic/{}/chapter/{}",cx.web,slug,uuid)});
                if let Some(t) = date(field(c, "datetime_created")?) {
                    row["dateUpload"] = json!(t)
                }
                row["_group"] = json!(group);
                row["_pos"] = json!(entries.len());
                entries.push(row)
            }
            offset += list.len();
            let total = r["total"].as_u64().ok_or_else(|| E::from("parse_error"))?;
            if list.len() < 500 || offset as u64 >= total {
                break;
            }
        }
        entries.reverse();
        out.extend(entries);
    }
    Ok(out)
}
fn pages(cx: &Context, v: &Value) -> R<Value> {
    let (slug, cid) = chapter_id(v)?;
    let mut short_api: Option<Vec<Value>> = None;
    if cx.api_transport {
        match api_pages(&cx, &slug, &cid) {
            Ok(rows) if rows.len() > 5 => return Ok(json!({"pages":rows})),
            Ok(rows) if !rows.is_empty() => short_api = Some(rows),
            _ => {}
        }
    }
    match web::web_pages(&cx, &slug, &cid) {
        Ok(urls) => {
            let mut out = Vec::with_capacity(urls.len());
            for (index, url) in urls.iter().enumerate() {
                out.push(json!({"id":format!("copymanga-page:{}:{}:{}",slug,cid,index),"index":index,"image":{"kind":"url","url":url}}));
            }
            Ok(json!({"pages":out}))
        }
        Err(e) => {
            if let Some(rows) = short_api {
                return Ok(json!({"pages":rows}));
            }
            Err(e)
        }
    }
}

fn api_pages(cx: &Context, slug: &str, cid: &str) -> R<Vec<Value>> {
    let r = cx.api(
        &format!("comic/{}/chapter2/{}", slug, cid),
        &[("platform", "1".to_string())],
    )?;
    let c = &r["chapter"];
    let words = array(c, "words")?;
    let contents = array(c, "contents")?;
    // The upstream zip/mapNotNull can silently truncate/drop bad provider rows.
    // Koma's adopted no-page-loss contract requires a complete valid pair table.
    if words.len() != contents.len() {
        return Err("parse_error".into());
    }
    let mut ordered = Vec::new();
    for (i, (word, content)) in words.iter().zip(contents).enumerate() {
        let n = word
            .as_i64()
            .filter(|n| *n >= i32::MIN as i64 && *n <= i32::MAX as i64)
            .ok_or_else(|| E::from("parse_error"))?;
        ordered.push((n, i, content))
    }
    ordered.sort_by_key(|(n, _, _)| *n);
    let re = Regex::new(r"(?i)\d+(x\.(?:jpe?g|png|webp)(?:\?|$))")
        .map_err(|_| E::from("internal_error"))?;
    let mut out = Vec::new();
    for (index, (_, _, content)) in ordered.iter().enumerate() {
        let raw = field(content, "url")?;
        if raw.trim().is_empty() {
            return Err("parse_error".into());
        }
        let url = re
            .replace_all(raw, |c: &regex::Captures| format!("1500{}", &c[1]))
            .into_owned();
        let parsed = Url::parse(&url).map_err(|_| E::from("parse_error"))?;
        if !matches!(parsed.scheme(), "http" | "https")
            || !parsed.username().is_empty()
            || parsed.password().is_some()
        {
            return Err("parse_error".into());
        }
        out.push(json!({"id":format!("copymanga-page:{}:{}:{}",slug,cid,index),"index":index,"image":{"kind":"url","url":url}}))
    }
    if out.is_empty() {
        return Err("chapter_unavailable".into());
    }
    Ok(out)
}
fn image_request(cx: &Context, v: &Value) -> R<Value> {
    let args = &v["args"];
    let image_id = args["pageId"]
        .as_str()
        .ok_or_else(|| E::from("invalid_request"))?;
    if let Some(value) = image_id.strip_prefix("copymanga:") {
        let slug = path_id(value)?;
        if args.get("chapterId").is_some()
            || args.get("mangaId").is_some_and(|m| m.as_str() != Some(image_id))
        {
            return Err("invalid_request".into());
        }
        verify_image_manga_url(args, &slug)?;
    } else {
        verify_page_image(args, image_id)?;
    }
    let raw = args["url"]
        .as_str()
        .ok_or_else(|| E::from("invalid_request"))?;
    if !image_uri_allowed(raw) {
        return Err("invalid_request".into());
    }
    // Upstream image traffic uses the ordinary client and source headers; API-only
    // cookies/pool/protocol semantics must not be imposed on an unrelated CDN.
    Ok(json!({"url":raw,"headers":cx.image_headers()}))
}

fn verify_page_image(args: &Value, image_id: &str) -> R<()> {
    let raw = image_id
        .strip_prefix("copymanga-page:")
        .ok_or_else(|| E::from("invalid_request"))?;
    let p = raw.split(':').collect::<Vec<_>>();
    if p.len() != 3 {
        return Err("invalid_request".into());
    }
    let slug = path_id(p[0])?;
    let cid = path_id(p[1])?;
    let n = p[2]
        .parse::<u64>()
        .map_err(|_| E::from("invalid_request"))?;
    if n.to_string() != p[2] {
        return Err("invalid_request".into());
    }
    if let Some(m) = args.get("mangaId") {
        if m.as_str() != Some(&format!("copymanga:{}", slug)) {
            return Err("invalid_request".into());
        }
    }
    if let Some(c) = args.get("chapterId") {
        if c.as_str() != Some(&format!("copymanga-read:{}:{}", slug, cid)) {
            return Err("invalid_request".into());
        }
    }
    verify_image_manga_url(args, &slug)
}

fn verify_image_manga_url(args: &Value, slug: &str) -> R<()> {
    if let Some(m) = args.get("mangaUrl") {
        if by_url(m.as_str().ok_or_else(|| E::from("invalid_request"))?)? != slug {
            return Err("invalid_request".into());
        }
    }
    Ok(())
}
fn options() -> R<Value> {
    serde_json::from_str(include_str!("options.json")).map_err(|_| "internal_error".into())
}
fn choice(id: &str, name: &str, values: &Value, default: &str) -> Value {
    json!({"id":id,"name":name,"kind":"select","default":default,"options":values})
}
fn settings(cx: &Context) -> R<Value> {
    let o = options()?;
    let domains = DOMAINS
        .iter()
        .map(|(api, _)| json!({"value":api,"label":api.trim_start_matches("https://")}))
        .collect::<Vec<_>>();
    let mut theme = o["LATEST_THEME_OPTIONS"].clone();
    for row in theme
        .as_array_mut()
        .ok_or_else(|| E::from("internal_error"))?
    {
        row["label"] = json!(cx.display(field(row, "label")?))
    }
    let mut rows = alloc::vec![
        choice("domain", "域名", &json!(domains), DOMAINS[0].0),
        choice(
            "display_language",
            "繁简设置",
            &json!([{"value":"traditional","label":"繁体"},{"value":"simplified","label":"简体"}]),
            "traditional"
        ),
        json!({"id":"user_agent","name":"User-Agent","kind":"text","default":DEFAULT_UA,
            "validation":{"kind":"non_blank","message":"User-Agent 不能为空。"}}),
        choice("latest_ranking", "最新模式", &o["LATEST_MODE_OPTIONS"], ""),
        choice(
            "latest_ranking_channel",
            "榜单频道",
            &o["RANKING_CHANNELS"],
            "male"
        ),
        choice(
            "latest_sort_ui",
            "排序",
            &o["LATEST_SORT_UI"],
            "datetime_updated_descending"
        ),
        choice("latest_region", "地区", &o["REGION_OPTIONS"], ""),
        choice("latest_status", "状态", &o["STATUS_OPTIONS"], ""),
        choice("latest_theme", "题材", &theme, "")
    ];
    for row in &mut rows {
        match row["id"].as_str() {
            Some("latest_ranking_channel") => {
                row["visibleWhen"] = json!({"settingId":"latest_ranking","values":["day","week","month","total"]});
            }
            Some("latest_sort_ui" | "latest_region" | "latest_status" | "latest_theme") => {
                row["visibleWhen"] = json!({"settingId":"latest_ranking","values":[""]});
            }
            _ => {}
        }
    }
    Ok(json!({"settings":rows}))
}
fn v2_options(values: &Value) -> Value {
    Value::Array(
        values
            .as_array()
            .map(|rows| {
                rows.iter()
                    .map(|row| json!({"id":row["value"],"label":row["label"]}))
                    .collect()
            })
            .unwrap_or_default(),
    )
}
fn settings_v2(cx: &Context) -> R<Value> {
    let o = options()?;
    let domains = Value::Array(
        DOMAINS
            .iter()
            .map(|(api, _)| json!({"id":api,"label":api.trim_start_matches("https://")}))
            .collect(),
    );
    let mut theme = o["LATEST_THEME_OPTIONS"].clone();
    for row in theme
        .as_array_mut()
        .ok_or_else(|| E::from("internal_error"))?
    {
        row["label"] = json!(cx.display(field(row, "label")?))
    }
    let options = |values: Value| -> Value {
        if values.as_array().is_some_and(|rows| {
            rows.iter().any(|row| row.get("value").is_some())
        }) {
            v2_options(&values)
        } else {
            values
        }
    };
    let rows = json!({
        "settingsVersion": 2,
        "settings": [
            {"id":"general","kind":"section","label":"设置","children":["network","latest"]},
            {"id":"network","kind":"subpage","label":"线路与外观","children":["domain","display_language","user_agent"]},
            {"id":"domain","kind":"select","label":"域名","default":DOMAINS[0].0,"options":domains},
            {"id":"display_language","kind":"select","label":"繁简设置","default":"traditional","options":[{"id":"traditional","label":"繁体"},{"id":"simplified","label":"简体"}]},
            {"id":"user_agent","kind":"string","label":"User-Agent","default":DEFAULT_UA,"validation":{"kind":"non_blank","message":"User-Agent 不能为空。"}},
            {"id":"latest","kind":"subpage","label":"最新列表","children":["latest_ranking","latest_ranking_channel","latest_sort_ui","latest_region","latest_status","latest_theme","rankingStatus","generalLatestHint"]},
            {"id":"latest_ranking","kind":"select","label":"最新模式","default":"","options":options(o["LATEST_MODE_OPTIONS"].clone())},
            {"id":"latest_ranking_channel","kind":"select","label":"榜单频道","default":"male","options":options(o["RANKING_CHANNELS"].clone()),"visibleWhen":{"settingId":"latest_ranking","values":["day","week","month","total"]}},
            {"id":"latest_sort_ui","kind":"select","label":"排序","default":"datetime_updated_descending","options":options(o["LATEST_SORT_UI"].clone()),"visibleWhen":{"settingId":"latest_ranking","values":[""]}},
            {"id":"latest_region","kind":"select","label":"地区","default":"","options":options(o["REGION_OPTIONS"].clone()),"visibleWhen":{"settingId":"latest_ranking","values":[""]}},
            {"id":"latest_status","kind":"select","label":"状态","default":"","options":options(o["STATUS_OPTIONS"].clone()),"visibleWhen":{"settingId":"latest_ranking","values":[""]}},
            {"id":"latest_theme","kind":"select","label":"题材","default":"","options":options(theme),"visibleWhen":{"settingId":"latest_ranking","values":[""]}},
            {"id":"rankingStatus","kind":"status_card","label":"当前榜单设置","description":"榜单模式和频道会应用到「最新」列表。","visibleWhen":{"settingId":"latest_ranking","values":["day","week","month","total"]},"recomputeOnChange":["latest_ranking","latest_ranking_channel"]},
            {"id":"generalLatestHint","kind":"notice","label":"一般最新","description":"按下方排序、地区、状态和题材筛选「最新」列表。","visibleWhen":{"settingId":"latest_ranking","values":[""]}}
        ]
    });
    Ok(rows)
}
pub fn dispatch(op: &str, r: &[u8], v: &Value) -> R<Value> {
    if op == "get_comments" {
        return comments::get(r, v);
    }
    let cx = Context::new(
        v,
        op == "get_settings" && protocol::feature(r, b"source_settings_context_v1"),
        protocol::feature(r, b"source_http_copymanga_api_v1") || protocol::feature(r, b"source_http_profiles_v1"),
        protocol::feature(r, b"source_public_cover_client_headers_v1"),
    )?;
    match op {
        "get_listings" => Ok(listings()),
        "get_settings" if protocol::feature(r, b"source_settings_v2") => settings_v2(&cx),
        "get_settings" => settings(&cx),
        // Only the directory branch consumes the catalog parameters.
        "get_filters" => Ok(json!({"useSearchForFilters":false,"filters":[]})),
        "search" => list(&cx, v, true, r),
        "get_manga_list" => list(&cx, v, false, r),
        "get_manga" => {
            let slug = manga_id(v)?;
            let data = manga_detail_comic(&cx, &slug)?;
            Ok(json!({"manga":comic(&cx,&data)?}))
        }
        "get_pages" => pages(&cx, v),
        "get_image_request" => image_request(&cx, v),
        _ => Err("not_implemented".into()),
    }
}
