# src-tauri · Adapter Tauri 2 (làn B)

Chưa dựng: phiếu [P-B01](../docs/phieu/P-B01-dung-vo-tauri-svelte.md) tạo crate Tauri 2 ở đây và thêm vào `members` của `Cargo.toml` gốc.

Adapter chỉ làm: xác thực đầu vào, đăng ký lệnh (mỗi lệnh gọi đúng một ca dùng trong `lilikan-core`), cửa sổ, hộp chọn tệp,
đường dẫn hệ điều hành. Không SQL, không quy tắc nghiệp vụ (15 §2 quy tắc 2–3). Tên lệnh, kiểu `Req`/`Res`, lỗi theo
[Hợp đồng giao tiếp v0](../docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md).
