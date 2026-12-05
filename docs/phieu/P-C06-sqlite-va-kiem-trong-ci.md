# P-C06 · SQLite đã sửa WAL-reset, Playwright và bộ thử Node chạy trong CI, kiểm tên kiểu lệnh

- **Làn** C · **Bước** 3 · **Cỡ** S · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

1. SQLite nhúng từ bản **3.51.3** trở lên (bản sửa lỗi WAL-reset, [sqlite.org](https://sqlite.org/wal.html#walresetbug)); hiện là 3.51.1 qua `libsqlite3-sys` 0.36. Nâng `rusqlite`/`libsqlite3-sys` ở `[workspace.dependencies]`, commit `Cargo.lock`.
2. Job giao diện của CI chạy `pnpm test` (Playwright, Chromium), `node --experimental-vm-modules --test tools/test_generated_commands.mjs` và mọi bộ thử Node trong `app/` (hiện có `app/src/lib/samples/workspace.test.js` của P-D01) trên Linux và Windows. Bộ thử Node mới trong `app/` tự vào CI, không phải sửa workflow mỗi lần.
3. `tools/check_generated_ts.py` báo lỗi khi `app/src/lib/types/gen/` có kiểu `*Req`/`*Res` không khớp tên chuẩn của lệnh nào trong `lenh_nen_v0.toml` (Hợp đồng giao tiếp §2).

## Đọc

- [17 · Thiết kế hợp nhất](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.2
- [Hợp đồng giao tiếp v0](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2
- [Xử lý duyệt đợt 2](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md) A07-Q7, B02-Q9, N9
- `.github/workflows/kiem.yml`, `app/playwright.config.*`

## Phạm vi sửa

`.github/workflows/`, `tools/`, `Cargo.toml` gốc (chỉ phiên bản `rusqlite`), `Cargo.lock`.

## Hợp đồng

Không đổi.

## Dữ liệu

Không có.

## Miền hỗ trợ

Chỉ các mã MHT. Đã đọc 17 §5.2 và Hợp đồng §2; không có ranh giới mới.

## Tiến độ

- [x] Nâng SQLite, bộ thử khẳng định `sqlite_version()` ≥ 3.51.3
- [x] Playwright và bộ thử Node trong CI
- [x] Kiểm tên kiểu lệnh trong `check_generated_ts.py` (ca đỏ: thêm tạm `DiagMarkReq.ts`)

## Nghiệm thu

- [x] `SELECT sqlite_version()` trên bản dựng ≥ 3.51.3, có bộ thử
- [ ] CI chạy và đạt Playwright, bộ thử Node của `tools/` và `app/` trên Linux và Windows
- [x] Kiểu `DiagMarkReq` không khớp lệnh nào bị `check_generated_ts.py` báo lỗi; kiểu đúng tên thì đạt
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi bộ thử Playwright hiện có ngoài cấu hình chạy trong CI.

## Bàn giao

- Commit triển khai `2e8ae42`.
- Kiểm Rust đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` (47 bài thử). `python3 tools/test_bundled_sqlite.py` tái hiện 3.51.1 trước nâng và đạt với 3.51.3 sau nâng. Bộ thử liên kết artefact `rusqlite` do Cargo dựng cho lõi, đặt trong `tools/` theo phạm vi phiếu.
- Kiểm DDL, hợp đồng và mọi `tools/check_*.py` đạt. `python3 -m unittest tools/test_generated_ts.py` đạt 6 ca, gồm hồi quy `DiagMarkReq` và `DiagMarkRes` trong thư mục tạm. Tên đúng lấy từ `lenh_nen_v0.toml` theo §2.
- Kiểm giao diện đạt `pnpm run check`, `pnpm run lint`, `pnpm run format:check`, `pnpm run build` và 6 ca `pnpm test --browser=chromium`.
- Bộ thử Node của `tools/` đạt 5 ca. `node --test` tìm và chạy 6 ca trong bản sao tạm của nhánh P-D01 tại `d20f4f8`. Ma trận CI dùng cơ chế tự tìm chuẩn của Node trong `app/`.
- Phiếu kế là **P-B05** khi đủ các phụ thuộc.

### Câu hỏi cho chủ dự án

Phiếu dẫn bộ thử `app/src/lib/samples/workspace.test.js`, hiện ở [PR #27 của P-D01](https://github.com/nguyenvanhoang0/Lilikan/pull/27). Nhánh P-C06 lấy từ `main` tại `5163a8e`, nơi bước `node --test` trong `app/` có 0 ca. Ca nghiệm thu liên nền tảng của bộ thử này để mở đến khi có mã P-D01 trên nhánh CI kiểm.
