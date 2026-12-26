//! Bounded Qwik 2 SSR state decoder for XCOMIC page state.
//! Adapted from Keiyoushi QwikState.kt (Apache-2.0).
use alloc::{string::ToString, vec::Vec};

pub type E = &'static str;

const MAX_DEPTH: usize = 64;
const MAX_VALUES: usize = 131072;
const MAX_ARRAYS: usize = 65536;
const MAX_OBJECTS: usize = 16384;
const MAX_EDITION_COUNT: usize = 512;
const MAX_COMIC_IDS: usize = 512;
const MAX_CATEGORIES: usize = 512;
const MAX_KEY_BYTES: usize = 128;
const MAX_TEXT_BYTES: usize = 256;
const MAX_KIND_BYTES: usize = 32;
const MAX_LABEL_BYTES: usize = 512;
const MAX_PATH_BYTES: usize = 512;

#[derive(Clone, Copy)]
struct RawVal {
    kind: u8,
    a: u32,
    b: u32,
}

impl RawVal {
    const fn slice(a: u32, b: u32) -> Self {
        Self { kind: 0, a, b }
    }
    const fn array(a: u32) -> Self {
        Self { kind: 1, a, b: 0 }
    }
    const fn number(v: i32) -> Self {
        Self {
            kind: 2,
            a: v as u32,
            b: 0,
        }
    }
}

#[derive(Clone, Copy)]
struct RawArray {
    start: u32,
    len: u32,
}

fn ws(bytes: &[u8], mut pos: usize) -> usize {
    while pos < bytes.len() && matches!(bytes[pos], b' ' | b'\t' | b'\r' | b'\n') {
        pos += 1;
    }
    pos
}

fn hex4(bytes: &[u8]) -> Option<u32> {
    if bytes.len() != 4 {
        return None;
    }
    let mut value = 0u32;
    for &byte in bytes {
        value = value * 16
            + match byte {
                b'0'..=b'9' => (byte - b'0') as u32,
                b'a'..=b'f' => (byte - b'a' + 10) as u32,
                b'A'..=b'F' => (byte - b'A' + 10) as u32,
                _ => return None,
            };
    }
    Some(value)
}

fn string_end(bytes: &[u8], pos: usize) -> Option<usize> {
    if bytes.get(pos) != Some(&b'"') {
        return None;
    }
    let mut i = pos + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => return Some(i + 1),
            0..=31 => return None,
            b'\\' => {
                i += 1;
                match *bytes.get(i)? {
                    b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => {}
                    b'u' => {
                        let cp = hex4(bytes.get(i + 1..i + 5)?)?;
                        i += 4;
                        if (0xd800..=0xdbff).contains(&cp) {
                            if bytes.get(i + 1..i + 3) != Some(b"\\u") {
                                return None;
                            }
                            let low = hex4(bytes.get(i + 3..i + 7)?)?;
                            if !(0xdc00..=0xdfff).contains(&low) {
                                return None;
                            }
                            i += 6;
                        } else if (0xdc00..=0xdfff).contains(&cp) {
                            return None;
                        }
                    }
                    _ => return None,
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn raw_value_end(bytes: &[u8], pos: usize, depth: usize) -> Option<usize> {
    if depth > MAX_DEPTH {
        return None;
    }
    let p = ws(bytes, pos);
    match *bytes.get(p)? {
        b'"' => string_end(bytes, p),
        b'{' | b'[' => {
            let object = bytes[p] == b'{';
            let close = if object { b'}' } else { b']' };
            let mut i = ws(bytes, p + 1);
            if bytes.get(i) == Some(&close) {
                return Some(i + 1);
            }
            loop {
                if object {
                    i = string_end(bytes, i)?;
                    i = ws(bytes, i);
                    if bytes.get(i) != Some(&b':') {
                        return None;
                    }
                    i = ws(bytes, i + 1);
                }
                i = raw_value_end(bytes, i, depth + 1)?;
                i = ws(bytes, i);
                if bytes.get(i) == Some(&close) {
                    return Some(i + 1);
                }
                if bytes.get(i) != Some(&b',') {
                    return None;
                }
                i = ws(bytes, i + 1);
            }
        }
        b't' => (bytes.get(p..p + 4) == Some(b"true")).then_some(p + 4),
        b'f' => (bytes.get(p..p + 5) == Some(b"false")).then_some(p + 5),
        b'n' => (bytes.get(p..p + 4) == Some(b"null")).then_some(p + 4),
        b'-' | b'0'..=b'9' => {
            let mut i = p;
            if bytes.get(i) == Some(&b'-') {
                i += 1;
            }
            match bytes.get(i) {
                Some(b'0') => i += 1,
                Some(b'1'..=b'9') => {
                    i += 1;
                    while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                        i += 1;
                    }
                }
                _ => return None,
            }
            if bytes.get(i) == Some(&b'.') {
                i += 1;
                let start = i;
                while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                }
                if i == start {
                    return None;
                }
            }
            if matches!(bytes.get(i), Some(b'e' | b'E')) {
                i += 1;
                if matches!(bytes.get(i), Some(b'+' | b'-')) {
                    i += 1;
                }
                let start = i;
                while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                }
                if i == start {
                    return None;
                }
            }
            Some(i)
        }
        _ => None,
    }
}

fn parse_usize_digits(bytes: &[u8]) -> Result<usize, E> {
    if bytes.is_empty() || !bytes.iter().all(u8::is_ascii_digit) {
        return Err("invalid qwik state");
    }
    let mut value = 0usize;
    for &byte in bytes {
        value = value
            .checked_mul(10)
            .and_then(|v| v.checked_add((byte - b'0') as usize))
            .ok_or("invalid qwik state")?;
    }
    Ok(value)
}

fn parse_json_integer(bytes: &[u8]) -> Result<i64, E> {
    let (negative, digits) = match bytes.first() {
        Some(b'-') => (true, &bytes[1..]),
        _ => (false, bytes),
    };
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return Err("invalid qwik state");
    }
    let mut value = 0i64;
    for &byte in digits {
        value = value
            .checked_mul(10)
            .and_then(|v| v.checked_add((byte - b'0') as i64))
            .ok_or("invalid qwik state")?;
    }
    if negative {
        value.checked_neg().ok_or("invalid qwik state")
    } else {
        Ok(value)
    }
}

