# P-C06 · SQLite đã sửa WAL-reset, Playwright và bộ thử Node chạy trong CI, kiểm tên kiểu lệnh

- **Làn** C · **Bước** 3 · **Cỡ** S · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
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

- [ ] Nâng SQLite, bộ thử khẳng định `sqlite_version()` ≥ 3.51.3
- [ ] Playwright và bộ thử Node trong CI
- [ ] Kiểm tên kiểu lệnh trong `check_generated_ts.py` (ca đỏ: thêm tạm `DiagMarkReq.ts`)

## Nghiệm thu

- [ ] `SELECT sqlite_version()` trên bản dựng ≥ 3.51.3, có bộ thử
- [ ] CI chạy và đạt Playwright, bộ thử Node của `tools/` và `app/` trên Linux và Windows
- [ ] Kiểu `DiagMarkReq` không khớp lệnh nào bị `check_generated_ts.py` báo lỗi; kiểu đúng tên thì đạt
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi bộ thử Playwright hiện có ngoài cấu hình chạy trong CI.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
**Câu hỏi cho chủ dự án:**
