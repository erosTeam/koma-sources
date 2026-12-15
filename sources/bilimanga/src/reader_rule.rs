use super::{find_subslice, R};

const ORDER_ERROR: &str = "reader_order_unavailable";
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

pub(super) struct ReaderRule {
    pub fixed_pages: usize,
    pub seed_multiplier: u64,
    pub seed_offset: u64,
    pub multiplier: u64,
    pub increment: u64,
    pub modulus: u64,
}

// Only reuse already verified rules when a chapter names that exact script
// version and the static-file origin rejects the request. A new version must
// supply its own rule; an unknown version never borrows a previous order.
pub(super) fn known_version(version: &[u8]) -> Option<ReaderRule> {
    let (seed_multiplier, seed_offset) = match version {
        b"ab-4f0c72ac850f7efe436249ae" => (689, 149),
        b"ab-6b570ad359b9c376121121b8" => (281, 309),
        _ => return None,
    };
    Some(ReaderRule {
        fixed_pages: 5,
        seed_multiplier,
        seed_offset,
        multiplier: 9302,
        increment: 49397,
        modulus: 233280,
    })
}

// The marked website block encodes integer literals as sums and products.
// This reads the confirmed permutation shape and numeric expressions only.
pub(super) fn parse(script: &[u8]) -> R<ReaderRule> {
    let section = after(script, b"/* JIEQI_READER_RULES_BEGIN */")?;
    let section = before(section, b"/* JIEQI_READER_RULES_END */")?;
    let seed = find_subslice(section, b"=Number(").ok_or(ORDER_ERROR)?;
    let mut declarations = section[..seed].rsplitn(3, |b| *b == b',');
    declarations.next().ok_or(ORDER_ERROR)?; // computed seed binding
    if !declarations.next().ok_or(ORDER_ERROR)?.ends_with(b"=[]") {
        return Err(ORDER_ERROR);
    }
    let fixed = declarations.next().ok_or(ORDER_ERROR)?;
    let fixed = fixed.rsplit(|b| *b == b'=').next().ok_or(ORDER_ERROR)?;
    let fixed_pages = usize::try_from(Cursor(fixed).expression()?).map_err(|_| ORDER_ERROR)?;
    let mut cursor = Cursor(&section[seed + b"=Number(".len()..]);
    cursor.identifier()?;
    cursor.expect(b")*")?;
    let seed_multiplier = cursor.number_group()?;
    cursor.expect(b"+")?;
    let seed_offset = cursor.number_group()?;
    cursor.expect(b",")?;
    let state = cursor.identifier()?;
    cursor.expect(b"=")?;
    cursor.identifier()?;
    cursor.expect(b";for(")?;
    cursor.0 = after(cursor.0, b";for(")?;
    let condition = before(cursor.0, b"){")?;
    if !condition.ends_with(b"--") {
        return Err(ORDER_ERROR);
    }
    cursor.0 = after(cursor.0, b"){")?;
    cursor.expect(state)?;
    cursor.expect(b"=(")?;
    cursor.expect(state)?;
    cursor.expect(b"*")?;
    let multiplier = cursor.number_group()?;
    cursor.expect(b"+")?;
    let increment = cursor.number_group()?;
    cursor.expect(b")%")?;
    let modulus = cursor.number_group()?;
    cursor.expect(b";var ")?;
    let swap = cursor.identifier()?;
    // The site's bundler alternates between literal and lookup-table property names.
    cursor.expect(b"=Math")?;
    if !cursor.take(b".floor(") && !cursor.take(b"['floor'](") && !cursor.take(br#"["floor"]("#) {
        cursor.expect(b"[")?;
        cursor.identifier()?;
        cursor.expect(b"(")?;
        cursor.integer()?;
        cursor.expect(b")](")?;
    }
    cursor.expect(state)?;
    cursor.expect(b"/")?;
    if cursor.number_group()? != modulus {
        return Err(ORDER_ERROR);
    }
    cursor.expect(b"*(")?;
    let index = cursor.identifier()?;
    cursor.expect(b"+")?;
    if cursor.number_group()? != 1 {
        return Err(ORDER_ERROR);
    }
    cursor.expect(b")),")?;
    let temporary = cursor.identifier()?;
    cursor.expect(b"=")?;
    let list = cursor.identifier()?;
    cursor.expect(b"[")?;
    cursor.expect(index)?;
    cursor.expect(b"];")?;
    for (destination, value) in [(index, swap), (swap, temporary)] {
        cursor.expect(list)?;
        cursor.expect(b"[")?;
        cursor.expect(destination)?;
        cursor.expect(b"]=")?;
        if destination == index {
            cursor.expect(list)?;
            cursor.expect(b"[")?;
            cursor.expect(value)?;
            cursor.expect(b"],")?;
        } else {
            cursor.expect(value)?;
        }
    }
    cursor.expect(b";}")?;
    if modulus == 0 || multiplier.checked_mul(modulus)
        .and_then(|value| value.checked_add(increment))
        .is_none_or(|value| value > MAX_SAFE_INTEGER) {
        return Err(ORDER_ERROR);
    }
    Ok(ReaderRule { fixed_pages, seed_multiplier, seed_offset, multiplier, increment, modulus })
}