fn unescape_content(input: &[u8], out: &mut [u8]) -> Result<usize, E> {
    let mut i = 0usize;
    let mut n = 0usize;
    while i < input.len() {
        let byte = input[i];
        i += 1;
        if byte != b'\\' {
            if byte < 32 || byte == b'"' {
                return Err("invalid qwik state");
            }
            if n >= out.len() {
                return Err("catalogue capacity exceeded");
            }
            out[n] = byte;
            n += 1;
            continue;
        }
        let escape = *input.get(i).ok_or("invalid qwik state")?;
        i += 1;
        let decoded = match escape {
            b'"' => b'"',
            b'\\' => b'\\',
            b'/' => b'/',
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'b' => 8,
            b'f' => 12,
            b'u' => {
                let mut cp = hex4(input.get(i..i + 4).ok_or("invalid qwik state")?)
                    .ok_or("invalid qwik state")?;
                i += 4;
                if (0xd800..=0xdbff).contains(&cp) {
                    if input.get(i..i + 2) != Some(b"\\u") {
                        return Err("invalid qwik state");
                    }
                    i += 2;
                    let low = hex4(input.get(i..i + 4).ok_or("invalid qwik state")?)
                        .ok_or("invalid qwik state")?;
                    i += 4;
                    if !(0xdc00..=0xdfff).contains(&low) {
                        return Err("invalid qwik state");
                    }
                    cp = 0x10000 + ((cp - 0xd800) << 10) + (low - 0xdc00);
                } else if (0xdc00..=0xdfff).contains(&cp) {
                    return Err("invalid qwik state");
                }
                let ch = char::from_u32(cp).ok_or("invalid qwik state")?;
                let mut tmp = [0u8; 4];
                let encoded = ch.encode_utf8(&mut tmp).as_bytes();
                if n.checked_add(encoded.len()).map_or(true, |end| end > out.len()) {
                    return Err("catalogue capacity exceeded");
                }
                out[n..n + encoded.len()].copy_from_slice(encoded);
                n += encoded.len();
                continue;
            }
            _ => return Err("invalid qwik state"),
        };
        if n >= out.len() {
            return Err("catalogue capacity exceeded");
        }
        out[n] = decoded;
        n += 1;
    }
    if core::str::from_utf8(&out[..n]).is_err() {
        return Err("invalid qwik state");
    }
    Ok(n)
}

struct Parser<'a> {
    script: &'a [u8],
    pos: usize,
    vals: Vec<RawVal>,
    arrays: Vec<RawArray>,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        self.pos = ws(self.script, self.pos);
    }

    fn value(&mut self, depth: usize) -> Result<RawVal, E> {
        if depth >= MAX_DEPTH {
            return Err("invalid qwik state");
        }
        self.skip_ws();
        let start = self.pos;
        let first = *self.script.get(start).ok_or("invalid qwik state")?;
        if first == b'[' {
            return self.array(depth);
        }
        let end = raw_value_end(self.script, start, depth).ok_or("invalid qwik state")?;
        if end <= start
            || end - start > u32::MAX as usize
            || start > u32::MAX as usize
        {
            return Err("invalid qwik state");
        }
        self.pos = end;
        Ok(RawVal::slice(start as u32, (end - start) as u32))
    }

    fn array(&mut self, depth: usize) -> Result<RawVal, E> {
        if depth >= MAX_DEPTH {
            return Err("invalid qwik state");
        }
        self.pos += 1;
        let mut children: Vec<RawVal> = Vec::new();
        self.skip_ws();
        if self.script.get(self.pos) == Some(&b']') {
            self.pos += 1;
        } else {
            loop {
                let value = self.value(depth + 1)?;
                let total = self
                    .vals
                    .len()
                    .checked_add(children.len())
                    .and_then(|v| v.checked_add(1))
                    .ok_or("catalogue capacity exceeded")?;
                if total > MAX_VALUES {
                    return Err("catalogue capacity exceeded");
                }
                children
                    .try_reserve(1)
                    .map_err(|_| "catalogue capacity exceeded")?;
                children.push(value);
                self.skip_ws();
                match self.script.get(self.pos) {
                    Some(b',') => {
                        self.pos += 1;
                        self.skip_ws();
                    }
                    Some(b']') => {
                        self.pos += 1;
                        break;
                    }
                    _ => return Err("invalid qwik state"),
                }
            }
        }
        let total = self
            .vals
            .len()
            .checked_add(children.len())
            .ok_or("catalogue capacity exceeded")?;
        if total > MAX_VALUES || total > u32::MAX as usize {
            return Err("catalogue capacity exceeded");
        }
        if self.arrays.len() >= MAX_ARRAYS {
            return Err("catalogue capacity exceeded");
        }
        let start = self.vals.len();
        self.vals
            .try_reserve(children.len())
            .map_err(|_| "catalogue capacity exceeded")?;
        self.vals.extend_from_slice(&children);
        let len = children.len();
        let index = self.arrays.len() as u32;
        self.arrays
            .try_reserve(1)
            .map_err(|_| "catalogue capacity exceeded")?;
        self.arrays.push(RawArray {
            start: start as u32,
            len: len as u32,
        });
        Ok(RawVal::array(index))
    }
}

#[derive(Clone, Copy)]
enum RVal {
    Null,
    Bool(bool),
    Num(RawVal),
    StrTok(RawVal),
    StrConst(&'static [u8]),
    Arr(u32),
    Obj(u32),
    EmptyArray,
    EmptyObject,
}

#[derive(Clone, Copy)]
struct Prop {
    typ: i64,
    val: RawVal,
    has_value: bool,
}

pub struct Category {
    pub key: Vec<u8>,
    pub text: Vec<u8>,
    pub kind: Vec<u8>,
    pub sort: i64,
}

pub struct EditionInfo {
    pub id: Vec<u8>,
    pub label: Vec<u8>,
    pub chapter_count: Option<i64>,
    #[allow(dead_code)]
    pub last_public_at: Option<i64>,
}

pub struct TitleInfo {
    pub title_len: usize,
    pub is_merged: Option<bool>,
    pub merged_to: Option<Vec<u8>>,
    pub editions: Vec<EditionInfo>,
}

pub struct Doc<'a> {
    script: &'a [u8],
    vals: Vec<RawVal>,
    arrays: Vec<RawArray>,
    top: u32,
    roots: usize,
}

