use super::{E, R};
use alloc::vec::Vec;
use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

// The website prepends a 16-byte ASCII IV to the hex-encoded AES-128-CBC body.
// Mirrors decodeCopyMangaWebPayload (coffee522 650efd45) and Kaobeimanhua.getPageList.
pub fn decrypt_web_payload(key: &str, payload: &str, max_cipher: usize) -> R<Vec<u8>> {
    let key_bytes = key.as_bytes();
    let bytes = payload.as_bytes();
    if key_bytes.len() != 16 || bytes.len() <= 16 {
        return Err("parse_error".into());
    }
    let iv = &bytes[..16];
    let hex = &bytes[16..];
    if hex.is_empty() || hex.len() % 2 != 0 {
        return Err("parse_error".into());
    }
    let len = hex.len() / 2;
    if len == 0 || len % 16 != 0 || len > max_cipher {
        return Err("parse_error".into());
    }
    let mut buf = alloc::vec![0u8; len];
    for (i, pair) in hex.chunks_exact(2).enumerate() {
        let hi = hex_nibble(pair[0]).ok_or_else(|| E::from("parse_error"))?;
        let lo = hex_nibble(pair[1]).ok_or_else(|| E::from("parse_error"))?;
        buf[i] = (hi << 4) | lo;
    }
    let plain = {
        let cipher = cbc::Decryptor::<aes::Aes128>::new_from_slices(key_bytes, iv)
            .map_err(|_| E::from("parse_error"))?;
        cipher
            .decrypt_padded_mut::<Pkcs7>(&mut buf)
            .map_err(|_| E::from("parse_error"))?
    };
    let out = plain.to_vec();
    for byte in buf.iter_mut() {
        *byte = 0;
    }
    Ok(out)
}
