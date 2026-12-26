//! XCOMIC page-state document fetching shared by both language sources.
use super::*;
use koma_source_sdk::host;

const SITE: &[u8] = b"https://xcomic.me";
const UA: &[u8] = b"Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:121.0) Gecko/20100101 Firefox/121.0";
const MAX_MERGE_HOPS: usize = 8;

struct HtmlHandle(host::HtmlDescriptor);

impl Drop for HtmlHandle {
    fn drop(&mut self) {
        let _ = host::html_close(self.0);
    }
}

impl HtmlHandle {
    fn parse(html: &[u8]) -> Result<Self, E> {
        host::html_parse(html)
            .map(Self)
            .map_err(|_| "parse error")
    }

    fn select(&self, selector: &[u8]) -> Result<Self, E> {
        host::html_select(self.0, selector)
            .map(Self)
            .map_err(|_| "parse error")
    }
}

fn fetch_document(path: &[u8]) -> Result<usize, E> {
    if path.is_empty()
        || path.len() > 96
        || path.first() != Some(&b'/')
        || path
            .iter()
            .any(|b| !b.is_ascii_alphanumeric() && !matches!(*b, b'/' | b'_' | b'-'))
    {
        return Err("invalid request");
    }
    if host::check_cancel() {
        return Err("cancelled");
    }
    let mut url = [0u8; 128];
    let mut url_len = 0usize;
    bytes(&mut url, &mut url_len, SITE)?;
    bytes(&mut url, &mut url_len, path)?;
    let request = http_req_buf();
    let mut request_len = 0usize;
    bytes(
        request,
        &mut request_len,
        b"{\"version\":1,\"method\":\"GET\",\"url\":",
    )?;
    q(request, &mut request_len, &url[..url_len])?;
    bytes(
        request,
        &mut request_len,
        b",\"headers\":{\"Accept\":\"text/html,application/xhtml+xml\",\"User-Agent\":",
    )?;
    q(request, &mut request_len, UA)?;
    bytes(
        request,
        &mut request_len,
        b",\"Referer\":\"https://xcomic.me/\",\"Origin\":\"https://xcomic.me\"},\"responseKind\":\"bodyText\",\"timeoutMs\":15000}",
    )?;
    let len = host::http_request(&request[..request_len], http_out())
        .map_err(|_| "network failure")?;
    if len == 0 || len > 2 * MAX {
        return Err("HTTP response capacity exceeded");
    }
    if koma_source_sdk::source_protocol::is_web_challenge(&http_out()[..len]) {
        return Err("challenge_required");
    }
    let response = &http_out()[..len];
    valid_json(response)?;
    if member(response, b"ok")? != Some(b"true".as_slice()) {
        return Err("network failure");
    }
    let status = integer(
        member(response, b"status")?
            .or(member(response, b"statusCode")?)
            .ok_or("missing HTTP status")?,
    )?;
    match status {
        200..=299 => {}
        401 => return Err("authentication required"),
        402 => return Err("payment or account required"),
        403 => return Err("permission denied"),
        404 => return Err("not found"),
        429 => return Err("rate limited"),
        400..=499 => return Err("client failure"),
        500..=599 => return Err("server failure"),
        _ => return Err("unexpected HTTP status"),
    }
    let body = text(response, b"bodyText")?;
    let body_len = unescape(body, body_buf())?.len();
    if body_len >= MAX {
        return Err("HTTP response capacity exceeded");
    }
    Ok(body_len)
}

fn fetch_state_script(path: &[u8]) -> Result<usize, E> {
    let html_len = fetch_document(path)?;
    let html = &body_buf()[..html_len];
    let document = HtmlHandle::parse(html)?;
    let script = document.select(b"script[type=\"qwik/state\"]")?;
    let out = unsafe { &mut *core::ptr::addr_of_mut!(BROWSE) };
    let len = host::html_text(script.0, out).map_err(|_| "parse error")?;
    if len >= out.len() {
        return Err("catalogue capacity exceeded");
    }
    Ok(len)
}

fn browse_script(len: usize) -> &'static [u8] {
    unsafe { core::slice::from_raw_parts(core::ptr::addr_of!(BROWSE) as *const u8, len) }
}

pub struct TitleState {
    pub title_id: Identity,
    pub title_len: usize,
    pub good: usize,
}