impl<'a> Doc<'a> {
    pub fn parse(script: &'a [u8]) -> Result<Self, E> {
        let mut parser = Parser {
            script,
            pos: 0,
            vals: Vec::new(),
            arrays: Vec::new(),
        };
        parser.skip_ws();
        let top_value = parser.value(0)?;
        parser.skip_ws();
        if parser.pos != script.len() {
            return Err("invalid qwik state");
        }
        let top = match top_value {
            RawVal {
                kind: 1, a: idx, ..
            } => idx,
            _ => return Err("invalid qwik state"),
        };
        let top_len = parser
            .arrays
            .get(top as usize)
            .ok_or("invalid qwik state")?
            .len as usize;
        if top_len % 2 != 0 || top_len / 2 > 65536 {
            return Err("invalid qwik state");
        }
        let roots = top_len / 2;
        let mut doc = Doc {
            script,
            vals: parser.vals,
            arrays: parser.arrays,
            top,
            roots,
        };
        doc.inline_deep_refs()?;
        Ok(doc)
    }

    fn raw_slice(&self, value: RawVal) -> Result<&'a [u8], E> {
        if value.kind != 0 {
            return Err("invalid qwik state");
        }
        let start = value.a as usize;
        let end = start
            .checked_add(value.b as usize)
            .ok_or("invalid qwik state")?;
        self.script.get(start..end).ok_or("invalid qwik state")
    }

    fn array_range(&self, index: u32) -> Result<(usize, usize), E> {
        let node = self
            .arrays
            .get(index as usize)
            .ok_or("invalid qwik state")?;
        let start = node.start as usize;
        let end = start
            .checked_add(node.len as usize)
            .ok_or("invalid qwik state")?;
        if end > self.vals.len() || start > end {
            return Err("invalid qwik state");
        }
        Ok((start, end))
    }

    fn array(&self, index: u32) -> Result<&[RawVal], E> {
        let (start, end) = self.array_range(index)?;
        self.vals.get(start..end).ok_or("invalid qwik state")
    }

    fn val_at(&self, index: usize) -> Result<RawVal, E> {
        self.vals
            .get(index)
            .copied()
            .ok_or("invalid qwik state")
    }

    fn int_of(&self, value: RawVal) -> Result<i64, E> {
        match value.kind {
            2 => Ok(value.a as i32 as i64),
            0 => parse_json_integer(self.raw_slice(value)?),
            _ => Err("invalid qwik state"),
        }
    }

    fn leading_usize(&self, bytes: &[u8]) -> Result<usize, E> {
        let mut end = 0usize;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
        if end == 0 {
            return Err("invalid qwik state");
        }
        parse_usize_digits(&bytes[..end])
    }

    fn ref_index(&self, value: RawVal) -> Result<usize, E> {
        match value.kind {
            2 => {
                let index = value.a as i32;
                if index < 0 {
                    Err("invalid qwik state")
                } else {
                    Ok(index as usize)
                }
            }
            0 => {
                let slice = self.raw_slice(value)?;
                if slice.first() == Some(&b'"') {
                    if slice.len() < 2 || slice.last() != Some(&b'"') {
                        return Err("invalid qwik state");
                    }
                    let inner = &slice[1..slice.len() - 1];
                    if inner.contains(&b'\\') {
                        let mut buffer = [0u8; 64];
                        let len = unescape_content(inner, &mut buffer)?;
                        self.leading_usize(&buffer[..len])
                    } else {
                        self.leading_usize(inner)
                    }
                } else {
                    self.leading_usize(slice)
                }
            }
            _ => Err("invalid qwik state"),
        }
    }

    fn decode_string_token(&self, token: RawVal, out: &mut [u8]) -> Result<usize, E> {
        let slice = self.raw_slice(token)?;
        if slice.len() < 2 || slice.first() != Some(&b'"') || slice.last() != Some(&b'"') {
            return Err("invalid qwik state");
        }
        unescape_content(&slice[1..slice.len() - 1], out)
    }

    fn decode_string_vec(&self, token: RawVal) -> Result<Vec<u8>, E> {
        let slice = self.raw_slice(token)?;
        if slice.len() < 2 || slice.first() != Some(&b'"') || slice.last() != Some(&b'"') {
            return Err("invalid qwik state");
        }
        let inner = &slice[1..slice.len() - 1];
        let mut out = Vec::new();
        out.try_reserve_exact(inner.len())
            .map_err(|_| "catalogue capacity exceeded")?;
        out.resize(inner.len(), 0);
        let len = unescape_content(inner, &mut out)?;
        out.truncate(len);
        Ok(out)
    }

    fn inline_deep_refs(&mut self) -> Result<(), E> {
        let roots = self.roots;
        let top = self.top;
        for index in 0..roots {
            let (typ, val) = {
                let items = self.array(top)?;
                let pos = index.checked_mul(2).ok_or("invalid qwik state")?;
                let typ = self.int_of(*items.get(pos).ok_or("invalid qwik state")?)?;
                let val = *items.get(pos + 1).ok_or("invalid qwik state")?;
                (typ, val)
            };
            if typ != 1 || val.kind != 0 {
                continue;
            }
            let slice = self.raw_slice(val)?;
            if slice.is_empty() || slice.first() != Some(&b'"') {
                continue;
            }
            let inner = &slice[1..slice.len() - 1];
            let path = if inner.contains(&b'\\') {
                let decoded = self.decode_string_vec(val)?;
                if decoded.len() > MAX_PATH_BYTES {
                    return Err("invalid qwik state");
                }
                if !decoded.contains(&b' ') {
                    continue;
                }
                decoded
            } else {
                if !inner.contains(&b' ') {
                    continue;
                }
                if inner.len() > MAX_PATH_BYTES {
                    return Err("invalid qwik state");
                }
                let mut copy = Vec::new();
                copy.try_reserve_exact(inner.len())
                    .map_err(|_| "catalogue capacity exceeded")?;
                copy.extend_from_slice(inner);
                copy
            };
            let mut parent_arr = top;
            let mut value = RawVal::array(top);
            let mut last_pos = 0usize;
            let mut final_type = 0i64;
            let mut final_val = RawVal::number(0);
            let mut steps = 0usize;
            for part in path.split(|b| *b == b' ') {
                steps += 1;
                if steps > 64 || part.is_empty() {
                    return Err("invalid qwik state");
                }
                let step = parse_usize_digits(part)?;
                let pos = step.checked_mul(2).ok_or("invalid qwik state")?;
                let arr_index = match value {
                    RawVal {
                        kind: 1, a: index, ..
                    } => index,
                    _ => return Err("invalid qwik state"),
                };
                let (start, end) = self.array_range(arr_index)?;
                let len = end - start;
                if pos.checked_add(2).map_or(true, |need| need > len) {
                    return Err("invalid qwik state");
                }
                parent_arr = arr_index;
                last_pos = pos;
                let mut nested_type = self.int_of(self.val_at(start + pos)?)?;
                let mut nested_value = self.val_at(start + pos + 1)?;
                if nested_type == 1 {
                    let target = self.ref_index(nested_value)?;
                    if target >= roots {
                        return Err("invalid qwik state");
                    }
                    let (ts, te) = self.array_range(top)?;
                    let tlen = te - ts;
                    let tpos = target.checked_mul(2).ok_or("invalid qwik state")?;
                    if tpos.checked_add(2).map_or(true, |need| need > tlen) {
                        return Err("invalid qwik state");
                    }
                    nested_type = self.int_of(self.val_at(ts + tpos)?)?;
                    nested_value = self.val_at(ts + tpos + 1)?;
                }
                final_type = nested_type;
                final_val = nested_value;
                value = nested_value;
            }
            if steps == 0 {
                return Err("invalid qwik state");
            }
            let (ps, pe) = self.array_range(parent_arr)?;
            let parent_pos = ps
                .checked_add(last_pos)
                .ok_or("invalid qwik state")?;
            if parent_pos
                .checked_add(2)
                .map_or(true, |end| end > pe)
            {
                return Err("invalid qwik state");
            }
            let (ts, te) = self.array_range(top)?;
            let top_pos = ts.checked_add(index * 2).ok_or("invalid qwik state")?;
            if top_pos.checked_add(2).map_or(true, |end| end > te) {
                return Err("invalid qwik state");
            }
            if final_type < i32::MIN as i64
                || final_type > i32::MAX as i64
                || index > i32::MAX as usize
            {
                return Err("invalid qwik state");
            }
            if let Some(slot) = self.vals.get_mut(parent_pos) {
                *slot = RawVal::number(1);
            } else {
                return Err("invalid qwik state");
            }
            if let Some(slot) = self.vals.get_mut(parent_pos + 1) {
                *slot = RawVal::number(index as i32);
            } else {
                return Err("invalid qwik state");
            }
            if let Some(slot) = self.vals.get_mut(top_pos) {
                *slot = RawVal::number(final_type as i32);
            } else {
                return Err("invalid qwik state");
            }
            if let Some(slot) = self.vals.get_mut(top_pos + 1) {
                *slot = final_val;
            } else {
                return Err("invalid qwik state");
            }
        }
        Ok(())
    }

    fn key_matches(&self, key_type: i64, key_value: RawVal, key: &[u8]) -> Result<bool, E> {
        if key_type == 0 && key_value.kind == 0 {
            let slice = self.raw_slice(key_value)?;
            if slice.len() >= 2 && slice.first() == Some(&b'"') && slice.last() == Some(&b'"') {
                let inner = &slice[1..slice.len() - 1];
                if !inner.contains(&b'\\') {
                    return Ok(inner == key);
                }
                if inner.len() <= 512 {
                    let mut buffer = [0u8; 512];
                    let len = unescape_content(inner, &mut buffer)?;
                    return Ok(&buffer[..len] == key);
                }
                return Ok(false);
            }
        }
        let mut stack = [u32::MAX; 64];
        let value = self.resolve_slot(key_type, key_value, &mut stack, 0)?;
        match value {
            RVal::StrTok(token) => {
                let mut buffer = [0u8; 512];
                let len = self.decode_string_token(token, &mut buffer)?;
                Ok(&buffer[..len] == key)
            }
            RVal::StrConst(bytes) => Ok(bytes == key),
            _ => Ok(false),
        }
    }

    fn prop(&self, object: u32, key: &[u8]) -> Result<Option<Prop>, E> {
        let items = self.array(object)?;
        let len = items.len();
        if len % 2 != 0 {
            return Err("invalid qwik state");
        }
        let mut found = None;
        let mut offset = 0usize;
        while offset < len {
            let key_type = self.int_of(items[offset])?;
            let key_value = items[offset + 1];
            if self.key_matches(key_type, key_value, key)? {
                if offset + 2 < len {
                    if offset + 3 >= len {
                        return Err("invalid qwik state");
                    }
                    let value_type = self.int_of(items[offset + 2])?;
                    let value = items[offset + 3];
                    found = Some(Prop {
                        typ: value_type,
                        val: value,
                        has_value: true,
                    });
                } else {
                    found = Some(Prop {
                        typ: 0,
                        val: RawVal::number(0),
                        has_value: false,
                    });
                }
            }
            offset += 4;
        }
        Ok(found)
    }

    fn has_key(&self, object: u32, key: &[u8]) -> Result<bool, E> {
        let items = self.array(object)?;
        let len = items.len();
        if len % 2 != 0 {
            return Err("invalid qwik state");
        }
        let mut offset = 0usize;
        while offset < len {
            let key_type = self.int_of(items[offset])?;
            if self.key_matches(key_type, items[offset + 1], key)? {
                return Ok(true);
            }
            offset += 4;
        }
        Ok(false)
    }

    fn resolve_slot(
        &self,
        typ: i64,
        value: RawVal,
        stack: &mut [u32; 64],
        depth: usize,
    ) -> Result<RVal, E> {
        if depth >= stack.len() {
            return Err("invalid qwik state");
        }
        match typ {
            0 => {
                if value.kind == 2 {
                    return Ok(RVal::Num(value));
                }
                if value.kind != 0 {
                    return Err("invalid qwik state");
                }
                let slice = self.raw_slice(value)?;
                match slice.first() {
                    Some(b'"') => Ok(RVal::StrTok(value)),
                    Some(b't') if slice == b"true" => Ok(RVal::Bool(true)),
                    Some(b'f') if slice == b"false" => Ok(RVal::Bool(false)),
                    Some(b'n') if slice == b"null" => Ok(RVal::Null),
                    Some(b'-') | Some(b'0'..=b'9') => Ok(RVal::Num(value)),
                    Some(b'{') => Ok(RVal::Null),
                    _ => Err("invalid qwik state"),
                }
            }
            1 => {
                let target = self.ref_index(value)?;
                if target >= self.roots {
                    return Err("invalid qwik state");
                }
                let target32 = target as u32;
                if stack[..depth].contains(&target32) {
                    return Ok(RVal::Null);
                }
                stack[depth] = target32;
                let (start, end) = self.array_range(self.top)?;
                let len = end - start;
                let pos = target.checked_mul(2).ok_or("invalid qwik state")?;
                if pos.checked_add(2).map_or(true, |need| need > len) {
                    return Err("invalid qwik state");
                }
                let next_type = self.int_of(self.val_at(start + pos)?)?;
                let next_value = self.val_at(start + pos + 1)?;
                self.resolve_slot(next_type, next_value, stack, depth + 1)
            }
            3 => {
                let index = self.int_of(value)?;
                match index {
                    0 | 1 => Ok(RVal::Null),
                    2 => Ok(RVal::Bool(true)),
                    3 => Ok(RVal::Bool(false)),
                    4 => Ok(RVal::StrConst(b"")),
                    5 => Ok(RVal::EmptyArray),
                    6 => Ok(RVal::EmptyObject),
                    18 => Ok(RVal::StrConst(b":")),
                    19 => Ok(RVal::StrConst(b".")),
                    20 => Ok(RVal::StrConst(b"id")),
                    21 => Ok(RVal::StrConst(b"ref")),
                    _ => Ok(RVal::Null),
                }
            }
            4 => match value {
                RawVal {
                    kind: 1, a: index, ..
                } => Ok(RVal::Arr(index)),
                _ => Err("invalid qwik state"),
            },
            5 => match value {
                RawVal {
                    kind: 1, a: index, ..
                } => Ok(RVal::Obj(index)),
                _ => Ok(RVal::EmptyObject),
            },
            35 => {
                let arr_index = match value {
                    RawVal {
                        kind: 1, a: index, ..
                    } => index,
                    _ => return Err("invalid qwik state"),
                };
                let (start, end) = self.array_range(arr_index)?;
                if end - start < 2 {
                    return Err("invalid qwik state");
                }
                let inner_type = self.int_of(self.val_at(start)?)?;
                let inner_value = self.val_at(start + 1)?;
                self.resolve_slot(inner_type, inner_value, stack, depth + 1)
            }
            _ => Ok(RVal::Null),
        }
    }

    fn resolve_prop(&self, prop: Prop, stack: &mut [u32; 64]) -> Result<RVal, E> {
        if !prop.has_value {
            return Ok(RVal::Null);
        }
        self.resolve_slot(prop.typ, prop.val, stack, 0)
    }

    fn try_field_string(&self, object: u32, key: &[u8]) -> Result<Option<Vec<u8>>, E> {
        let Some(prop) = self.prop(object, key)? else {
            return Ok(None);
        };
        let mut stack = [u32::MAX; 64];
        match self.resolve_prop(prop, &mut stack)? {
            RVal::Null => Ok(None),
            RVal::StrTok(token) => Ok(Some(self.decode_string_vec(token)?)),
            RVal::StrConst(bytes) => Ok(Some(bytes.to_vec())),
            _ => Ok(None),
        }
    }

    fn field_string_optional(&self, object: u32, key: &[u8]) -> Result<Option<Vec<u8>>, E> {
        let Some(prop) = self.prop(object, key)? else {
            return Ok(None);
        };
        let mut stack = [u32::MAX; 64];
        match self.resolve_prop(prop, &mut stack)? {
            RVal::Null => Ok(None),
            RVal::StrTok(token) => Ok(Some(self.decode_string_vec(token)?)),
            RVal::StrConst(bytes) => Ok(Some(bytes.to_vec())),
            _ => Err("invalid qwik state"),
        }
    }

    fn field_string_required(&self, object: u32, key: &[u8]) -> Result<Vec<u8>, E> {
        self.field_string_optional(object, key)?
            .ok_or("invalid qwik state")
    }

    fn field_bool_optional(&self, object: u32, key: &[u8]) -> Result<Option<bool>, E> {
        let Some(prop) = self.prop(object, key)? else {
            return Ok(None);
        };
        let mut stack = [u32::MAX; 64];
        match self.resolve_prop(prop, &mut stack)? {
            RVal::Null => Ok(None),
            RVal::Bool(value) => Ok(Some(value)),
            _ => Err("invalid qwik state"),
        }
    }

    fn field_int_optional(&self, object: u32, key: &[u8]) -> Result<Option<i64>, E> {
        let Some(prop) = self.prop(object, key)? else {
            return Ok(None);
        };
        let mut stack = [u32::MAX; 64];
        match self.resolve_prop(prop, &mut stack)? {
            RVal::Null => Ok(None),
            RVal::Num(value) => Ok(Some(self.int_of(value)?)),
            _ => Err("invalid qwik state"),
        }
    }

    fn field_int_required(&self, object: u32, key: &[u8]) -> Result<i64, E> {
        self.field_int_optional(object, key)?
            .ok_or("invalid qwik state")
    }

    fn field_number_token(&self, object: u32, key: &[u8]) -> Result<Option<Vec<u8>>, E> {
        let Some(prop) = self.prop(object, key)? else {
            return Ok(None);
        };
        let mut stack = [u32::MAX; 64];
        match self.resolve_prop(prop, &mut stack)? {
            RVal::Null => Ok(None),
            RVal::Num(value) => {
                if value.kind == 0 {
                    let slice = self.raw_slice(value)?;
                    if slice.is_empty() || slice.len() > 128 {
                        return Err("invalid qwik state");
                    }
                    let mut out = Vec::new();
                    out.try_reserve_exact(slice.len())
                        .map_err(|_| "catalogue capacity exceeded")?;
                    out.extend_from_slice(slice);
                    Ok(Some(out))
                } else if value.kind == 2 {
                    let text = (value.a as i32).to_string();
                    Ok(Some(text.into_bytes()))
                } else {
                    Err("invalid qwik state")
                }
            }
            _ => Err("invalid qwik state"),
        }
    }

    fn field_string_array_optional(
        &self,
        object: u32,
        key: &[u8],
    ) -> Result<Option<Vec<Vec<u8>>>, E> {
        let Some(prop) = self.prop(object, key)? else {
            return Ok(None);
        };
        let mut stack = [u32::MAX; 64];
        match self.resolve_prop(prop, &mut stack)? {
            RVal::Null => Ok(None),
            RVal::EmptyArray => Ok(Some(Vec::new())),
            RVal::Arr(index) => {
                let (start, end) = self.array_range(index)?;
                let len = end - start;
                if len % 2 != 0 {
                    return Err("invalid qwik state");
                }
                let mut out = Vec::new();
                out.try_reserve(4)
                    .map_err(|_| "catalogue capacity exceeded")?;
                let mut offset = 0usize;
                while offset < len {
                    let elem_type = self.int_of(self.val_at(start + offset)?)?;
                    let elem_value = self.val_at(start + offset + 1)?;
                    let mut elem_stack = [u32::MAX; 64];
                    match self.resolve_slot(elem_type, elem_value, &mut elem_stack, 0)? {
                        RVal::StrTok(token) => {
                            let decoded = self.decode_string_vec(token)?;
                            out.try_reserve(1)
                                .map_err(|_| "catalogue capacity exceeded")?;
                            out.push(decoded);
                        }
                        RVal::StrConst(bytes) => {
                            out.try_reserve(1)
                                .map_err(|_| "catalogue capacity exceeded")?;
                            out.push(bytes.to_vec());
                        }
                        _ => return Err("invalid qwik state"),
                    }
                    offset += 2;
                }
                Ok(Some(out))
            }
            _ => Err("invalid qwik state"),
        }
    }

    fn field_last_public_at(&self, object: u32) -> Result<Option<i64>, E> {
        let Some(prop) = self.prop(object, b"chapterNode_up_to")? else {
            return Ok(None);
        };
        let mut stack = [u32::MAX; 64];
        let node = match self.resolve_prop(prop, &mut stack)? {
            RVal::Null => return Ok(None),
            RVal::Obj(index) => index,
            _ => return Err("invalid qwik state"),
        };
        let Some(data_prop) = self.prop(node, b"data")? else {
            return Ok(None);
        };
        let mut data_stack = [u32::MAX; 64];
        let data = match self.resolve_prop(data_prop, &mut data_stack)? {
            RVal::Null => return Ok(None),
            RVal::Obj(index) => index,
            _ => return Err("invalid qwik state"),
        };
        self.field_int_optional(data, b"datePublic")
    }

    fn collect_objects(&self) -> Result<Vec<u32>, E> {
        let mut root_state = Vec::new();
        root_state
            .try_reserve_exact(self.roots)
            .map_err(|_| "catalogue capacity exceeded")?;
        root_state.resize(self.roots, 0);
        let mut objects = Vec::new();
        objects
            .try_reserve(64)
            .map_err(|_| "catalogue capacity exceeded")?;
        let mut walker = Walker {
            doc: self,
            root_state,
            objects,
        };
        for index in 0..self.roots {
            walker.visit_root(index, 0)?;
        }
        Ok(walker.objects)
    }

    fn validate_identity(bytes: &[u8]) -> Result<(), E> {
        if bytes.is_empty()
            || bytes.len() > 64
            || bytes
                .iter()
                .any(|c| !c.is_ascii_alphanumeric() && *c != b'_' && *c != b'-')
        {
            Err("invalid identity")
        } else {
            Ok(())
        }
    }

    pub fn find_categories(&self) -> Result<Option<Vec<Category>>, E> {
        let objects = self.collect_objects()?;
        let mut container = None;
        for &object in &objects {
            if self.has_key(object, b"_categorys")? {
                container = Some(object);
                break;
            }
        }
        let object = match container {
            Some(object) => object,
            None => return Ok(None),
        };
        let Some(prop) = self.prop(object, b"_categorys")? else {
            return Err("invalid qwik state");
        };
        let mut stack = [u32::MAX; 64];
        let categories = match self.resolve_prop(prop, &mut stack)? {
            RVal::Obj(index) => index,
            _ => return Err("invalid qwik state"),
        };
        let (start, end) = self.array_range(categories)?;
        let len = end - start;
        if len % 2 != 0 {
            return Err("invalid qwik state");
        }
        let mut out: Vec<Category> = Vec::new();
        out.try_reserve(16)
            .map_err(|_| "catalogue capacity exceeded")?;
        let mut keys: Vec<Vec<u8>> = Vec::new();
        keys.try_reserve(16)
            .map_err(|_| "catalogue capacity exceeded")?;
        let mut offset = 0usize;
        while offset < len {
            let key_type = self.int_of(self.val_at(start + offset)?)?;
            let key_value = self.val_at(start + offset + 1)?;
            let key = {
                let mut key_stack = [u32::MAX; 64];
                match self.resolve_slot(key_type, key_value, &mut key_stack, 0)? {
                    RVal::StrTok(token) => self.decode_string_vec(token)?,
                    RVal::StrConst(bytes) => bytes.to_vec(),
                    _ => return Err("invalid qwik state"),
                }
            };
            if key.is_empty() || key.len() > MAX_KEY_BYTES {
                return Err("catalogue capacity exceeded");
            }
            if offset + 2 >= len {
                return Err("invalid qwik state");
            }
            let value_type = self.int_of(self.val_at(start + offset + 2)?)?;
            let value = self.val_at(start + offset + 3)?;
            let mut value_stack = [u32::MAX; 64];
            let category = match self.resolve_slot(value_type, value, &mut value_stack, 0)? {
                RVal::Obj(index) => index,
                _ => return Err("invalid qwik state"),
            };
            let text = self.field_string_required(category, b"text")?;
            if text.len() > MAX_TEXT_BYTES {
                return Err("catalogue capacity exceeded");
            }
            let kind = self.field_string_required(category, b"type")?;
            if kind.len() > MAX_KIND_BYTES {
                return Err("catalogue capacity exceeded");
            }
            let sort = self.field_int_required(category, b"sort")?;
            if keys.iter().any(|existing| existing == &key) {
                return Err("invalid qwik state");
            }
            if out.len() >= MAX_CATEGORIES {
                return Err("catalogue capacity exceeded");
            }
            keys.try_reserve(1)
                .map_err(|_| "catalogue capacity exceeded")?;
            keys.push(key.clone());
            out.try_reserve(1)
                .map_err(|_| "catalogue capacity exceeded")?;
            out.push(Category {
                key,
                text,
                kind,
                sort,
            });
            offset += 4;
        }
        let mut i = 1usize;
        while i < out.len() {
            let mut j = i;
            while j > 0 && out[j - 1].sort > out[j].sort {
                out.swap(j - 1, j);
                j -= 1;
            }
            i += 1;
        }
        Ok(Some(out))
    }

    pub fn find_title(
        &self,
        requested_id: &[u8],
        language: &[u8],
        title_out: &mut [u8],
    ) -> Result<Option<TitleInfo>, E> {
        let objects = self.collect_objects()?;
        let mut target = None;
        for &object in &objects {
            if let Some(id) = self.try_field_string(object, b"id")? {
                if id == requested_id && self.has_key(object, b"comic_ids")? {
                    target = Some(object);
                    break;
                }
            }
        }
        let object = match target {
            Some(object) => object,
            None => return Ok(None),
        };
        let actual_id = self.field_string_required(object, b"id")?;
        if actual_id != requested_id {
            return Err("title identity mismatch");
        }
        let comic_ids = self
            .field_string_array_optional(object, b"comic_ids")?
            .unwrap_or_default();
        if comic_ids.len() > MAX_COMIC_IDS {
            return Err("catalogue capacity exceeded");
        }
        for (index, comic_id) in comic_ids.iter().enumerate() {
            Self::validate_identity(comic_id)?;
            if comic_ids[..index].iter().any(|other| other == comic_id) {
                return Err("duplicate edition identity");
            }
        }
        let is_merged = self.field_bool_optional(object, b"is_merged")?;
        let merged_to = self.field_string_optional(object, b"merged_to")?;
        let mut seen_ids: Vec<Vec<u8>> = Vec::new();
        seen_ids
            .try_reserve(16)
            .map_err(|_| "catalogue capacity exceeded")?;
        let mut editions: Vec<EditionInfo> = Vec::new();
        editions
            .try_reserve(8)
            .map_err(|_| "catalogue capacity exceeded")?;
        for &candidate in &objects {
            let Some(id) = self.try_field_string(candidate, b"id")? else {
                continue;
            };
            if !comic_ids.iter().any(|comic_id| comic_id == &id) {
                continue;
            }
            if !self.has_key(candidate, b"chaps_normal")? {
                continue;
            }
            if seen_ids.iter().any(|existing| existing == &id) {
                continue;
            }
            seen_ids
                .try_reserve(1)
                .map_err(|_| "catalogue capacity exceeded")?;
            seen_ids.push(id.clone());
            let sub_name = self.field_string_optional(candidate, b"subName")?;
            let db_status = self.field_string_optional(candidate, b"dbStatus")?;
            let is_public = self.field_bool_optional(candidate, b"isPublic")?;
            let translated = self.field_string_optional(candidate, b"translatedLanguage")?;
            let chapter_count = self.field_int_optional(candidate, b"chaps_normal")?;
            let last_public_at = self.field_last_public_at(candidate)?;
            let live = is_public != Some(false)
                && (db_status.is_none() || db_status.as_deref() == Some(&b"normal"[..]));
            if !live || translated.as_deref() != Some(language) {
                continue;
            }
            let label = sub_name.unwrap_or_default();
            if label.len() > MAX_LABEL_BYTES {
                return Err("catalogue capacity exceeded");
            }
            if editions.len() >= MAX_EDITION_COUNT {
                return Err("catalogue capacity exceeded");
            }
            editions
                .try_reserve(1)
                .map_err(|_| "catalogue capacity exceeded")?;
            editions.push(EditionInfo {
                id,
                label,
                chapter_count,
                last_public_at,
            });
        }
        let mut index = 1usize;
        while index < editions.len() {
            let mut j = index;
            while j > 0 && editions[j - 1].id > editions[j].id {
                editions.swap(j - 1, j);
                j -= 1;
            }
            index += 1;
        }

        let title = self.field_string_required(object, b"title")?;
        let cover_local = self.field_string_optional(object, b"cover_local_url")?;
        let cover = self.field_string_optional(object, b"cover_url")?;
        let content_rating = self.field_string_optional(object, b"content_rating_id")?;
        let authors = self.field_string_array_optional(object, b"authors")?;
        let status = self.field_string_optional(object, b"status")?;
        let description = self.field_string_optional(object, b"description")?;
        let genres = self.field_string_array_optional(object, b"genre_ids")?;
        let vote_avg = self.field_number_token(object, b"vote_avg")?;
        let total_reviews = self.field_int_optional(object, b"total_reviews")?;

        let mut writer = Writer::new(title_out);
        writer.put(b"{")?;
        writer.key(b"id")?;
        writer.json_string(requested_id)?;
        writer.key(b"title")?;
        writer.json_string(&title)?;
        if let Some(value) = cover_local {
            writer.key(b"cover_local_url")?;
            writer.json_string(&value)?;
        }
        if let Some(value) = cover {
            writer.key(b"cover_url")?;
            writer.json_string(&value)?;
        }
        if let Some(value) = content_rating {
            writer.key(b"content_rating_id")?;
            writer.json_string(&value)?;
        }
        if let Some(values) = authors {
            writer.key(b"authors")?;
            writer.json_string_array(&values)?;
        }
        if let Some(value) = status {
            writer.key(b"status")?;
            writer.json_string(&value)?;
        }
        if let Some(value) = description {
            writer.key(b"description")?;
            writer.json_string(&value)?;
        }
        if let Some(values) = genres {
            writer.key(b"genre_ids")?;
            writer.json_string_array(&values)?;
        }
        if let Some(value) = vote_avg {
            writer.key(b"vote_avg")?;
            writer.put(&value)?;
        }
        if let Some(value) = total_reviews {
            writer.key(b"total_reviews")?;
            writer.integer(value)?;
        }
        writer.key(b"comic_ids")?;
        writer.json_string_array(&comic_ids)?;
        writer.put(b"}")?;
        let title_len = writer.n;
        Ok(Some(TitleInfo {
            title_len,
            is_merged,
            merged_to,
            editions,
        }))
    }
}

