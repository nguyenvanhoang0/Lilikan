# P-B01 · Cửa sổ Tauri 2 + Svelte 5 chạy được, gọi một lệnh lõi

- **Làn** B · **Bước** 2 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — · **Mở khóa** [P-B02](P-B02-bo-ui-chung.md), [P-B04](P-B04-editor-toi-thieu.md), [P-D01](P-D01-bo-du-lieu-mau-vo.md)

## Mục tiêu

Dựng `src-tauri/` (Tauri 2) và `app/` (Vite, Svelte 5, TypeScript); thêm `src-tauri` vào workspace; một lệnh mẫu `vault_status` trả dữ liệu giả qua bridge. CI đã soạn sẵn job Giao diện và bước cho Tauri trong `kiem.yml`, tự chạy khi các tệp dưới xuất hiện.

## Đọc

- [app/README.md](../../app/README.md), `src-tauri/README.md`
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2
- [12 · Công nghệ](../hien-hanh/Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md)
- [Quy ước mã](../quy-trinh/quy-uoc-ma.md) §2, §5

## Phạm vi sửa

`app/`, `src-tauri/`, `Cargo.toml` gốc (members). Không sửa `.github/` trừ khi CI soạn sẵn không khớp (ghi lý do).

## Hợp đồng

Không đổi. Để khớp CI soạn sẵn: `app/package.json` có trường `packageManager` (pnpm, ghim phiên bản), script `check` (svelte-check), `lint` (ESLint), `format:check` (Prettier) và `build`, lockfile `app/pnpm-lock.yaml`; `tauri.conf.json` đặt `frontendDist` là `../app/dist`. Cần khác thì sửa `kiem.yml` trong cùng PR và ghi lý do.

## Dữ liệu

—

## Tiến độ

- [x] Dựng `src-tauri/`, thêm vào workspace Cargo
- [x] Dựng `app/` (Vite, Svelte 5, TypeScript strict), script `check` và `build`
- [ ] Prettier (mặc định + `prettier-plugin-svelte`) và ESLint flat config (`typescript-eslint` type-checked, `eslint-plugin-svelte`), script `lint`, `format:check`; `src-tauri` crate khai `[lints] workspace = true`
- [x] Lệnh mẫu `vault_status` qua bridge, trả `AppError` khi lỗi
- [ ] CI job Giao diện và Lõi Rust xanh

## Nghiệm thu

- [ ] **Người kiểm:** `pnpm tauri dev` mở cửa sổ trên Windows
- [ ] CI xanh cả job Lõi Rust và Giao diện trên Linux, Windows
- [x] Lệnh mẫu trả `AppError` đúng kiểu khi lỗi
- [ ] `pnpm run lint` và `pnpm run format:check` đạt trên mã vừa dựng
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm giao diện thật.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
