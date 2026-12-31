use super::*;
use alloc::collections::BTreeSet;

fn parse_fail(step: &str) -> E {
    E { code: "parse_error", message: alloc::format!("网页回退解析失败：{}", step) }
}

// coffee522 uses https://www.copy20.com for chapter web requests (commit 650efd45);
// try the selected web mirror first, then copy20 once, never an unbounded fan-out.
const FALLBACK_WEB: &str = "https://www.copy20.com";
const MAX_PAGE_CIPHER: usize = 8 * 1024 * 1024;
const MAX_CATALOG_CIPHER: usize = 16 * 1024 * 1024;

fn web_candidates(cx: &Context) -> Vec<&'static str> {
    let mut bases = alloc::vec![cx.web];
    if cx.web != FALLBACK_WEB {
        bases.push(FALLBACK_WEB);
    }
    bases
}

fn decode_segment(s: &str) -> R<String> {
    percent_encoding::percent_decode_str(s)
        .decode_utf8()
        .map(|c| c.into_owned())
        .map_err(|_| E::from("parse_error"))
}

fn script_var(html: &[u8], name: &str) -> R<String> {
    let text = String::from_utf8_lossy(html);
    let re = Regex::new(&format!(
        r#"\bvar\s+{}\s*=\s*['"]([^'"]+)['"]"#,
        name
    ))
    .map_err(|_| E::from("internal_error"))?;
    let caps = re.captures(&text).ok_or_else(|| E::from("parse_error"))?;
    Ok(caps[1].to_string())
}

