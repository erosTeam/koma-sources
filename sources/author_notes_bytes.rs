include!("author_notes.rs");

// The caller writes the escaped heading, then the original paragraph array.
pub fn prefix(request: &[u8]) -> &'static [u8] {
    if use_layout(request) {
        concat!(
            r#","image":{"kind":"text","text":{"template":"layout_v1","layout":"#,
            notes_layout!(stringify),
            r#","heading":"#
        ).as_bytes()
    } else {
        br#","image":{"kind":"text","text":{"template":"webtoon-author-notes","heading":"#
    }
}
