// Callers retain their original text_page_image_v1 and setting gates.
// Both writers use the same layout. Alignment is the host's default (left).
fn use_layout(request: &[u8]) -> bool {
    koma_source_sdk::source_protocol::feature(request, b"source_text_layout_v1")
}

// The allocation-free sources need a compile-time JSON literal, while the
// other sources build serde_json values.
macro_rules! notes_layout {
    ($emit:ident) => {
        $emit!({
            "width": 1000, "paddingX": 50, "paddingY": 25,
            "fontSize": 30, "headingSize": 36, "gap": 0,
            "minHeight": 0, "maxHeight": 16384,
            "flow": "joined", "overflow": "fail"
        })
    };
}
