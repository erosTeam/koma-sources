use super::{protocol, ListKind, Node};
use koma_source_sdk::list_info::{self, ListInfo};

pub(super) fn append(
    out: &mut [u8],
    n: &mut usize,
    request: &[u8],
    card: &Node,
    title: &[u8],
    kind: &ListKind,
) {
    if !protocol::feature(request, list_info::HOST_FEATURE) {
        return;
    }

    let mut author_buf = [0; 513];
    let mut icon_buf = [0; 32];
    let mut author = text(card, b".book-author", &mut author_buf);
    // Catalogue cards include an SVG accessibility title before the visible author.
    if text(card, b".book-author svg title", &mut icon_buf) == "作者" {
        author = author.strip_prefix("作者").unwrap_or(author).trim();
    }
    if author.as_bytes() == title {
        author = "";
    }
    // The ranked cards have an author and a promotional synopsis, with no
    // chapter label. Their ordinal position is not a rating.
    if matches!(kind, ListKind::Ranked) {
        if !author.is_empty() {
            let _ = list_info::append(
                out,
                n,
                request,
                &[ListInfo::Text {
                    text: author.as_bytes(),
                    label: None,
                }],
            );
        }
        return;
    }
    // Search highlights matches inside the theme element and uses a different
    // class for each metadata role than the catalogue.
    let (status_selector, category_selector, themes_selector): (&[u8], &[u8], &[u8]) = match kind {
        ListKind::Search => (
            b".book-meta-r .tag-small.gray",
            b".book-meta-r .tag-small.yellow",
            b".book-meta-r .tag-small.red",
        ),
        _ => (
            b".book-meta-r .tag-small.red",
            b".book-meta-r .tag-small.blue",
            b".book-meta-r .tag-small.yellow",
        ),
    };
    let mut status_buf = [0; 32];
    let status = text(card, status_selector, &mut status_buf);

    let mut rating_buf = [0; 32];
    let mut category_buf = [0; 97];
    let rating = text(card, b".corner > em", &mut rating_buf);
    let category = text(card, category_selector, &mut category_buf);
    // The decimal in the catalogue or search card's corner is its rating.
    let score = rating.split_once('.').is_some_and(|(whole, fraction)| {
        !whole.is_empty()
            && whole.bytes().all(|byte| byte.is_ascii_digit())
            && fraction.len() == 1
            && fraction.bytes().all(|byte| byte.is_ascii_digit())
    });

    let mut first_buf = [0; 512];
    let first = line(&mut first_buf, "", author, status);
    let mut second_buf = [0; 512];
    let second = if score {
        line(&mut second_buf, "★ ", rating, category)
    } else {
        line(&mut second_buf, "", category, "")
    };

    let mut tag_buf = [0; 513];
    let mut tags: [&[u8]; 8] = [&[]; 8];
    let themes = text(card, themes_selector, &mut tag_buf);
    let mut tag_count = 0;
    for tag in themes.split_whitespace().filter(|tag| tag.len() <= 96) {
        if tag_count == tags.len() {
            break;
        }
        if !tags[..tag_count].contains(&tag.as_bytes()) {
            tags[tag_count] = tag.as_bytes();
            tag_count += 1;
        }
    }

    let mut entries = [ListInfo::Text {
        text: b"",
        label: None,
    }; 3];
    let mut count = 0;
    for value in [first, second] {
        if !value.is_empty() {
            entries[count] = ListInfo::Text {
                text: value,
                label: None,
            };
            count += 1;
        }
    }
    if tag_count > 0 {
        entries[count] = ListInfo::Tags {
            items: &tags[..tag_count],
        };
        count += 1;
    }
    if count > 0 {
        let _ = list_info::append(out, n, request, &entries[..count]);
    }
}

fn text<'a>(card: &Node, selector: &[u8], buffer: &'a mut [u8]) -> &'a str {
    card.select(selector)
        .ok()
        .and_then(|node| node.text(buffer).ok())
        .and_then(|value| core::str::from_utf8(value).ok())
        .unwrap_or_default()
        .trim()
}

fn line<'a>(buffer: &'a mut [u8], prefix: &str, primary: &str, secondary: &str) -> &'a [u8] {
    let mut n = 0;
    if !primary.is_empty() {
        let _ = super::w(buffer, &mut n, prefix.as_bytes());
        for word in primary.split_whitespace() {
            let gap = usize::from(n > prefix.len());
            if n + gap + word.len() > buffer.len() {
                break;
            }
            if gap > 0 {
                buffer[n] = b' ';
                n += 1;
            }
            let _ = super::w(buffer, &mut n, word.as_bytes());
        }
    }
    let separator = " · ".as_bytes();
    if !secondary.is_empty() {
        let gap = if n > 0 { separator.len() } else { 0 };
        if n + gap + secondary.len() <= buffer.len() {
            if gap > 0 {
                let _ = super::w(buffer, &mut n, separator);
            }
            let _ = super::w(buffer, &mut n, secondary.as_bytes());
        }
    }
    &buffer[..n]
}
