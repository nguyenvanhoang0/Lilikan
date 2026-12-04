# src-tauri · Adapter Tauri 2 (làn B)

Từ gốc repo, chạy `pnpm --dir app install --frozen-lockfile` rồi
`pnpm --dir app tauri dev`. Cần Rust stable và
[phụ thuộc hệ thống của Tauri 2](https://v2.tauri.app/start/prerequisites/)
cho nền tảng đang dùng.

Adapter chỉ làm: xác thực đầu vào, đăng ký lệnh (mỗi lệnh gọi đúng một ca dùng trong `lilikan-core`), cửa sổ, hộp chọn tệp,
đường dẫn hệ điều hành. Không SQL, không quy tắc nghiệp vụ (15 §2 quy tắc 2–3). Tên lệnh, kiểu `Req`/`Res`, lỗi theo
[Hợp đồng giao tiếp v0](../docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md).

Phiếu P-B01 đăng ký `vault_status` với dữ liệu giả. Nút **Gọi lệnh mẫu** lấy
trạng thái mặc định, nút **Thử lỗi kho** nhận `AppError` mã `vault.not_found`.
