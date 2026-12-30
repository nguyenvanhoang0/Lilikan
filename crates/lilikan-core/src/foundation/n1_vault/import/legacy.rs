//! Dấu hiệu bảng mã cũ trong lô có dấu băm và độ dài khớp kê khai.

use std::io::{self, BufRead, BufReader, Read};

use sha2::{Digest, Sha256};

use crate::foundation::n1_vault::package::PackageFile;

pub(super) fn has_verified_signature(file: impl Read, entry: &PackageFile) -> io::Result<bool> {
    let mut reader = BufReader::new(file.take(entry.bytes.saturating_add(1)));
    let mut digest = Sha256::new();
    let mut bytes = 0;
    let mut line = Vec::new();
    let mut invalid_utf8 = false;
    let (mut tcvn3_words, mut vni_words) = (0, 0);
    loop {
        line.clear();
        let count = reader.read_until(b'\n', &mut line)?;
        if count == 0 {
            break;
        }
        bytes += count as u64;
        digest.update(&line);
        invalid_utf8 |= std::str::from_utf8(&line).is_err();
        // Đếm riêng từng bảng mã trên cả lô. LF cũng là ranh giới từ.
        for word in line.split(|byte| byte.is_ascii() && !byte.is_ascii_alphabetic()) {
            tcvn3_words += usize::from(tcvn3_word(word));
            vni_words += usize::from(vni_word(word));
        }
    }
    // Chỉ kết luận sau khi đọc hết và so kê khai trên chính các byte đã đếm.
    let matches_manifest =
        bytes == entry.bytes && format!("{:x}", digest.finalize()) == entry.sha256;
    let has_signature = tcvn3_words >= 2 || vni_words >= 2;
    Ok(invalid_utf8 && has_signature && matches_manifest)
}

pub(in crate::foundation::n1_vault) fn tcvn3_word(word: &[u8]) -> bool {
    // Các byte của nguyên âm và đ thường trong bảng TCVN-5712.
    word.windows(3).any(|bytes| {
        bytes[0].is_ascii_alphabetic()
            && matches!(bytes[1],
                0xa8..=0xae | 0xb5..=0xb9 | 0xbb..=0xbe | 0xc6..=0xcc
                | 0xce..=0xd8 | 0xdc..=0xdf | 0xe1..=0xef | 0xf1..=0xfe)
            && bytes[2].is_ascii_alphabetic()
    })
}

pub(in crate::foundation::n1_vault) fn vni_word(word: &[u8]) -> bool {
    // VNI-Windows viết nguyên âm ASCII trước byte dấu, ví dụ eá và eä.
    word.windows(3).any(|bytes| {
        b"aeiouyAEIOUY".contains(&bytes[0])
            && matches!(bytes[1], 0xe0..=0xef | 0xf5 | 0xf8 | 0xf9 | 0xfb)
            && bytes[2].is_ascii_alphabetic()
    })
}
