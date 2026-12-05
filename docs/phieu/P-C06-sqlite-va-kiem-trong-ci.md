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
- [x] Kiểm tên kiểu lệnh và tình trạng commit của mã TypeScript sau `cargo test` trong job Rust

## Nghiệm thu

- [x] `SELECT sqlite_version()` trên bản dựng ≥ 3.51.3, có bộ thử
- [x] CI chạy và đạt Playwright và bộ thử Node của `tools/` trên Linux và Windows
- [ ] CI chạy và đạt bộ thử Node trong `app/` trên Linux và Windows (chứng minh sau khi P-D01 gộp)
- [x] CI từ chối kiểu `DiagMarkReq` mới sinh sai tên và thay đổi chưa commit trong hai thư mục mã sinh. Đầu ra đúng hợp đồng đã commit thì đạt.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi bộ thử Playwright hiện có ngoài cấu hình chạy trong CI.

## Bàn giao

- Commit triển khai `17d06c6`, commit sửa sau duyệt `4a22941`.
- Job Rust giữ ba bất biến trên Linux và Windows. Tên kiểu lệnh được kiểm sau `cargo test` theo `lenh_nen_v0.toml`. Thay đổi chưa commit, kể cả tệp chưa được theo dõi, làm CI đỏ ở cả `app/src/lib/types/gen` và `app/src/lib/bridge/gen`. Đầu ra đúng hợp đồng đã commit làm bước kiểm đạt.
- `python3 -m unittest tools/test_generated_ts.py` đỏ trước sửa vì bước cũ trả 0 với cặp `DiagMarkReq.ts`/`DiagMarkRes.ts` và tệp chưa được theo dõi ở từng thư mục mã sinh. Sau sửa, cả 9 ca đạt. Đối chứng trên checkout tạm của P-C05 tại `cdc25f6` với hai tệp sinh bỏ khỏi commit: `cargo test --locked -q -p lilikan-core` sinh lại cả hai, `git diff --exit-code` cũ trả 0, bước CI mới trả 1 và nêu tên cả hai tệp.
- `cargo fmt --check`, `rustfmt --check --edition 2024 tools/test_bundled_sqlite.rs`, Clippy và 59 ca của `lilikan-core` đạt cục bộ. Clippy và `cargo test` toàn workspace chạy trên CI có thư viện hệ thống của Tauri. Môi trường cục bộ thiếu `glib-2.0` cho hai lệnh này. `python3 tools/test_bundled_sqlite.py` đạt với SQLite 3.51.3, dùng artefact `rusqlite` do Cargo dựng cho lõi. Bản đối chứng trước nâng chạy với 3.51.1 và bị bộ thử từ chối.
- Kiểm DDL đạt 1860 ca, hợp đồng đạt 211 ca, ranh giới đạt 102 ca. Mọi `tools/check_*.py` đạt.
- Kiểm giao diện đạt `pnpm run check`, `pnpm run lint`, `pnpm run format:check` và `pnpm run build`. Playwright Chromium đạt 15 ca và Node trong `tools/` đạt 5 ca cục bộ, bằng số ca trên mỗi hệ điều hành ở [lượt CI vòng 1](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47504218846).
- Theo quyết định vòng 1, ghi số ca Node trong `app/` trên Linux và Windows vào Bàn giao ở PR đóng phiếu, sau khi P-C06 và [P-D01 (#27)](https://github.com/nguyenvanhoang0/Lilikan/pull/27) cùng vào `main`.
- Phiếu kế là **P-B05** khi đủ các phụ thuộc.
