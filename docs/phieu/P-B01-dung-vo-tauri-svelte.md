# P-B01 · Cửa sổ Tauri 2 + Svelte 5 chạy được, gọi một lệnh lõi

- **Làn** B · **Bước** 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — · **Mở khóa** [P-B02](P-B02-bo-ui-chung.md), [P-B04](P-B04-editor-toi-thieu.md)

## Mục tiêu

Dựng `src-tauri/` (Tauri 2) và `app/` (Vite, Svelte 5, TypeScript); thêm `src-tauri` vào workspace; một lệnh mẫu `vault_status` trả dữ liệu giả qua bridge; CI thêm `pnpm build`, `svelte-check`.

## Đọc

- [app/README.md](../../app/README.md), `src-tauri/README.md`
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2
- [12 · Công nghệ](../hien-hanh/Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md)

## Phạm vi sửa

`app/`, `src-tauri/`, `Cargo.toml` gốc (members), `.github/workflows/kiem.yml`

## Hợp đồng

Không đổi.

## Dữ liệu

—

## Nghiệm thu

- [ ] `pnpm tauri dev` mở cửa sổ trên Windows
- [ ] `cargo test` và `pnpm build` đạt trong CI Windows
- [ ] Lệnh mẫu trả `AppError` đúng kiểu khi lỗi
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm giao diện thật.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