struct Walker<'s, 'a> {
    doc: &'s Doc<'a>,
    root_state: Vec<u8>,
    objects: Vec<u32>,
}

impl<'s, 'a> Walker<'s, 'a> {
    fn visit_root(&mut self, index: usize, depth: usize) -> Result<(), E> {
        if index >= self.doc.roots || depth > 128 {
            return Err("invalid qwik state");
        }
        let state = self
            .root_state
            .get(index)
            .copied()
            .ok_or("invalid qwik state")?;
        if state != 0 {
            return Ok(());
        }
        if let Some(slot) = self.root_state.get_mut(index) {
            *slot = 1;
        } else {
            return Err("invalid qwik state");
        }
        let doc = self.doc;
        let (start, end) = doc.array_range(doc.top)?;
        let len = end - start;
        let pos = index.checked_mul(2).ok_or("invalid qwik state")?;
        if pos.checked_add(2).map_or(true, |need| need > len) {
            return Err("invalid qwik state");
        }
        let typ = doc.int_of(doc.val_at(start + pos)?)?;
        let value = doc.val_at(start + pos + 1)?;
        self.visit_slot(typ, value, depth + 1)?;
        if let Some(slot) = self.root_state.get_mut(index) {
            *slot = 2;
        }
        Ok(())
    }

