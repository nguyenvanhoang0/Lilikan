# P-C39 · Trợ giúp hiện đủ giấy phép của phần mềm mã nguồn mở đang dùng

- **Tạo lúc** 2026-12-30 03:50 (UTC+07:00)
- **Ảnh hưởng đến** Trợ giúp, bộ cài.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 3:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0310-cai-dat.md), HD-106. P-B77, P-E03 để danh sách này cho phiếu riêng. TL sửa 30/12 theo mô phỏng [#1320](https://github.com/nguyenvanhoang0/Lilikan/pull/1320). TL sửa 30/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0430.md), mục 2. TL chốt 30/12 theo mô phỏng vòng 2 [#1341](https://github.com/nguyenvanhoang0/Lilikan/pull/1341).

- **Làn** C · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #1341 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**7 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C39`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings-general/HelpGroup.svelte` | dòng 1–129 | 1–129 | 373 |
| 2 | `src-tauri/Cargo.toml` | dòng 1–39 | 1–39 | 100 |
| 3 | `app/package.json` | dòng 1–44 | 1–44 | 97 |
| 4 | `app/tests/vietnamese-glyphs.spec.js` | dòng 43–52 | 43–52 | 34 |
| 5 | `app/tests/live-settings.spec.js` | dòng 81–91 | 81–91 | 36 |
| 6 | `app/tests/settings-general.spec.js` | dòng 426–448 | 426–448 | 90 |
| 7 | `.github/workflows/kiem.yml` | dòng 39–66 | 39–66 | 122 |

## Mục tiêu

Tác giả mở Trợ giúp, «Giấy phép phần mềm», thấy Tauri, Svelte, Tiptap, SQLite và mọi thư viện đi trong bộ cài, kèm giấy phép. Nay hộp này hiện lại đúng giấy phép của phông chữ.

## Phạm vi sửa

`tools/` (một tệp sinh danh sách và một `check_*.py` nếu cần), `app/public/` (tệp sinh), `app/src/lib/features/settings-general/` (kiểu, mẫu, `vi.json` của mục này), `app/tests/`; `.github/workflows/` chỉ khi phép kiểm cần thêm một bước.

## Hợp đồng

- **Lệnh sinh** (`tools/gen_licenses.py`, chạy trên máy người làm, cần mạng lần đầu): `cargo metadata --locked --filter-platform x86_64-pc-windows-msvc` đi theo phụ thuộc thường từ gói `lilikan`, và `pnpm licenses list --prod`. Tệp khóa không ghi giấy phép và không tách được phần đi trong bộ cài. Macro và phần trình dịch của Svelte cứ để vào danh sách. Mỗi mục: tên, phiên bản, mã giấy phép, toàn văn; cùng một văn bản thì gộp. Bỏ ba gói của chính Lilikan (`lilikan`, `lilikan-core`, `lilikan-webview2`, khai `UNLICENSED`); **giữ** gói ở `vendor/`.
- Tệp sinh `app/public/licenses.json` được commit. **Phép kiểm** (`tools/check_licenses.py`, chỉ Python, không mạng) so dấu vết của hai tệp khóa, của mục phụ thuộc trong mọi `Cargo.toml` của repo (gốc, `src-tauri/`, `src-tauri/src/webview2/`, `crates/lilikan-core/`, `vendor/tauri-plugin-single-instance/`) và `package.json`, và của chính danh sách; không so byte xuống dòng. Câu báo lỗi ghi sẵn lệnh cần chạy.
- Cho phép (TL nhận MPL-2.0 vì Lilikan chỉ dùng, không sửa các gói đó): MIT, MIT-0, ISC, OFL-1.1, Apache-2.0, BSD-2-Clause, BSD-3-Clause, 0BSD, Zlib, Unlicense, CC0-1.0, Unicode-3.0, MPL-2.0 (mục MPL kèm liên kết mã nguồn). «MIT/Apache-2.0» đọc là «hoặc». Nối bằng «hoặc»: hiện đủ mã, kèm một toàn văn, ưu tiên MIT. Nối bằng **«và»: kèm đủ toàn văn của mọi vế** (nay có `brotli`, `zstd-sys`, `dpi`, `unicode-ident`, `unicode-normalization`); biểu thức có ngoặc đọc theo ngoặc. Ngoài danh sách, hoặc không khai: lệnh sinh dừng và nêu tên.
- Gói không kèm tệp giấy phép (mô phỏng thấy 19 gói Rust, 2 gói JS): dùng văn bản chuẩn của mã đó kèm tên tác giả khai trong gói, đánh dấu «gói không kèm văn bản».
- Tệp có thể dài hàng trăm nghìn chữ: hộp hiện danh sách gọn, bấm một mục mới mở toàn văn; giữ riêng dòng giấy phép phông.
- Mã ngoài nằm sẵn trong gói (`zstd`, phần chép ở `tracing-core`, `regex-syntax`): lệnh sinh tự lấy mọi tệp giấy phép ở thư mục con, trừ `libsqlite3-sys/sqlcipher` vì không dùng.
- Ghi tay có nguồn: SQLite (câu tuyên bố phạm vi công cộng), WebView2, thư viện chuẩn của Rust, NSIS.
- **Không đổi `THIRD-PARTY-NOTICES.txt`:** `vietnamese-glyphs.spec.js` bắt nó trùng giấy phép phông.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; bàn phím.
- **Ngoài miền:** tư vấn pháp lý; trang web ([P-W11](P-W11-trang-du-lieu-lien-he-giay-phep.md)).

## Tiến độ

- [ ] Lệnh sinh và phép kiểm
- [ ] Màn
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi gói trong hai tệp khóa đi vào bộ cài đều có trong danh sách. Bộ kiểm đỏ khi bớt một mục, và khi chuyển một thư viện từ nhóm thử sang nhóm chạy thật mà tệp khóa không đổi.
- [ ] Ca riêng: `brotli` có cả MIT và BSD; `unicode-ident` có Unicode-3.0 cùng một vế còn lại; `tauri-plugin-single-instance` có mặt.
- [ ] Được đổi ca «reads bundled notices after retry» ở `live-settings.spec.js`.
- [ ] Mở hộp dưới 200 ms trên Linux; đi hết bằng bàn phím.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi thư viện đang dùng.

## Bàn giao

Điền trước khi mở PR.
