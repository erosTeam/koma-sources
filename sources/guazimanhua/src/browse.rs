use super::*;
use koma_source_sdk::list_info::{self, ListInfo};
use koma_source_sdk::source_protocol::feature;

#[derive(Clone, Copy)]
pub(super) enum Cards {
    Catalog,
    Updates,
    Fresh,
    Favorites,
}

impl Cards {
    fn selectors(self) -> (&'static [u8], &'static [u8], &'static [u8], &'static [u8]) {
        match self {
            Self::Catalog => (b"article.card", b"a.cover-wrap", b"h3 a", b"img.cover"),
            Self::Updates => (b"article.mobile-update-card", b"a.mobile-update-cover", b"h2 a", b"img"),
            Self::Fresh => (b"article.fresh-card", b"a.fresh-cover", b"h2 a", b"img"),
            Self::Favorites => (b"article.mobile-rank-card", b"a.mobile-rank-cover", b"h2 a", b"img"),
        }
    }

    fn status(self) -> &'static [u8] {
        match self {
            Self::Catalog => b"a.cover-wrap .genre",
            Self::Updates => b"small",
            Self::Fresh => b".fresh-meta:first-of-type span:first-child",
            Self::Favorites => b"p",
        }
    }
}

const ONGOING: &[u8] = "连载".as_bytes();
const COMPLETE: &[u8] = "完结".as_bytes();

fn status(value: &[u8]) -> (&[u8], &[u8]) {
    match value {
        ONGOING => (b"ongoing", "连载中".as_bytes()),
        COMPLETE => (b"completed", "已完结".as_bytes()),
        _ => (b"unknown", b""),
    }
}

fn join(out: &mut [u8], first: &[u8], second: &[u8]) -> usize {
    let mut n = 0;
    let separator = if first.is_empty() || second.is_empty() { b"".as_slice() } else { " · ".as_bytes() };
    if write_bytes(out, &mut n, first)
        && write_bytes(out, &mut n, separator)
        && write_bytes(out, &mut n, second)
    {
        n
    } else {
        0
    }
}

fn catalog_fields(meta: &[u8]) -> (&[u8], &[u8], Option<&'static [u8]>) {
    let text = core::str::from_utf8(meta).unwrap_or_default();
    if let Some(tags) = text.strip_prefix("· ") {
        return (b"", tags.as_bytes(), None);
    }
    match text.split_once(" · ") {
        Some((author, tags)) => (author.as_bytes(), tags.as_bytes(), Some("作者".as_bytes())),
        None => (meta, b"", None),
    }
}

fn append_info(
    card: HtmlDescriptor,
    layout: Cards,
    status_text: &[u8],
    req: &[u8],
    out: &mut [u8],
    n: &mut usize,
) {
    let mut first = [0; 512];
    let mut second = [0; 512];
    let mut third = [0; 512];
    let mut value = [0; 128];
    let mut extra = [0; 128];
    let mut first_label = None;
    let rows = match layout {
        Cards::Catalog => {
            // The site puts the author first, or leaves that segment blank.
            let meta = child_text(card, b"div.meta", &mut first).unwrap_or(b"");
            let (author, tags, author_label) = catalog_fields(meta);
            first_label = author_label;
            let tags = if !status_text.is_empty() && matches!(tags, ONGOING | COMPLETE) {
                b""
            } else {
                tags
            };
            let score = child_text(card, b"a.cover-wrap .score", &mut value).unwrap_or(b"");
            let mut len = 0;
            if !score.is_empty() {
                write_bytes(&mut extra, &mut len, "★ ".as_bytes());
                write_bytes(&mut extra, &mut len, score);
            }
            let len = join(&mut second, status_text, &extra[..len]);
            [author, tags, &second[..len]]
        }
        Cards::Updates => {
            let chapter = child_text(card, b"p a", &mut first).unwrap_or(b"");
            let tags = child_text(card, b"small", &mut second).unwrap_or(b"");
            [chapter, tags, b""]
        }
        Cards::Fresh => {
            let chapter = child_text(card, b"a.fresh-chapter", &mut first).unwrap_or(b"");
            let tags = join(
                &mut second,
                child_text(card, b"a.fresh-tag:first-child", &mut value).unwrap_or(b""),
                child_text(card, b"a.fresh-tag:nth-child(2)", &mut extra).unwrap_or(b""),
            );
            let date = child_text(card, b".fresh-meta:first-of-type span:nth-child(2)", &mut value).unwrap_or(b"");
            let details = join(&mut third, status_text, date);
            [chapter, &second[..tags], &third[..details]]
        }
        Cards::Favorites => {
            let tags = child_text(card, b"p", &mut first).unwrap_or(b"");
            let rank = child_text(card, b".mobile-rank-meta span", &mut value).unwrap_or(b"");
            let heat = child_text(card, b".mobile-rank-meta small", &mut extra).unwrap_or(b"");
            let len = join(&mut second, rank, heat);
            [tags, &second[..len], b""]
        }
    };
    let mut entries = [ListInfo::Text { text: b"", label: None }; 3];
    let mut count = 0;
    let mut decoded = [[0; 512]; 3];
    for (i, (row, buffer)) in rows.into_iter().zip(&mut decoded).enumerate() {
        if !row.is_empty() {
            entries[count] = ListInfo::Text {
                text: guazi_display_text(row, buffer),
                label: if i == 0 { first_label } else { None },
            };
            count += 1;
        }
    }
    if count != 0 {
        let _ = list_info::append(out, n, req, &entries[..count]);
    }
}

