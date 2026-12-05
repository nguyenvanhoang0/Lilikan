# P-B01 · Cửa sổ Tauri 2 + Svelte 5 chạy được, gọi một lệnh lõi

- **Làn** B · **Bước** 2 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — · **Mở khóa** [P-B02](P-B02-bo-ui-chung.md), [P-B04](P-B04-editor-toi-thieu.md), [P-D01](P-D01-bo-du-lieu-mau-vo.md)

## Mục tiêu

Dựng `src-tauri/` (Tauri 2) và `app/` (Vite, Svelte 5, TypeScript); thêm `src-tauri` vào workspace; một lệnh mẫu `vault_status` trả dữ liệu giả qua bridge. CI đã soạn sẵn job Giao diện và bước cho Tauri trong `kiem.yml`, tự chạy khi các tệp dưới xuất hiện.

## Đọc

- [app/README.md](../../app/README.md), `src-tauri/README.md`
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2
- [12 · Công nghệ](../hien-hanh/Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md)
- [Quy ước mã](../quy-trinh/quy-uoc-ma.md) §2, §5

## Phạm vi sửa

`app/`, `src-tauri/`, `Cargo.toml` gốc (members và phụ thuộc workspace của `src-tauri`), `Cargo.lock` gốc theo Quy ước mã §3 và [duyệt vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/12#pullrequestreview-6185165673). Không sửa `.github/` trừ khi CI soạn sẵn không khớp (ghi lý do).

## Miền hỗ trợ

Áp dụng MHT-03 cho `AppError` qua IPC. Giao diện báo `internal.bug` khi cấu trúc lỗi hoặc mã và cờ `retry` sai hợp đồng. [MHT-03](../quy-trinh/mien-ho-tro.md#các-dòng-đã-chốt)

## Hợp đồng

Không đổi. Để khớp CI soạn sẵn: `app/package.json` có trường `packageManager` (pnpm, ghim phiên bản), script `check` (svelte-check), `lint` (ESLint), `format:check` (Prettier) và `build`, lockfile `app/pnpm-lock.yaml`; `tauri.conf.json` đặt `frontendDist` là `../app/dist`. Cần khác thì sửa `kiem.yml` trong cùng PR và ghi lý do.

## Dữ liệu

—

## Tiến độ

- [x] Dựng `src-tauri/`, thêm vào workspace Cargo
- [x] Dựng `app/` (Vite, Svelte 5, TypeScript strict), script `check` và `build`
- [x] Prettier (mặc định + `prettier-plugin-svelte`) và ESLint flat config (`typescript-eslint` type-checked, `eslint-plugin-svelte`), script `lint`, `format:check`; `src-tauri` crate khai `[lints] workspace = true`
- [x] Lệnh mẫu `vault_status` qua bridge, trả `AppError` khi lỗi
- [x] CI job Giao diện và Lõi Rust xanh trên bản sửa vòng 1

## Nghiệm thu

- [ ] **Người kiểm:** `pnpm tauri dev` mở cửa sổ trên Windows
- [x] CI bản sửa vòng 1 xanh cả job Lõi Rust và Giao diện trên Linux, Windows
- [x] Lệnh mẫu trả `AppError` đúng kiểu khi lỗi
- [x] `pnpm run lint` và `pnpm run format:check` đạt trên mã vừa dựng
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm giao diện thật.

## Bàn giao

- Nhánh đã rebase lên `main` tại `8814cf8`. Commit triển khai là `270e639`, commit sửa vòng 1 là `030cd9a`.
- Commit sửa vòng 2 là `b0de5d4`. Hộp thoại giữ lượt gọi đến khi xử lý xong sự kiện `close` và trả focus về nút mở. Bản ghi sinh từ `loi.toml` cung cấp cả `retry` và `hien`. Mã có `hien = "dialog"` mở hộp thoại, còn `input.invalid` hiện tại chỗ và giữ focus. [Duyệt vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/12#pullrequestreview-6185477486)
- `cargo fmt --check`, Clippy của `lilikan-core` và 13 ca Rust của crate này đạt cục bộ. Clippy và bộ thử toàn workspace bị dừng ở `glib-sys` vì môi trường cục bộ thiếu thư viện phát triển GLib. Dùng CI Linux và Windows để kiểm toàn workspace và kiểu TypeScript sinh từ adapter. [Checks của PR #12](https://github.com/nguyenvanhoang0/Lilikan/pull/12/checks)
- `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1.858 ca, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 206 ca, `python3 tools/check_boundaries.py` đạt 92 ca.
- `pnpm install --frozen-lockfile` đạt với pnpm 10.34.9. `pnpm run check`, `pnpm run lint`, `pnpm run format:check`, `pnpm run build` và cả sáu ca `pnpm test` trên Chromium đều đạt. Bản dựng Tauri debug trên Linux đã đạt ở vòng 2. [Kết quả vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/12#issuecomment-7405673162)
- Ảnh Chromium với IPC mô phỏng gồm [thường](../../app/screenshots/P-B01/normal.png), [rỗng](../../app/screenshots/P-B01/empty.png), [hộp thoại lỗi](../../app/screenshots/P-B01/error.png), [đang gọi](../../app/screenshots/P-B01/pending.png) và [cửa sổ hẹp](../../app/screenshots/P-B01/narrow.png). Ảnh đang gọi được chụp lại với màu nút mặc định.
- **P-B01.** Tauri dùng định danh `io.github.nguyenvanhoang0.lilikan` theo tên repo. Bản phát hành sẽ dùng định danh này hay dùng tên đã đăng ký khác?
- **[P-B02](P-B02-bo-ui-chung.md).** Tiếp nhận token của nút đang gọi và hạ tầng dịch. Khi có `t()` dùng chung, có chuyển màn hình thử trong cùng PR không? Điểm chuyển là `shell-text.ts` và các khóa đang dùng trong `vi.json`, kể cả `loi.<code>`.
- **[P-B06](P-B06-thanh-phan-co-ban.md#nghiệm-thu).** Tiếp nhận cách hiển thị `AppError` theo `hien` trong `loi.toml`, gồm toast và banner. Vỏ thử hiện báo lỗi ngoài hộp thoại trong trang. [Duyệt vòng 3](https://github.com/nguyenvanhoang0/Lilikan/pull/12#pullrequestreview-6185692464)
- **Thứ tự gộp.** P-B01 gộp sau [P-A01](https://github.com/nguyenvanhoang0/Lilikan/pull/9) và [P-C01](https://github.com/nguyenvanhoang0/Lilikan/pull/10). Sau khi P-C01 gộp, rebase P-B01 để dùng wrapper chung và thay `isAppError` viết tay trong `app/src/lib/bridge/vault.ts` bằng bộ xác thực do `gen_ts.py` sinh. Giữ nguyên các ca Playwright kiểm payload sai theo MHT-03. [Quyết định của chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/12#issuecomment-7428674424)
- **Sau khi P-C01 gộp (05/12).** `app/src/lib/bridge/vault.ts` chỉ còn xuất lại `vaultStatus` sinh trong `bridge/gen/commands.ts`, bỏ `isAppError` viết tay (MHT-03). `commands.ts` sinh lại với `VaultStatusReq` và `VaultStatusRes` của ts-rs. `Cargo.toml` giữ `toml` của `main` (feature `parse`, `serde`). Chạy lại: `pnpm run check`, `lint`, `format:check`, `build`, 5 ca Node của `gen_ts`, 42 ca Rust của `lilikan-core`, ba bộ kiểm Python đạt. **Chưa chạy lại 6 ca Playwright** vì môi trường sửa không tải được Chromium; người kiểm chạy `pnpm test` trước khi gộp.
- Prettier bỏ qua các thư mục `gen/` dưới `app/src/lib/` từ commit `65d53f0`. Kiểm mã sinh bằng cách sinh lại và so đầu ra với bản commit. CI hiện chạy `cargo test` và so diff ở `types/gen/`.
- **[P-B05](P-B05-dau-luong-viet.md).** `path` có thể là `null` và ba trường kết quả hiện phục vụ kho giả. Khi đấu kho thật, có giữ chữ ký này và quy lỗi vận chuyển IPC về `internal.bug` hay chốt kiểu và cách báo lỗi theo luồng mở kho? Hộp thoại P-B01 chỉ báo lỗi mẫu. Luồng sửa kho thuộc phiếu đấu kho thật.
- Phiếu kế [P-B02](P-B02-bo-ui-chung.md), [P-B04](P-B04-editor-toi-thieu.md) và [P-D01](P-D01-bo-du-lieu-mau-vo.md).
- Hạn mức đã dùng chưa có số liệu.
- Người kiểm vẫn cần chạy `pnpm tauri dev` để xác nhận cửa sổ mở trên Windows. Ca này không chặn gộp theo [Quy trình duyệt §8](../quy-trinh/duyet-pr.md#8-tiêu-chuẩn-theo-loại-phiếu-gộp-sớm-đóng-băng-quy-ước).
