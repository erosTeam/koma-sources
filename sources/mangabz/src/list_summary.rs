//! Provider card boundaries and conservative chapter-label cleanup.
use koma_source_sdk::json_utils::find_subslice;

pub fn item_bounds(html: &[u8], anchor_start: usize, anchor_end: usize) -> Option<(usize, usize)> {
    let before = html.get(..anchor_start)?;
    // The nearest complete opening tag bounds this card; walking backward
    // avoids rescanning all previous cards for every list entry.
    let start = before.windows(4).rposition(|tag| {
        tag.starts_with(b"<li") && matches!(tag[3], b'>' | b' ' | b'\n' | b'\r' | b'\t')
    })?;
    if find_subslice(&before[start..], b"</li>").is_some() { return None; }
    let tail = html.get(anchor_end..)?;
    let end = find_subslice(tail, b"</li>")? + anchor_end;
    let rest = &html[anchor_end..end];
    let mut at = 0;
    while let Some(i) = find_subslice(&rest[at..], b"<li") {
        let p = at + i;
        if matches!(rest.get(p + 3), Some(b'>' | b' ' | b'\n' | b'\r' | b'\t')) { return None; }
        at = p + 3;
    }
    Some((start, end))
}

pub fn chapter_text<'a>(title: &[u8], chapter: &'a [u8]) -> &'a [u8] {
    let (Ok(title), Ok(chapter_str)) = (core::str::from_utf8(title), core::str::from_utf8(chapter)) else { return chapter };
    if title.is_empty() { return chapter; }
    let Some(suffix) = chapter_str.strip_prefix(title) else { return chapter };
    let trimmed = suffix.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, ':' | '：' | '-' | '—' | '–' | '·' | '|' | '｜'));
    if trimmed.is_empty() { return chapter; }
    let separated = trimmed.len() != suffix.len();
    let numbered = trimmed.starts_with('第') && (trimmed.contains('话') || trimmed.contains('話') || trimmed.contains('卷'));
    if separated || numbered { trimmed.as_bytes() } else { chapter }
}