pub fn fetch_categories() -> Result<Vec<qwik::Category>, E> {
    let len = fetch_state_script(b"/signin")?;
    let doc = qwik::Doc::parse(browse_script(len))?;
    doc.find_categories()?.ok_or("parse error")
}

pub fn fetch_title_state(work: &[u8], language: &[u8]) -> Result<TitleState, E> {
    let mut current = Identity::new(work)?;
    let mut visited: Vec<Identity> = Vec::new();
    visited
        .try_reserve(MAX_MERGE_HOPS)
        .map_err(|_| "catalogue capacity exceeded")?;
    loop {
        if visited
            .iter()
            .any(|previous| previous.as_bytes() == current.as_bytes())
        {
            return Err("merged title cycle");
        }
        if visited.len() >= MAX_MERGE_HOPS {
            return Err("merged title depth exceeded");
        }
        let mut path = [0u8; 80];
        let mut path_len = 0usize;
        bytes(&mut path, &mut path_len, b"/title/")?;
        bytes(&mut path, &mut path_len, current.as_bytes())?;
        let script_len = fetch_state_script(&path[..path_len])?;
        let title_buf =
            unsafe { core::slice::from_raw_parts_mut(core::ptr::addr_of_mut!(TITLE) as *mut u8, MAX) };
        let info = {
            let doc = qwik::Doc::parse(browse_script(script_len))?;
            doc.find_title(current.as_bytes(), language, title_buf)?
                .ok_or("not found")?
        };
        let next = if info.is_merged == Some(true) {
            match info.merged_to.as_deref() {
                Some(target) if target != current.as_bytes() => Some(Identity::new(target)?),
                _ => None,
            }
        } else {
            None
        };
        if let Some(target) = next {
            visited
                .try_reserve(1)
                .map_err(|_| "catalogue capacity exceeded")?;
            visited.push(current);
            current = target;
            continue;
        }
        let editions = info.editions;
        if editions.len() > 512 {
            return Err("catalogue capacity exceeded");
        }
        let slots = unsafe { &mut *core::ptr::addr_of_mut!(EDITIONS) };
        for (index, edition) in editions.iter().enumerate() {
            let id = Identity::new(&edition.id)?;
            if edition.label.len() > 512 {
                return Err("catalogue capacity exceeded");
            }
            let mut stored = NO_EDITION;
            stored.id = id;
            stored.label[..edition.label.len()].copy_from_slice(&edition.label);
            stored.label_len = edition.label.len();
            stored.chapter_count = edition.chapter_count.unwrap_or(i64::MIN);
            if let Some(slot) = slots.get_mut(index) {
                *slot = stored;
            } else {
                return Err("catalogue capacity exceeded");
            }
        }
        return Ok(TitleState {
            title_id: current,
            title_len: info.title_len,
            good: editions.len(),
        });
    }
}

pub fn first_comic_id(title: &[u8]) -> Option<Identity> {
    let raw = member(title, b"comic_ids").ok()??;
    let mut array = Array::new(raw).ok()?;
    let first = array.next().ok()??;
    Identity::new(quoted(first).ok()?).ok()
}

pub fn load_comic_details(
    title_id: &[u8],
    edition_id: &[u8],
    require_live: bool,
) -> Result<Option<usize>, E> {
    let data = query(COMIC_NODE_QUERY, vars_id(edition_id)?)?;
    let node = required(data, b"get_comicNode")?;
    if node == b"null" || text(node, b"id")? != edition_id {
        return Err("edition identity mismatch");
    }
    let comic = required(node, b"data")?;
    if comic == b"null" || text(comic, b"id")? != edition_id {
        return Err("edition identity changed");
    }
    if let Some(wrapper) = member(comic, b"title_titleNode")? {
        if wrapper != b"null" {
            if text(wrapper, b"id")? != title_id {
                return Err("edition ownership mismatch");
            }
            if let Some(nested) = member(wrapper, b"data")? {
                if nested != b"null" && text(nested, b"id")? != title_id {
                    return Err("edition ownership mismatch");
                }
            }
        }
    }
    if !live_zh(comic)? {
        if require_live {
            return Err("edition identity changed");
        }
        return Ok(None);
    }
    unsafe {
        let slot = &mut *core::ptr::addr_of_mut!(COMIC);
        if comic.len() >= slot.len() {
            return Err("catalogue capacity exceeded");
        }
        slot[..comic.len()].copy_from_slice(comic);
    }
    Ok(Some(comic.len()))
}