fn before<'a>(text: &'a [u8], marker: &[u8]) -> R<&'a [u8]> {
    Ok(&text[..find_subslice(text, marker).ok_or(ORDER_ERROR)?])
}

fn after<'a>(text: &'a [u8], marker: &[u8]) -> R<&'a [u8]> {
    Ok(&text[find_subslice(text, marker).ok_or(ORDER_ERROR)? + marker.len()..])
}

struct Cursor<'a>(&'a [u8]);

impl<'a> Cursor<'a> {
    fn take(&mut self, prefix: &[u8]) -> bool {
        if let Some(rest) = self.0.strip_prefix(prefix) {
            self.0 = rest;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, prefix: &[u8]) -> R<()> {
        self.take(prefix).then_some(()).ok_or(ORDER_ERROR)
    }

    fn identifier(&mut self) -> R<&'a [u8]> {
        if !self.0.first().is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_') {
            return Err(ORDER_ERROR);
        }
        let len = self.0.iter().take_while(|b| b.is_ascii_alphanumeric() || **b == b'_').count();
        let (name, rest) = self.0.split_at(len);
        self.0 = rest;
        Ok(name)
    }

    fn integer(&mut self) -> R<i64> {
        let negative = self.take(b"-");
        let (base, digits) = if self.take(b"0x") {
            (16, self.0.iter().take_while(|b| b.is_ascii_hexdigit()).count())
        } else {
            (10, self.0.iter().take_while(|b| b.is_ascii_digit()).count())
        };
        let (literal, rest) = self.0.split_at(digits);
        self.0 = rest;
        let literal = core::str::from_utf8(literal).map_err(|_| ORDER_ERROR)?;
        let number = i64::from_str_radix(literal, base).map_err(|_| ORDER_ERROR)?;
        Ok(if negative { -number } else { number })
    }

    fn term(&mut self) -> R<i64> {
        let mut result = self.integer()?;
        while self.take(b"*") {
            result = result.checked_mul(self.integer()?).ok_or(ORDER_ERROR)?;
        }
        Ok(result)
    }

    fn expression(&mut self) -> R<u64> {
        let mut result = self.term()?;
        loop {
            if self.take(b"+") {
                result = result.checked_add(self.term()?).ok_or(ORDER_ERROR)?;
            } else if self.take(b"-") {
                result = result.checked_sub(self.term()?).ok_or(ORDER_ERROR)?;
            } else {
                return u64::try_from(result).map_err(|_| ORDER_ERROR);
            }
        }
    }

    fn number_group(&mut self) -> R<u64> {
        self.expect(b"(")?;
        let result = self.expression()?;
        self.expect(b")")?;
        Ok(result)
    }
}

impl ReaderRule {
    pub(super) fn restore(&self, images: &mut [i32], chapter_id: u64) -> R<()> {
        let Some(tail) = images.get_mut(self.fixed_pages..) else {
            return Ok(());
        };
        let Some(mut state) = chapter_id.checked_mul(self.seed_multiplier)
            .and_then(|value| value.checked_add(self.seed_offset))
            .filter(|value| *value <= MAX_SAFE_INTEGER)
        else { return Err(ORDER_ERROR) };
        let mut swaps = [0u16; 8192];
        let slots = swaps.get_mut(..tail.len()).ok_or(ORDER_ERROR)?;
        for (index, swap) in slots.iter_mut().enumerate().skip(1).rev() {
            state = state.checked_mul(self.multiplier)
                .and_then(|value| value.checked_add(self.increment))
                .filter(|value| *value <= MAX_SAFE_INTEGER)
                .ok_or(ORDER_ERROR)? % self.modulus;
            // Use the webpage's floating division followed by Math.floor.
            *swap = (state as f64 / self.modulus as f64 * (index + 1) as f64) as u16;
        }
        for (index, &swap) in slots.iter().enumerate().skip(1) {
            tail.swap(index, usize::from(swap));
        }
        Ok(())
    }
}