    fn visit_slot(&mut self, typ: i64, value: RawVal, depth: usize) -> Result<(), E> {
        if depth > 128 {
            return Err("invalid qwik state");
        }
        let doc = self.doc;
        match typ {
            1 => {
                let target = doc.ref_index(value)?;
                self.visit_root(target, depth)?;
            }
            4 => {
                let array = match value {
                    RawVal {
                        kind: 1, a: index, ..
                    } => index,
                    _ => return Err("invalid qwik state"),
                };
                let (start, end) = doc.array_range(array)?;
                let len = end - start;
                if len % 2 != 0 {
                    return Err("invalid qwik state");
                }
                let mut offset = 0usize;
                while offset < len {
                    let elem_type = doc.int_of(doc.val_at(start + offset)?)?;
                    let elem_value = doc.val_at(start + offset + 1)?;
                    self.visit_slot(elem_type, elem_value, depth + 1)?;
                    offset += 2;
                }
            }
            5 => {
                let array = match value {
                    RawVal {
                        kind: 1, a: index, ..
                    } => index,
                    _ => return Ok(()),
                };
                let (start, end) = doc.array_range(array)?;
                let len = end - start;
                if len % 2 != 0 {
                    return Err("invalid qwik state");
                }
                if self.objects.len() >= MAX_OBJECTS {
                    return Err("catalogue capacity exceeded");
                }
                self.objects
                    .try_reserve(1)
                    .map_err(|_| "catalogue capacity exceeded")?;
                self.objects.push(array);
                let mut offset = 0usize;
                while offset < len {
                    let _key_type = doc.int_of(doc.val_at(start + offset)?)?;
                    if offset + 2 < len {
                        if offset + 3 >= len {
                            return Err("invalid qwik state");
                        }
                        let value_type = doc.int_of(doc.val_at(start + offset + 2)?)?;
                        let value_value = doc.val_at(start + offset + 3)?;
                        self.visit_slot(value_type, value_value, depth + 1)?;
                    }
                    offset += 4;
                }
            }
            35 => {
                let array = match value {
                    RawVal {
                        kind: 1, a: index, ..
                    } => index,
                    _ => return Err("invalid qwik state"),
                };
                let (start, end) = doc.array_range(array)?;
                if end - start < 2 {
                    return Err("invalid qwik state");
                }
                let inner_type = doc.int_of(doc.val_at(start)?)?;
                let inner_value = doc.val_at(start + 1)?;
                self.visit_slot(inner_type, inner_value, depth + 1)?;
            }
            _ => {}
        }
        Ok(())
    }
}