type CardError = (&'static str, &'static str);
const OVERFLOW: CardError = ("internal_error", "overflow");

pub(super) fn write_cards(
    doc: HtmlDescriptor,
    layout: Cards,
    req: &[u8],
    out: &mut [u8],
    n: &mut usize,
) -> Result<usize, CardError> {
    let (selector, link, title, cover) = layout.selectors();
    let cards = Selection::new(doc, selector).map_err(|m| ("parse_error", m))?;
    if !write_bytes(out, n, br#"{"items":["#) {
        return Err(OVERFLOW);
    }
    let show_info = feature(req, list_info::HOST_FEATURE);
    for i in 0..cards.len {
        let card = cards.at(i);
        let mut href = [0; 512];
        let mut title_text = [0; 4096];
        let mut cover_url = [0; 4096];
        let id = child_attr(card, link, b"href", &mut href)
            .and_then(|url| path_id(url, b"/comic.php?id="))
            .ok_or(("parse_error", "invalid comic link"))?;
        let name = child_text(card, title, &mut title_text)
            .filter(|text| !text.is_empty())
            .ok_or(("parse_error", "missing title"))?;
        let image = child_attr(card, cover, b"src", &mut cover_url)
            .filter(|url| allowed_image(url))
            .ok_or(("parse_error", "unsupported cover URL"))?;
        let mut badge = [0; 128];
        let (status_id, status_text) = status(child_text(card, layout.status(), &mut badge).unwrap_or(b""));
        if !((i == 0 || write_bytes(out, n, b","))
            && write_bytes(out, n, br#"{"id":"guazi:manga:"#)
            && write_bytes(out, n, id)
            && write_bytes(out, n, br#"","title":"#)
            && quoted_guazi_display_text(out, n, name)
            && write_cover(out, n, req, image)
            && write_bytes(out, n, br#","authors":[],"status":"#)
            && quoted(out, n, status_id)
            && write_bytes(out, n, br#","contentRating":"safe""#))
        {
            return Err(OVERFLOW);
        }
        if show_info {
            append_info(card, layout, status_text, req, out, n);
        }
        if !write_bytes(out, n, b"}") {
            return Err(OVERFLOW);
        }
    }
    Ok(cards.len)
}

pub(super) fn standalone_list(req: &[u8], layout: Cards, page: usize) -> u32 {
    const OP: &str = "get_manga_list";
    let (path, more_pages) = match layout {
        Cards::Updates => (b"/update.php?date=all&page=".as_slice(), true),
        Cards::Fresh => (b"/new-comics/".as_slice(), false),
        Cards::Favorites => (b"/top.php?type=fav".as_slice(), false),
        Cards::Catalog => unreachable!(),
    };
    let out = payload_buf();
    let mut n = 0;
    if !more_pages && page != 1 {
        let _ = write_bytes(out, &mut n, br#"{"items":["#) && page_tail(out, &mut n, false, page);
        return write_success_payload(OP, n);
    }
    let mut url = [0; 256];
    let mut len = 0;
    if !(write_bytes(&mut url, &mut len, BASE)
        && write_bytes(&mut url, &mut len, path)
        && (!more_pages || write_usize(&mut url, &mut len, page)))
    {
        return write_error(OP, OVERFLOW.0, OVERFLOW.1);
    }
    let doc = match fetch(&url[..len]) {
        Ok(doc) => doc,
        Err(e) => {
            let (code, message) = fetch_error_code(e);
            return write_error(OP, code, message);
        }
    };
    match write_cards(doc.0, layout, req, out, &mut n) {
        Ok(0) => return write_error(OP, "parse_error", "missing listing cards"),
        Ok(_) => {}
        Err((code, message)) => return write_error(OP, code, message),
    }
    // The dedicated update route has its own pager and preserves the date range.
    // The other two pages publish a complete fixed list without pagination.
    let more = if more_pages {
        let mut next = [0; 128];
        let mut expected = 0;
        if !(write_bytes(&mut next, &mut expected, path)
            && write_usize(&mut next, &mut expected, page.saturating_add(1)))
        {
            return write_error(OP, OVERFLOW.0, OVERFLOW.1);
        }
        let mut href = [0; 256];
        child_attr(doc.0, "nav.mobile-update-pagination a[href]:last-child".as_bytes(), b"href", &mut href)
            .is_some_and(|url| url.strip_prefix(BASE).unwrap_or(url) == &next[..expected])
    } else {
        false
    };
    if !page_tail(out, &mut n, more, page) {
        return write_error(OP, OVERFLOW.0, OVERFLOW.1);
    }
    write_success_payload(OP, n)
}