pub enum Lookup {
    Title(Vec<u8>),
    Pair(Vec<u8>, Vec<u8>),
    Comic(Vec<u8>),
}

fn trim_ascii_slice(mut bytes: &[u8]) -> &[u8] {
    while bytes.first().is_some_and(|b| b.is_ascii_whitespace()) {
        bytes = &bytes[1..];
    }
    while bytes.last().is_some_and(|b| b.is_ascii_whitespace()) {
        bytes = &bytes[..bytes.len() - 1];
    }
    bytes
}

fn strip_prefix_ci<'a>(bytes: &'a [u8], prefix: &[u8]) -> Option<&'a [u8]> {
    if bytes.len() < prefix.len() {
        return None;
    }
    if bytes[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&bytes[prefix.len()..])
    } else {
        None
    }
}

fn identity_bytes(bytes: &[u8]) -> bool {
    !bytes.is_empty()
        && bytes.len() <= 64
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(*b, b'_' | b'-'))
}

pub fn parse_lookup_query(query: &[u8]) -> Result<Option<Lookup>, E> {
    let trimmed = trim_ascii_slice(query);
    if trimmed.is_empty() || trimmed.len() > 2048 {
        return Ok(None);
    }
    let url = strip_prefix_ci(trimmed, b"https://")
        .or_else(|| strip_prefix_ci(trimmed, b"http://"));
    if let Some(rest) = url {
        let Some(slash) = rest.iter().position(|b| *b == b'/') else {
            return Ok(None);
        };
        let authority = &rest[..slash];
        if authority.is_empty()
            || authority.contains(&b'@')
            || authority.contains(&b':')
            || ![
                b"xcomic.me".as_slice(),
                b"comik.to",
                b"xcomic.net",
                b"yona.to",
            ]
            .iter()
            .any(|host| authority.eq_ignore_ascii_case(host))
        {
            return Ok(None);
        }
        let mut path = &rest[slash + 1..];
        if let Some(end) = path.iter().position(|b| matches!(*b, b'?' | b'#')) {
            path = &path[..end];
        }
        let mut segments = path.split(|b| *b == b'/');
        let kind = segments.next().unwrap_or(b"");
        let id_segment = segments.next().unwrap_or(b"");
        if id_segment.is_empty() {
            return Ok(None);
        }
        let id_end = id_segment
            .iter()
            .position(|b| *b == b'-')
            .unwrap_or(id_segment.len());
        let id = &id_segment[..id_end];
        if !identity_bytes(id) {
            return Ok(None);
        }
        return match kind {
            b"title" => Ok(Some(Lookup::Title(id.to_vec()))),
            b"source" | b"comic" => Ok(Some(Lookup::Comic(id.to_vec()))),
            _ => Ok(None),
        };
    }
    if trimmed.len() < 4
        || !trimmed[..2].eq_ignore_ascii_case(b"id")
        || !(trimmed[2].is_ascii_whitespace() || trimmed[2] == b':')
    {
        return Ok(None);
    }
    let mut pos = 2usize;
    while pos < trimmed.len() && trimmed[pos].is_ascii_whitespace() {
        pos += 1;
    }
    if pos < trimmed.len() && trimmed[pos] == b':' {
        pos += 1;
    }
    while pos < trimmed.len() && trimmed[pos].is_ascii_whitespace() {
        pos += 1;
    }
    let first_start = pos;
    while pos < trimmed.len()
        && (trimmed[pos].is_ascii_alphanumeric() || matches!(trimmed[pos], b'_' | b'-'))
    {
        pos += 1;
    }
    let first = &trimmed[first_start..pos];
    if !identity_bytes(first) {
        return Ok(None);
    }
    let mut second = None;
    if pos < trimmed.len() && trimmed[pos] == b':' {
        pos += 1;
        let second_start = pos;
        while pos < trimmed.len()
            && (trimmed[pos].is_ascii_alphanumeric() || matches!(trimmed[pos], b'_' | b'-'))
        {
            pos += 1;
        }
        let part = &trimmed[second_start..pos];
        if !identity_bytes(part) {
            return Ok(None);
        }
        second = Some(part);
    }
    while pos < trimmed.len() && trimmed[pos].is_ascii_whitespace() {
        pos += 1;
    }
    if pos != trimmed.len() {
        return Ok(None);
    }
    Ok(Some(match second {
        Some(part) => Lookup::Pair(first.to_vec(), part.to_vec()),
        None => Lookup::Title(first.to_vec()),
    }))
}

