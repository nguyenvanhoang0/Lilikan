//! Ca 14: 3.000 Chương, 5 triệu từ. Đo riêng ở bản phát hành:
//!
//! ```sh
//! cargo test --release -p lilikan-core --lib manuscript::tests::scale -- --ignored --nocapture
//! ```

use super::*;

const CHAPTERS: usize = 3_000;
const RUNS_PER_PARAGRAPH: usize = 9;
const PARAGRAPHS: usize = 31;

// Một `w:r` như Word ghi: phông, cỡ, ngôn ngữ và mã lượt sửa, khoảng 6 tiếng.
fn write_document(target: &mut impl Write) -> usize {
    const HEADS: [&str; 16] = [
        "b", "ch", "d", "đ", "g", "h", "kh", "l", "m", "n", "ng", "ph", "s", "t", "th", "tr",
    ];
    const TAILS: [&str; 20] = [
        "a", "ang", "ạnh", "ầu", "en", "ềm", "ết", "ì", "iên", "o", "ong", "ồi", "ơn", "ù", "ương",
        "ưa", "uyền", "ay", "ắng", "ích",
    ];
    let mut state = 34_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as usize
    };
    let mut words = 0;
    write!(target, "<w:document {NAMESPACES}><w:body>").unwrap();
    for chapter in 1..=CHAPTERS {
        write!(target, r#"<w:p><w:pPr><w:pStyle w:val="u1"/></w:pPr><w:r><w:t>Chương {chapter}: Bến {chapter}</w:t></w:r></w:p>"#).unwrap();
        for _ in 0..PARAGRAPHS {
            write!(target, r#"<w:p w:rsidR="{:08X}" w:rsidRDefault="{:08X}"><w:pPr><w:spacing w:line="360" w:lineRule="auto"/><w:ind w:firstLine="567"/><w:jc w:val="both"/></w:pPr>"#, next() as u32, next() as u32).unwrap();
            for _ in 0..RUNS_PER_PARAGRAPH {
                write!(target, r#"<w:r w:rsidRPr="{:08X}"><w:rPr><w:rFonts w:ascii="Times New Roman" w:hAnsi="Times New Roman" w:cs="Times New Roman"/><w:color w:val="000000" w:themeColor="text1"/><w:sz w:val="26"/><w:szCs w:val="26"/><w:lang w:val="vi-VN"/></w:rPr><w:t xml:space="preserve">"#, next() as u32).unwrap();
                for _ in 0..6 {
                    let word = next();
                    write!(target, "{}{} ", HEADS[word % 16], TAILS[word / 16 % 20]).unwrap();
                    words += 1;
                }
                write!(target, "</w:t></w:r>").unwrap();
            }
            write!(target, "</w:p>").unwrap();
        }
    }
    write!(target, "<w:sectPr/></w:body></w:document>").unwrap();
    words
}

// Đỉnh bộ nhớ của tiến trình tính từ lần đặt lại gần nhất; chỉ Linux có.
fn peak_memory() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmHWM:"))?;
    let kilobytes: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kilobytes * 1024)
}

// Nghiệm thu P-G34, ca 14.
#[test]
#[ignore = "đo ở bản phát hành"]
#[allow(clippy::print_stdout, reason = "ca đo in số ra màn hình")]
fn reads_five_million_words() {
    struct Counting<W>(W, u64);
    impl<W: Write> Write for Counting<W> {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let count = self.0.write(bytes)?;
            self.1 += count as u64;
            Ok(count)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.0.flush()
        }
    }

    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default();
    zip.start_file("word/styles.xml", options).unwrap();
    write!(zip, "<w:styles {NAMESPACES}>{STYLES}</w:styles>").unwrap();
    zip.start_file("word/_rels/document.xml.rels", options)
        .unwrap();
    write!(
        zip,
        r#"<Relationships><Relationship Type="x/styles" Target="styles.xml"/></Relationships>"#
    )
    .unwrap();
    zip.start_file("word/document.xml", options).unwrap();
    let mut document = Counting(io::BufWriter::new(zip), 0);
    let words = write_document(&mut document);
    let size = document.1;
    let bytes = document
        .0
        .into_inner()
        .unwrap()
        .finish()
        .unwrap()
        .into_inner();
    let ratio = size / bytes.len() as u64;

    let reset = std::fs::write("/proc/self/clear_refs", "5").is_ok();
    let before = peak_memory();
    let started = std::time::Instant::now();
    let manuscript = read_bytes(bytes, "lon.docx").unwrap();
    let read = started.elapsed();
    // Gọi thẳng hai hàm: `suggested` còn dựng cả cây nội dung để kiểm, làm sai số đo.
    let suggestion = suggest_split(&manuscript).unwrap();
    let split = split(&manuscript, suggestion.recommended).unwrap();
    let total = started.elapsed();
    let memory = peak_memory()
        .zip(before)
        .map(|(after, before)| after - before);
    println!(
        "{words} words, {} MB of XML, ratio {ratio}:1, read {read:?}, total {total:?}, extra memory {:?} MB",
        size >> 20,
        memory.map(|bytes| bytes >> 20)
    );
    assert!(words > 5_000_000);
    assert_eq!(split.chapters.len(), CHAPTERS);
    assert_eq!(
        split
            .chapters
            .iter()
            .map(|chapter| chapter.words)
            .sum::<u64>(),
        words as u64
    );
    assert!(total.as_secs() < 10, "{total:?}");
    if reset {
        assert!(memory.unwrap() < 2 * size);
    }
}
