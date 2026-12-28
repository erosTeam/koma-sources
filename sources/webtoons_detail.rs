// SPDX-License-Identifier: Apache-2.0
use koma_source_sdk::host::{self, HtmlDescriptor};
use koma_source_sdk::json_utils::{append_json_escaped, write_bytes};

#[link(wasm_import_module = "koma_host")]
extern "C" {
    #[link_name = "html_select_all"]
    fn select_all(root: i32, selector: *const u8, len: u32, out: *mut i32, capacity: u32) -> i32;
}

struct Elements([i32; 64], usize);

impl Elements {
    fn select(root: HtmlDescriptor, selector: &[u8]) -> Self {
        let mut nodes = Self([0; 64], 0);
        let count = unsafe {
            select_all(
                root.raw(),
                selector.as_ptr(),
                selector.len() as u32,
                nodes.0.as_mut_ptr(),
                core::mem::size_of_val(&nodes.0) as u32,
            )
        };
        nodes.1 = usize::try_from(count).unwrap_or(0).min(nodes.0.len());
        nodes
    }

    fn iter(&self) -> impl Iterator<Item = HtmlDescriptor> + '_ {
        self.0[..self.1]
            .iter()
            .copied()
            .map(HtmlDescriptor::from_raw)
    }
}

impl Drop for Elements {
    fn drop(&mut self) {
        for element in self.iter() {
            let _ = host::html_close(element);
        }
    }
}

fn text(node: HtmlDescriptor, out: &mut [u8]) -> &[u8] {
    match host::html_text(node, out) {
        Ok(n) if n < out.len() => out[..n].trim_ascii(),
        _ => b"",
    }
}

fn is_role(node: HtmlDescriptor) -> bool {
    let mut classes = [0; 128];
    host::html_attr(node, b"class", &mut classes).is_ok_and(|n| {
        n < classes.len()
            && classes[..n]
                .split(u8::is_ascii_whitespace)
                .any(|class| class == b"by")
    })
}

pub(crate) fn status(root: HtmlDescriptor) -> &'static [u8] {
    for (selector, value) in [
        (
            b"#_asideDetail .txt_ico_up".as_slice(),
            b"ongoing".as_slice(),
        ),
        (b"#_asideDetail .txt_ico_completed", b"completed"),
    ] {
        if let Ok(node) = host::html_select(root, selector) {
            let _ = host::html_close(node);
            return value;
        }
    }
    b"unknown"
}

#[derive(Clone, Copy)]
struct Creator {
    name: [u8; 512],
    len: usize,
    artist: bool,
}

pub(crate) struct Creators {
    entries: [Creator; 16],
    count: usize,
}

impl Creators {
    pub(crate) fn read(root: HtmlDescriptor, art_role: &[u8]) -> Self {
        let mut creators = Self {
            entries: [Creator {
                name: [0; 512],
                len: 0,
                artist: false,
            }; 16],
            count: 0,
        };
        // Originals put each creator immediately after its role. Canvas and
        // legacy layouts can have names without any role.
        let elements = Elements::select(root, b".ly_creator_in > *");
        let mut previous_role = None;
        let mut buf = [0; 512];
        for element in elements.iter() {
            if is_role(element) {
                let role = text(element, &mut buf);
                previous_role = (!role.is_empty()).then_some(role == art_role);
            } else if let Some(artist) = previous_role.take() {
                creators.push(text(element, &mut buf), artist);
            }
        }
        if creators.count == 0 {
            let elements = Elements::select(root, b".detail_header .author_area .author");
            for element in elements.iter() {
                creators.push(text_without_button(element, &mut buf), false);
            }
        }
        creators
    }

    fn push(&mut self, name: &[u8], artist: bool) {
        if name.is_empty()
            || self.count == self.entries.len()
            || self.entries[..self.count]
                .iter()
                .any(|entry| entry.artist == artist && &entry.name[..entry.len] == name)
        {
            return;
        }
        let entry = &mut self.entries[self.count];
        entry.name[..name.len()].copy_from_slice(name);
        entry.len = name.len();
        entry.artist = artist;
        self.count += 1;
    }

    pub(crate) fn write(&self, out: &mut [u8], cursor: &mut usize, legacy_author: &[u8]) -> bool {
        write_bytes(out, cursor, b"\"authors\":[")
            && self.write_role(out, cursor, false, legacy_author)
            && write_bytes(out, cursor, b"],\"artists\":[")
            && self.write_role(out, cursor, true, b"")
            && write_bytes(out, cursor, b"]")
    }

    fn write_role(&self, out: &mut [u8], cursor: &mut usize, artist: bool, legacy: &[u8]) -> bool {
        if self.count == 0 && !legacy.is_empty() {
            return quoted(out, cursor, legacy);
        }
        let entries = &self.entries[..self.count];
        let has_role = entries.iter().any(|entry| entry.artist == artist);
        let mut first = true;
        for entry in entries.iter().filter(|entry| !has_role || entry.artist == artist) {
            if (!first && !write_bytes(out, cursor, b","))
                || !quoted(out, cursor, &entry.name[..entry.len])
            {
                return false;
            }
            first = false;
        }
        true
    }
}

fn quoted(out: &mut [u8], cursor: &mut usize, value: &[u8]) -> bool {
    write_bytes(out, cursor, b"\"")
        && append_json_escaped(out, cursor, value)
        && write_bytes(out, cursor, b"\"")
}

pub(crate) fn text_without_button(node: HtmlDescriptor, out: &mut [u8]) -> &[u8] {
    let value = text(node, out);
    if let Ok(button) = host::html_select(node, b"button") {
        let mut label = [0; 512];
        let suffix = text(button, &mut label);
        let _ = host::html_close(button);
        return value.strip_suffix(suffix).unwrap_or(value).trim_ascii();
    }
    value
}
