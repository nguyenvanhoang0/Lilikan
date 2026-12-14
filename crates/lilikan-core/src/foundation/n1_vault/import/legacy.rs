//! Dấu hiệu bảng mã cũ trong lô có dấu băm và độ dài khớp kê khai.

use std::io::{self, BufRead, BufReader, Read};

use sha2::{Digest, Sha256};

use crate::foundation::n1_vault::package::PackageFile;

pub(super) fn has_verified_signature(file: impl Read, entry: &PackageFile) -> io::Result<bool> {
    let mut reader = BufReader::new(file.take(entry.bytes.saturating_add(1)));
    let mut digest = Sha256::new();
    let mut bytes = 0;
    let mut line = Vec::new();
    let mut found = false;
    loop {
        line.clear();
        let count = reader.read_until(b'\n', &mut line)?;
        if count == 0 {
            break;
        }
        bytes += count as u64;
        digest.update(&line);
        found |= std::str::from_utf8(&line).is_err() && resembles_legacy(&line);
    }
    Ok(found && bytes == entry.bytes && format!("{:x}", digest.finalize()) == entry.sha256)
}

fn resembles_legacy(line: &[u8]) -> bool {
    // TCVN3 dùng một byte cho nguyên âm có dấu. VNI-Windows đặt byte dấu
    // sau nguyên âm ASCII. Đòi dấu hiệu trong hai từ, vì một byte riêng
    // không đủ phân biệt bảng mã với UTF-8 bị hỏng.
    let words = line.split(|byte| byte.is_ascii() && !byte.is_ascii_alphabetic());
    let two_words =
        |matches: fn(&[u8]) -> bool| words.clone().filter(|word| matches(word)).nth(1).is_some();
    two_words(tcvn3_word) || two_words(vni_word)
}

fn tcvn3_word(word: &[u8]) -> bool {
    // Các byte của nguyên âm và đ thường trong bảng TCVN-5712.
    word.windows(3).any(|bytes| {
        bytes[0].is_ascii_alphabetic()
            && matches!(bytes[1],
                0xa8..=0xae | 0xb5..=0xb9 | 0xbb..=0xbe | 0xc6..=0xcc
                | 0xce..=0xd8 | 0xdc..=0xdf | 0xe1..=0xef | 0xf1..=0xfe)
            && bytes[2].is_ascii_alphabetic()
    })
}

fn vni_word(word: &[u8]) -> bool {
    // VNI-Windows viết nguyên âm ASCII trước byte dấu, ví dụ eá và eä.
    word.windows(3).any(|bytes| {
        b"aeiouyAEIOUY".contains(&bytes[0])
            && matches!(bytes[1], 0xe0..=0xef | 0xf5 | 0xf8 | 0xf9 | 0xfb)
            && bytes[2].is_ascii_alphabetic()
    })
}
