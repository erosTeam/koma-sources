include!("author_notes.rs");

use serde_json::{json, Value};

pub fn text(request: &[u8], heading: Option<&str>, paragraphs: Value) -> Value {
    if use_layout(request) {
        json!({
            "template": "layout_v1", "layout": notes_layout!(json),
            "heading": heading.unwrap_or_default(), "paragraphs": paragraphs
        })
    } else {
        let mut text = json!({"template":"webtoon-author-notes","paragraphs":paragraphs});
        if let Some(heading) = heading {
            text["heading"] = json!(heading);
        }
        text
    }
}