struct Writer<'o> {
    out: &'o mut [u8],
    n: usize,
    first: bool,
}

impl<'o> Writer<'o> {
    fn new(out: &'o mut [u8]) -> Self {
        Self {
            out,
            n: 0,
            first: true,
        }
    }

    fn put(&mut self, bytes: &[u8]) -> Result<(), E> {
        let end = self
            .n
            .checked_add(bytes.len())
            .ok_or("catalogue capacity exceeded")?;
        if end > self.out.len() {
            return Err("catalogue capacity exceeded");
        }
        self.out
            .get_mut(self.n..end)
            .ok_or("catalogue capacity exceeded")?
            .copy_from_slice(bytes);
        self.n = end;
        Ok(())
    }

    fn key(&mut self, key: &[u8]) -> Result<(), E> {
        if !self.first {
            self.put(b",")?;
        }
        self.first = false;
        self.put(b"\"")?;
        self.put(key)?;
        self.put(b"\":")
    }

    fn json_string(&mut self, bytes: &[u8]) -> Result<(), E> {
        self.put(b"\"")?;
        for &byte in bytes {
            match byte {
                b'"' => self.put(b"\\\"")?,
                b'\\' => self.put(b"\\\\")?,
                8 => self.put(b"\\b")?,
                12 => self.put(b"\\f")?,
                10 => self.put(b"\\n")?,
                13 => self.put(b"\\r")?,
                9 => self.put(b"\\t")?,
                0..=31 => {
                    let hex = b"0123456789abcdef";
                    self.put(b"\\u00")?;
                    let hi = *hex
                        .get((byte >> 4) as usize)
                        .ok_or("catalogue capacity exceeded")?;
                    let lo = *hex
                        .get((byte & 15) as usize)
                        .ok_or("catalogue capacity exceeded")?;
                    self.put(&[hi, lo])?;
                }
                _ => self.put(&[byte])?,
            }
        }
        self.put(b"\"")
    }

    fn json_string_array(&mut self, values: &[Vec<u8>]) -> Result<(), E> {
        self.put(b"[")?;
        for (index, value) in values.iter().enumerate() {
            if index > 0 {
                self.put(b",")?;
            }
            self.json_string(value)?;
        }
        self.put(b"]")
    }

    fn integer(&mut self, value: i64) -> Result<(), E> {
        let mut buffer = [0u8; 24];
        let mut pos = buffer.len();
        let negative = value < 0;
        let mut magnitude = if negative {
            value.checked_neg().ok_or("catalogue capacity exceeded")? as u64
        } else {
            value as u64
        };
        loop {
            pos -= 1;
            if let Some(slot) = buffer.get_mut(pos) {
                *slot = b'0' + (magnitude % 10) as u8;
            } else {
                return Err("catalogue capacity exceeded");
            }
            magnitude /= 10;
            if magnitude == 0 {
                break;
            }
        }
        if negative {
            pos -= 1;
            if let Some(slot) = buffer.get_mut(pos) {
                *slot = b'-';
            } else {
                return Err("catalogue capacity exceeded");
            }
        }
        self.put(&buffer[pos..])
    }
}
