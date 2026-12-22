// The site combines multiple genres in one text node; preserve their order.
pub(crate) fn split(text: &[u8]) -> impl Iterator<Item = &[u8]> {
    text.split(|byte| byte.is_ascii_whitespace()).filter(|tag| !tag.is_empty())
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn separates_genres_and_ignores_empty_fields() {
        let values: Vec<&[u8]> = split("  悬疑  奇幻\n恋爱 ".as_bytes()).collect();
        assert_eq!(values, ["悬疑".as_bytes(), "奇幻".as_bytes(), "恋爱".as_bytes()]);
        assert_eq!(split(b" \t ").count(), 0);
        assert_eq!(split(b"a b c d e f g h i").take(8).count(), 8);
    }
}
