use std::io::{self, Write};

fn main() -> io::Result<()> {
    // Cần biên dịch lại khi có tệp migration mới để nhúng đủ dãy SQL.
    writeln!(
        io::stdout(),
        "cargo:rerun-if-changed=../../docs/phat-trien/sqlite"
    )
}
