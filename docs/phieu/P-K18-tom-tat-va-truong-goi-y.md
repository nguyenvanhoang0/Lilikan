# P-K18 · Hồ sơ Wiki: ghi được dòng tóm tắt, và mỗi mục gợi ý sẵn trường hay dùng (lõi)

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Wiki.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2212-ho-so-wiki.md), MD-31, MD-32.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng, Schema · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md) đã gộp); **Mở khóa** [P-E31](P-E31-noi-trang-soan-ho-so.md)

## Mục lục đọc

**4 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K18`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/catalog.rs` | dòng 1–120 | 1–120 | 266 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 80–140 | 80–140 | 181 |
| 3 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | dòng 40–75 | 40–75 | 645 |
| 4 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 10–40 | 10–40 | 583 |

## Mục tiêu

Lập 60 hồ sơ, danh sách phân biệt được hai người cùng tên Sáu nhờ một dòng tóm tắt. Muốn ghi giọng nói của Ông Sáu thì chọn «Giọng nói» trong gợi ý của mục Tính cách, không phải nghĩ tên trường rồi chọn kiểu.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ghi, sửa, xóa tóm tắt; tới 200 ký tự, một dòng | đọc lại đúng ở danh sách, trang hồ sơ và `wiki.v1` |
| 2 | Chưa ghi tóm tắt, mục Tổng quan có bài | danh sách trả dòng đầu của bài, có dấu cho biết là lấy từ bài |
| 3 | Sửa từ bản cũ (`expected` lệch) | `conflict.stale`, không ghi |
| 4 | Đọc trường gợi ý của từng mục, theo loại hồ sơ | đúng bảng 30/11 §1.2, bỏ các trường thuộc Quan hệ, Mệnh đề, tự tính |
| 5 | Chọn một gợi ý | tạo định nghĩa ở phạm vi của Truyện rồi đặt giá trị; chọn lần hai dùng lại định nghĩa đó |
| 6 | Tác giả đã tự tạo trường cùng tên | dùng lại trường đó, gợi ý không hiện hai lần |
| 7 | Truyện cũ, Truyện nhập từ gói | có gợi ý như Truyện mới; không ghi gì khi chỉ mở |
| 8 | Gửi lại cùng `op_id`; kho chỉ đọc; Wiki tắt | không ghi lần hai; đúng mã lỗi |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` và bộ thử; `src-tauri/src/wiki.rs`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (bảng trường gợi ý), `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (lệnh ghi tóm tắt; phiếu cho phép); `app/src/lib/bridge/`; tệp sinh. Không migration: cột `summary` đã có.

## Hợp đồng

- Gợi ý nằm trong **danh mục**, chỉ thành dữ liệu khi tác giả chọn; không dựng sẵn ô trống ở hồ sơ mới.
- Mọi trường gợi ý là kiểu Chữ; mã ổn định bằng tiếng Anh, tên hiện theo ngôn ngữ của app.
- `wiki_definition_list` trả thêm phần gợi ý chưa tạo, kèm mã mục. Tên lệnh ghi tóm tắt: `wiki_profile_summary_set`.
- [P-K13](P-K13-doc-tu-dien-truong-qua-wiki-v1.md) (#1260) đang sửa hợp đồng đọc trường: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06; 5.000 hồ sơ.
- **Ngoài miền:** gợi ý riêng của tác giả dùng cho mọi Truyện; thẻ của hồ sơ (chờ chủ dự án).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 2 không đọc cả bài của 5.000 hồ sơ (ghi số đo).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn ([P-E31](P-E31-noi-trang-soan-ho-so.md)).

## Bàn giao

Điền trước khi mở PR.