fn uuid_valid(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 36 {
        return false;
    }
    for (i, &c) in b.iter().enumerate() {
        if matches!(i, 8 | 13 | 18 | 23) {
            if c != b'-' {
                return false;
            }
        } else if !c.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

pub fn web_pages(cx: &Context, slug: &str, cid: &str) -> R<Vec<String>> {
    let mut last_err: E = "parse_error".into();
    for base in web_candidates(cx) {
        if host::check_cancel() {
            return Err("cancelled".into());
        }
        let url = format!("{}/comic/{}/chapter/{}", base, slug, cid);
        let attempt = (|| {
            let (status, html) = cx.http(&url, false)?;
            if !(200..300).contains(&status) {
                return Err(E::from("http_error"));
            }
            let cct = script_var(&html, "cct")?;
            let content_key = script_var(&html, "contentKey")?;
            drop(html);
            if content_key.is_empty() {
                return Err(E::from("parse_error"));
            }
            let plain = crypto::decrypt_web_payload(&cct, &content_key, MAX_PAGE_CIPHER)?;
            drop(cct);
            drop(content_key);
            let rows: Vec<Value> =
                serde_json::from_slice(&plain).map_err(|_| E::from("parse_error"))?;
            drop(plain);
            if rows.is_empty() {
                return Err(E::from("parse_error"));
            }
            let mut urls = Vec::with_capacity(rows.len());
            for row in &rows {
                let u = field(row, "url")?.trim();
                if u.is_empty() || !image_uri_allowed(u) {
                    return Err(E::from("parse_error"));
                }
                urls.push(u.to_string());
            }
            Ok(urls)
        })();
        match attempt {
            Ok(urls) => return Ok(urls),
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}

fn label_value(block: &str, labels: &[&str]) -> Option<String> {
    for label in labels {
        if let Some(pos) = block.find(label) {
            let rest = &block[pos + label.len()..];
            let cls = rest.find("comicParticulars-right-txt")?;
            if cls > 600 {
                return None;
            }
            let after_cls = &rest[cls..];
            let open_end = after_cls.find('>')?;
            if open_end > 600 {
                return None;
            }
            let inner = &after_cls[open_end + 1..];
            let close = inner.find('<').unwrap_or(inner.len());
            let value = inner[..close].trim();
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

// Builds the same comic JSON shape consumed by comic(cx, &Value) for API details.
pub fn web_detail_comic(cx: &Context, slug: &str) -> R<Value> {
    let slug_dec = decode_segment(slug)?;
    let mut last_err: E = "parse_error".into();
    for base in web_candidates(cx) {
        if host::check_cancel() {
            return Err("cancelled".into());
        }
        let url = format!("{}/comic/{}", base, slug);
        let attempt = (|| {
            let (status, html) = cx.http(&url, false)?;
            if !(200..300).contains(&status) {
                return Err(E::from("http_error"));
            }
            let (name, cover, brief) = {
                let doc = Node::parse(&html)?;
                let details = doc.required(".comicParticulars-title")?;
                let h6 = details.one("h6").ok_or_else(|| E::from("parse_error"))?;
                let name = h6.text()?.trim().to_string();
                if name.is_empty() {
                    return Err(E::from("parse_error"));
                }
                let cover = details
                    .one(".comicParticulars-left-img img")
                    .and_then(|img| {
                        let data_src = img.attr("data-src").ok().flatten();
                        let src = img.attr("src").ok().flatten();
                        data_src.or(src)
                    })
                    .unwrap_or_default();
                let cover = if cover.starts_with('/') {
                    format!("{}{}", base, cover)
                } else {
                    cover
                };
                let brief = doc
                    .one(".comicParticulars-synopsis .intro")
                    .and_then(|n| n.text().ok())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                (name, cover, brief)
            };
            let text = String::from_utf8_lossy(&html);
            let start = text.find("comicParticulars-title").unwrap_or(0);
            let tail = &text[start..];
            let end = start
                + tail
                    .find("comicParticulars-synopsis")
                    .unwrap_or(tail.len());
            let block = &text[start..end];
            let status_text = label_value(block, &["狀態：", "状态："]);
            let status_value = match status_text.as_deref() {
                Some("連載中" | "连载中") => Some((0, status_text.as_deref().unwrap_or(""))),
                Some("已完結" | "已完结" | "完結" | "完结") => {
                    Some((1, status_text.as_deref().unwrap_or("")))
                }
                Some("短篇") => Some((2, "短篇")),
                _ => None,
            };
            let author_re = Regex::new(r#"href=['"]/author/[^'"]*['"][^>]*>([^<]+)</a>"#)
                .map_err(|_| E::from("internal_error"))?;
            let mut authors = Vec::new();
            for cap in author_re.captures_iter(block) {
                let n = cap[1].trim();
                if !n.is_empty() && authors.len() < 20 {
                    if let Some(prev) = authors.last().and_then(|v: &Value| v["name"].as_str()) {
                        if prev == n {
                            continue;
                        }
                    }
                    authors.push(json!({"name":n}));
                }
            }
            let theme_re = Regex::new(r#"href=['"]/comics\?theme=[^'"]*['"][^>]*>([^<]+)</a>"#)
                .map_err(|_| E::from("internal_error"))?;
            let mut themes = Vec::new();
            for cap in theme_re.captures_iter(block) {
                let n = cap[1].trim().trim_start_matches('#').trim();
                if !n.is_empty() && themes.len() < 30 {
                    themes.push(json!({"name":n}));
                }
            }
            let mut row = json!({
                "path_word": slug_dec,
                "name": name,
                "author": authors,
                "cover": cover,
                "theme": themes,
            });
            if let Some((value, display)) = status_value {
                row["status"] = json!({"value":value,"display":display});
            }
            if let Some(b) = brief {
                row["brief"] = json!(b);
            }
            Ok(row)
        })();
        match attempt {
            Ok(row) => return Ok(row),
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}

// Port of coffee522 CopyMangaWebChapters (commit 650efd45), mapped to the same
// group order, reversed entries, titles and chapter IDs as the API chapters path.
pub fn web_chapters(cx: &Context, slug: &str) -> R<Vec<Value>> {
    let slug_dec = decode_segment(slug)?;
    let mut last_err: E = "parse_error".into();
    for base in web_candidates(cx) {
        if host::check_cancel() {
            return Err("cancelled".into());
        }
        let detail_url = format!("{}/comic/{}", base, slug);
        let attempt = (|| {
            let (status, html) = cx.http(&detail_url, false)?;
            if !(200..300).contains(&status) {
                return Err(E::from("http_error"));
            }
            let ccz = script_var(&html, "ccz").map_err(|_| parse_fail("缺 ccz"))?;
            let dnt = {
                let doc = Node::parse(&html).map_err(|_| parse_fail("HTML parse"))?;
                let span = doc.required("#dnt").map_err(|_| parse_fail("缺 #dnt"))?;
                span.attr("value")?
                    .filter(|s| !s.trim().is_empty() && s.len() <= 128 && !s.chars().any(char::is_control))
                    .ok_or_else(|| E::from("parse_error"))?
            };
            drop(html);
            let chapters_url = format!("{}/comicdetail/{}/chapters", base, slug);
            let (_, body) = cx.web_catalog_request(&chapters_url, &dnt).map_err(|e| E { code: e.code, message: alloc::format!("chapters 请求失败:{}", e.message) })?;
            let outer: Value =
                serde_json::from_slice(&body).map_err(|_| parse_fail("目录外层 JSON"))?;
            drop(body);
            if let Some(code) = outer.get("code").and_then(Value::as_i64) {
                if code != 200 {
                    return Err(E::from("server_error"));
                }
            }
            let payload = field(&outer, "results").map_err(|_| parse_fail("results 非字符串"))?;
            let plain = crypto::decrypt_web_payload(&ccz, payload, MAX_CATALOG_CIPHER).map_err(|_| parse_fail("AES 解密失败"))?;
            drop(outer);
            drop(ccz);
            let parsed = parse_catalog(&plain, &slug_dec, cx, slug);
            drop(plain);
            parsed
        })();
        match attempt {
            Ok(rows) => return Ok(rows),
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}

fn parse_catalog(plain: &[u8], slug_dec: &str, cx: &Context, slug: &str) -> R<Vec<Value>> {
    let root: Value = serde_json::from_slice(plain).map_err(|_| parse_fail("目录明文 JSON"))?;
    let bp = field(&root["build"], "path_word").map_err(|_| parse_fail("build.path_word 缺失"))?;
    if bp != slug_dec {
        return Err(parse_fail("build.path_word 不符"));
    }
    let groups = match protocol::direct(plain, b"groups").map_err(|_| E::from("parse_error"))? {
        Some(raw) if raw != b"null" => {
            serde_json::from_slice::<GroupOrder>(raw)
                .map_err(|_| E::from("parse_error"))?
                .0
        }
        _ => return Err(parse_fail("groups 缺失")),
    };
    let mut default_group: Option<Value> = None;
    let mut others = Vec::new();
    let mut seen_ids = BTreeSet::new();
    let mut total = 0usize;
    for g in groups {
        let path = field(&g, "path_word")?.to_string();
        let name = field(&g, "name")?.to_string();
        let chapters = array(&g, "chapters")?;
        let count = g["count"]
            .as_u64()
            .ok_or_else(|| E::from("parse_error"))?;
        if count != chapters.len() as u64 {
            return Err(parse_fail("count 与 chapters 长度不符"));
        }
        for c in chapters {
            let id = field(c, "id")?;
            if !uuid_valid(id) {
                return Err(parse_fail("章节 UUID 格式非法"));
            }
            if !seen_ids.insert(id.to_string()) {
                return Err(parse_fail("章节 UUID 重复"));
            }
        }
        total += chapters.len();
        let item = json!({"path_word":path,"name":name,"chapters":chapters,"last_chapter":g.get("last_chapter").cloned().unwrap_or(Value::Null)});
        if path == "default" {
            if default_group.is_some() {
                return Err("parse_error".into());
            }
            default_group = Some(item);
        } else {
            others.push(item);
        }
    }
    if total == 0 {
        // Live observation: during the site's temporary anti-abuse window the
        // chapters endpoint returns HTTP 200/code 200 with count 0 and []. Do
        // not present that as a real zero-chapter catalog.
        return Err(E {
            code: "rate_limit",
            message: "原站暂未返回章节目录（原站临时限制或目录为空），请稍后重试。".to_string(),
        });
    }
    let mut ordered = Vec::new();
    if let Some(d) = default_group {
        ordered.push(d);
    }
    ordered.extend(others);

    let mut out = Vec::with_capacity(total);
    for g in ordered {
        let group_path = field(&g, "path_word")?.to_string();
        let group_name = if group_path == "default" {
            String::new()
        } else {
            field(&g, "name")?.to_string()
        };
        let chapters = array(&g, "chapters")?;
        for (orig_idx, c) in chapters.iter().enumerate().rev() {
            let uuid_raw = field(c, "id")?;
            let uuid = encoded(uuid_raw);
            path_id(&uuid).map_err(|_| E::from("parse_error"))?;
            let raw_name = cx.display(field(c, "name")?);
            let title = if group_name.trim().is_empty() {
                raw_name
            } else {
                format!("{}：{}", cx.display(&group_name), raw_name)
            };
            let mut row = json!({"id":format!("copymanga-read:{}:{}",slug,uuid),"mangaId":format!("copymanga:{}",slug),"title":title,"url":format!("{}/comic/{}/chapter/{}",cx.web,slug,uuid)});
            let last = &g["last_chapter"];
            if last["uuid"].as_str() == Some(uuid_raw) {
                if let Some(created) = last["datetime_created"].as_str() {
                    if let Some(t) = date(created) {
                        row["dateUpload"] = json!(t);
                    }
                }
            }
            row["_group"] = json!(group_path);
            row["_pos"] = json!(orig_idx);
            out.push(row);
        }
    }
    Ok(out)
}
