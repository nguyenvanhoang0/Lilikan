//! Kiểm bản SQLite mà lõi liên kết theo 17 §5.2.

#[test]
fn bundled_sqlite_includes_the_wal_reset_fix() -> Result<(), Box<dyn std::error::Error>> {
    // Nghiệm thu P-C06: hỏi phiên bản ở chính kết nối SQLite của rusqlite.
    let db = rusqlite::Connection::open_in_memory()?;
    let version: String = db.query_row("SELECT sqlite_version()", [], |row| row.get(0))?;
    let components: Vec<u32> = version
        .split('.')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    assert!(
        components.len() == 3 && components.as_slice() >= &[3, 51, 3],
        "Expected SQLite 3.51.3 or newer, got {version}"
    );
    Ok(())
}
