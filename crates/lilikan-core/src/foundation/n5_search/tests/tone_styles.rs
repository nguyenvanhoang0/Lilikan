//! Nghiệm thu P-G16: «Hòa» và «Hoà» là một chữ khi tìm, còn kết quả giữ đúng chữ tác giả đã gõ.

use std::{collections::BTreeSet, num::NonZeroU32};

use serde::Deserialize;
use serde_json::json;
use unicode_normalization::UnicodeNormalization;

use super::{Workspace, save_content};

const LIMIT: NonZeroU32 = NonZeroU32::new(100).unwrap();
/// Emoji ngoài BMP đứng trước từ khớp, để vị trí theo byte, ký tự và UTF-16 đều khác nhau.
const PREFIX: &str = "👩‍💻🙂 ";

#[derive(Deserialize)]
struct TonePairs {
    #[serde(rename = "bang")]
    pairs: Vec<TonePair>,
}

#[derive(Deserialize)]
struct TonePair {
    #[serde(rename = "dau_truoc")]
    old_style: String,
    #[serde(rename = "dau_sau")]
    new_style: String,
}

fn tone_pairs() -> Vec<TonePair> {
    serde_json::from_str::<TonePairs>(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/dat_dau_mau.json"
    )))
    .unwrap()
    .pairs
}

/// Kho có một bản thảo, mỗi từ một đoạn.
fn written(words: &[String]) -> Workspace {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    let paragraphs: Vec<_> = words
        .iter()
        .enumerate()
        .map(|(index, word)| {
            json!({"type": "paragraph", "attrs": {"id": format!("p{index}")},
                "content": [{"type": "text", "text": format!("{PREFIX}{word} xong")}]})
        })
        .collect();
    save_content(&editor, doc, json!(paragraphs));
    workspace.update();
    workspace
}

/// Các từ gốc mà câu tìm ra, sau khi kiểm trích đoạn và vùng tô đúng theo chữ gốc.
fn found_words(workspace: &Workspace, query: &str) -> BTreeSet<String> {
    let start = PREFIX.encode_utf16().count();
    let hits = workspace.query_with_limit(query, LIMIT);
    let words: BTreeSet<String> = hits
        .iter()
        .map(|hit| {
            let word = hit.excerpt.strip_prefix(PREFIX).unwrap();
            let word = word.strip_suffix(" xong").unwrap();
            let end = start + word.encode_utf16().count();
            assert_eq!(hit.match_utf16, Some(start..end), "{query:?} in {word:?}");
            word.to_owned()
        })
        .collect();
    assert_eq!(words.len(), hits.len());
    words
}

// Nghiệm thu P-G16 ca 1: «Hòa» ra cả Chương gõ «Hoà», mỗi nơi giữ chữ gốc; tìm không dấu như trước.
#[test]
fn both_spellings_of_a_name_are_found() {
    let words = ["Hòa", "Hoà", "Hoa", "Hóa"].map(String::from);
    let workspace = written(&words);
    let both = BTreeSet::from(["Hòa", "Hoà"].map(String::from));
    for query in ["Hòa", "Hoà", "hòa"] {
        assert_eq!(found_words(&workspace, query), both, "{query}");
    }
    assert_eq!(found_words(&workspace, "hoa"), BTreeSet::from(words));
}

// Nghiệm thu P-G16 ca 4: mọi cặp của bảng chung, có phụ âm đầu và cuối, chữ hoa, NFC và NFD.
#[test]
fn every_tone_pair_matches_in_both_directions() {
    let mut words = Vec::new();
    let mut groups = Vec::new();
    for pair in tone_pairs() {
        for (onset, coda) in [("h", ""), ("kh", "n")] {
            let mut group = BTreeSet::new();
            for style in [&pair.old_style, &pair.new_style] {
                let word = format!("{onset}{style}{coda}");
                for word in [word.to_uppercase(), word] {
                    group.insert(word.nfd().collect::<String>());
                    group.insert(word);
                }
            }
            assert_eq!(group.len(), 8);
            words.extend(group.iter().cloned());
            groups.push(group);
        }
    }
    let workspace = written(&words);
    for group in groups {
        for query in &group {
            assert_eq!(found_words(&workspace, query), group, "{query}");
        }
    }
}

// Nghiệm thu P-G16 ca 5: âm đệm `qu` và các vần ngoài bảng không bị quy sang chữ khác.
// Hồi quy, trừ cặp «giòa», «gioà» trước đây là hai chữ khác nhau.
#[test]
fn letters_outside_the_table_stay_apart() {
    let words = [
        "quý", "qúy", "quỳ", "quỷ", "quà", "qùa", "giòa", "gioà", "gìoa", "mùa", "muà", "hồa",
        "hoà", "hoả",
    ]
    .map(String::from);
    let workspace = written(&words);
    for word in &words {
        let expected: &[&str] = match word.as_str() {
            "giòa" | "gioà" => &["giòa", "gioà"],
            other => &[other],
        };
        let expected = expected.iter().map(|word| (*word).to_owned()).collect();
        assert_eq!(found_words(&workspace, word), expected, "{word}");
    }
}
