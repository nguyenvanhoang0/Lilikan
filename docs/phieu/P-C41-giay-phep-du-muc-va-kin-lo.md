# P-C41 · Giấy phép: bỏ văn bản thừa, thêm hai phần của bộ cài, phép kiểm không sót tệp

- **Tạo lúc** 2026-12-30 14:00 (UTC+07:00)
- **Ảnh hưởng đến** Trợ giúp, bộ cài.
- **Bản sửa của** Không có. Ba câu ở Bàn giao và hai mục Nên sửa của duyệt [#1366](https://github.com/nguyenvanhoang0/Lilikan/pull/1366) ([P-C39](P-C39-danh-sach-giay-phep-phan-mem.md)). TL trả lời 30/12.

- **Làn** C · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Thẳng · **Dấu** — · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-C39](P-C39-danh-sach-giay-phep-phan-mem.md) đã gộp #1366); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**1 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C41`; không mở cả tệp. Đọc đủ 1/1 mục trước khi sửa, ghi "Đã đọc 1/1" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-C39-danh-sach-giay-phep-phan-mem.md` | dòng 25–68 | 25–68 | 605 |

## Mục tiêu

Danh sách giấy phép trong Trợ giúp đủ và đúng cho bản beta: không hiện GPL cho phần mà app dùng theo BSD, và có cả những phần nằm trong bộ cài.

## Việc

1. **`zstd`:** thư viện cho chọn BSD hoặc GPL-2.0; app dùng theo **BSD**. Bỏ văn bản `zstd/COPYING`, ghi một dòng «dùng theo giấy phép BSD».
2. **WebView2 Runtime:** bộ cài mang trình cài của Microsoft: thêm một mục ghi tay, tên và liên kết điều khoản của Microsoft, ghi rõ là phần của Microsoft, không phải mã nguồn mở.
3. **`nsis_tauri_utils`:** thêm một mục ghi tay kèm văn bản giấy phép của đúng bản đang dùng.
4. `tools/gen_licenses.py` nhận thêm tên tệp `THIRD_PARTY_LICENSES`, `THIRD-PARTY-NOTICES`, `NOTICES`; tệp trông như giấy phép mà bị bỏ qua thì in tên ra.
5. `tools/check_licenses.py` so danh sách tệp kê khai với mọi `Cargo.toml`, `package.json` trong repo; thiếu thì đỏ.
6. Bấm «Thử lại» bằng bàn phím xong, focus vào danh sách, không rơi về đầu trang.

## Phạm vi sửa

`tools/gen_licenses.py`, `tools/check_licenses.py`, `app/public/licenses.json`, `app/src/lib/features/settings-general/` (chỉ mục 6), `app/tests/`.

## Miền hỗ trợ

- Trong miền: MHT-02.
- **Ngoài miền:** giấy phép của phông (đã có hộp riêng).

## Tiến độ

- [ ] Sáu việc
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mỗi việc 1 đến 5 có một phép kiểm đỏ trước khi sửa; việc 6 có một ca Playwright.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình của hộp Giấy phép.

## Bàn giao

Điền trước khi mở PR.
