//! Khóa so sánh tên thẻ của Ý tưởng và Wiki.
use unicode_normalization::UnicodeNormalization;

pub(crate) fn normalized_name(name: &str) -> String {
    let words = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut folded = String::with_capacity(words.len());
    for character in words.nfd() {
        push_case_fold(&mut folded, character);
    }
    folded.nfc().collect()
}

// Unicode 18, CaseFolding.txt (C/F) và UnicodeData.txt. Sau NFD, chỉ cần
// các mã khác Unicode lowercase trên Rust 1.88 trở lên. Nhóm Cherokee giữ
// mẫu chữ hoa theo bảng case fold. Dữ liệu theo Unicode License v3.
// https://www.unicode.org/Public/18.0.0/ucd/CaseFolding.txt
/*
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 2026 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.

SPDX-License-Identifier: Unicode-3.0
*/
fn push_case_fold(folded: &mut String, character: char) {
    let mapped = match character {
        '\u{13a0}'..='\u{13f5}' => {
            folded.push(character);
            return;
        }
        '\u{13f8}'..='\u{13fd}' => {
            folded.extend(char::from_u32(character as u32 - 8));
            return;
        }
        '\u{ab70}'..='\u{abbf}' => {
            folded.extend(char::from_u32(character as u32 - 0x97d0));
            return;
        }
        '\u{b5}' => "\u{3bc}",
        '\u{df}' => "\u{73}\u{73}",
        '\u{149}' => "\u{2bc}\u{6e}",
        '\u{17f}' => "\u{73}",
        '\u{345}' => "\u{3b9}",
        '\u{3c2}' => "\u{3c3}",
        '\u{3d0}' => "\u{3b2}",
        '\u{3d1}' => "\u{3b8}",
        '\u{3d5}' => "\u{3c6}",
        '\u{3d6}' => "\u{3c0}",
        '\u{3f0}' => "\u{3ba}",
        '\u{3f1}' => "\u{3c1}",
        '\u{3f5}' => "\u{3b5}",
        '\u{587}' => "\u{565}\u{582}",
        '\u{1c80}' => "\u{432}",
        '\u{1c81}' => "\u{434}",
        '\u{1c82}' => "\u{43e}",
        '\u{1c83}' => "\u{441}",
        '\u{1c84}' => "\u{442}",
        '\u{1c85}' => "\u{442}",
        '\u{1c86}' => "\u{44a}",
        '\u{1c87}' => "\u{463}",
        '\u{1c88}' => "\u{a64b}",
        '\u{1e9a}' => "\u{61}\u{2be}",
        '\u{1e9e}' => "\u{73}\u{73}",
        '\u{a7ce}' => "\u{a7cf}",
        '\u{a7d2}' => "\u{a7d3}",
        '\u{a7d4}' => "\u{a7d5}",
        '\u{a7dd}' => "\u{277}",
        '\u{a7e2}' => "\u{27c}",
        '\u{ab6c}' => "\u{ab4b}",
        '\u{ab6d}' => "\u{ab4c}",
        '\u{fb00}' => "\u{66}\u{66}",
        '\u{fb01}' => "\u{66}\u{69}",
        '\u{fb02}' => "\u{66}\u{6c}",
        '\u{fb03}' => "\u{66}\u{66}\u{69}",
        '\u{fb04}' => "\u{66}\u{66}\u{6c}",
        '\u{fb05}' => "\u{73}\u{74}",
        '\u{fb06}' => "\u{73}\u{74}",
        '\u{fb13}' => "\u{574}\u{576}",
        '\u{fb14}' => "\u{574}\u{565}",
        '\u{fb15}' => "\u{574}\u{56b}",
        '\u{fb16}' => "\u{57e}\u{576}",
        '\u{fb17}' => "\u{574}\u{56d}",
        '\u{16ea0}' => "\u{16ebb}",
        '\u{16ea1}' => "\u{16ebc}",
        '\u{16ea2}' => "\u{16ebd}",
        '\u{16ea3}' => "\u{16ebe}",
        '\u{16ea4}' => "\u{16ebf}",
        '\u{16ea5}' => "\u{16ec0}",
        '\u{16ea6}' => "\u{16ec1}",
        '\u{16ea7}' => "\u{16ec2}",
        '\u{16ea8}' => "\u{16ec3}",
        '\u{16ea9}' => "\u{16ec4}",
        '\u{16eaa}' => "\u{16ec5}",
        '\u{16eab}' => "\u{16ec6}",
        '\u{16eac}' => "\u{16ec7}",
        '\u{16ead}' => "\u{16ec8}",
        '\u{16eae}' => "\u{16ec9}",
        '\u{16eaf}' => "\u{16eca}",
        '\u{16eb0}' => "\u{16ecb}",
        '\u{16eb1}' => "\u{16ecc}",
        '\u{16eb2}' => "\u{16ecd}",
        '\u{16eb3}' => "\u{16ece}",
        '\u{16eb4}' => "\u{16ecf}",
        '\u{16eb5}' => "\u{16ed0}",
        '\u{16eb6}' => "\u{16ed1}",
        '\u{16eb7}' => "\u{16ed2}",
        '\u{16eb8}' => "\u{16ed3}",
        '\u{1df40}' => "\u{1df41}",
        '\u{1df48}' => "\u{1df49}",
        '\u{1df4a}' => "\u{1df4b}",
        '\u{1df4d}' => "\u{1df4e}",
        '\u{1df51}' => "\u{1df52}",
        '\u{1df68}' => "\u{1df69}",
        '\u{1df6a}' => "\u{1df6b}",
        '\u{1df6c}' => "\u{1df6d}",
        '\u{1df6e}' => "\u{1df6f}",
        '\u{1df72}' => "\u{1df73}",
        '\u{1df74}' => "\u{1df75}",
        '\u{1df76}' => "\u{1df77}",
        '\u{1df78}' => "\u{1df79}",
        '\u{1df7a}' => "\u{1df7b}",
        '\u{1df7c}' => "\u{1df7d}",
        '\u{1df7e}' => "\u{1df7f}",
        '\u{1df95}' => "\u{73}\u{73}",
        _ => {
            folded.extend(character.to_lowercase());
            return;
        }
    };
    folded.push_str(mapped);
}
