fn main() {
    // Cargo cũng phải biên dịch lại khi một tệp migration mới được thêm vào.
    println!("cargo:rerun-if-changed=../../docs/phat-trien/sqlite");
}