pub fn title_id_for_comic(comic_id: &[u8]) -> Result<Identity, E> {
    let data = query(COMIC_NODE_QUERY, vars_id(comic_id)?)?;
    let node = required(data, b"get_comicNode")?;
    if node == b"null" || text(node, b"id")? != comic_id {
        return Err("not found");
    }
    let comic = required(node, b"data")?;
    if comic == b"null" {
        return Err("not found");
    }
    let wrapper = required(comic, b"title_titleNode")?;
    if wrapper == b"null" {
        return Err("not found");
    }
    let title_id = text(wrapper, b"id")?;
    Identity::new(title_id)
}

pub fn emit_lookup_manga(
    out: &mut [u8],
    n: &mut usize,
    work: &[u8],
    language: &[u8],
    r: &[u8],
) -> Result<(), E> {
    let cleaner = title_cleaner(r)?;
    let fetched = fetch_title_state(work, language)?;
    let title = unsafe {
        core::slice::from_raw_parts(core::ptr::addr_of!(TITLE) as *const u8, fetched.title_len)
    };
    let mut best: Option<Identity> = None;
    let mut largest = i64::MIN;
    for index in 0..fetched.good {
        let edition = unsafe { EDITIONS[index] };
        if best.is_none() || edition.chapter_count > largest {
            best = Some(edition.id);
            largest = edition.chapter_count;
        }
    }
    let chosen = if let Some(edition) = best {
        Some((edition, true))
    } else {
        first_comic_id(title).map(|edition| (edition, false))
    };
    let comic_len = match chosen {
        Some((edition, require_live)) => load_comic_details(
            fetched.title_id.as_bytes(),
            edition.as_bytes(),
            require_live,
        )?,
        None => None,
    };
    let custom = xcomic_java_regex::pattern(r).and_then(|pattern| {
        xcomic_java_regex::decode_title(required(title, b"title").ok()?)
            .and_then(|value| xcomic_java_regex::remove(&pattern, &[value]))
            .and_then(|mut values| values.pop())
    });
    let item_id = fetched.title_id.as_bytes();
    if let Some(comic_len) = comic_len {
        let comic = unsafe {
            core::slice::from_raw_parts(core::ptr::addr_of!(COMIC) as *const u8, comic_len)
        };
        emit_manga(
            out,
            n,
            title,
            Some(comic),
            item_id,
            cleaner.as_ref(),
            custom.as_deref(),
            true,
            r,
        )
    } else {
        emit_manga(
            out,
            n,
            title,
            None,
            item_id,
            cleaner.as_ref(),
            custom.as_deref(),
            true,
            r,
        )
    }
}

pub fn write_lookup(
    lookup: Lookup,
    language: &[u8],
    r: &[u8],
    out: &mut [u8],
    n: &mut usize,
) -> Result<(), E> {
    match lookup {
        Lookup::Comic(comic) => {
            let title_id = title_id_for_comic(&comic)?;
            emit_lookup_manga(out, n, title_id.as_bytes(), language, r)
        }
        Lookup::Title(id) => match emit_lookup_manga(out, n, &id, language, r) {
            Ok(()) => Ok(()),
            Err("not found") => {
                let title_id = title_id_for_comic(&id)?;
                emit_lookup_manga(out, n, title_id.as_bytes(), language, r)
            }
            Err(error) => Err(error),
        },
        Lookup::Pair(first, second) => match emit_lookup_manga(out, n, &first, language, r) {
            Ok(()) => Ok(()),
            Err("not found") => match title_id_for_comic(&second) {
                Ok(title_id) => emit_lookup_manga(out, n, title_id.as_bytes(), language, r),
                Err("not found") => {
                    let title_id = title_id_for_comic(&first)?;
                    emit_lookup_manga(out, n, title_id.as_bytes(), language, r)
                }
                Err(error) => Err(error),
            },
            Err(error) => Err(error),
        },
    }
}
