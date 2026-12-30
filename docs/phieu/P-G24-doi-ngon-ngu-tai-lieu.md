# P-G24 · Đổi được ngôn ngữ của một tài liệu, và ngôn ngữ mặc định của Truyện (lõi và lệnh)

- **Tạo lúc** 2026-12-30 09:37 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Đối chiếu bản dịch.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 9:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0914-ban-dich.md), MD-126 (đỏ). TL đã đọc `source.rs`: hai bên cùng ngôn ngữ thì từ chối, mà không lệnh nào đổi ngôn ngữ của Doc.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-F58](P-F58-noi-mo-va-tao-ban-dich.md)

## Mục lục đọc

**6 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G24`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 108–135 | 108–135 | 108 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 715–775 | 715–775 | 161 |
| 3 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | dòng 124–165 | 124–165 | 172 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 1–60 | 1–60 | 251 |
| 5 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1224–1232 | 1224–1232 | 216 |
| 6 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | dòng 36–46 | 36–46 | 206 |

## Mục tiêu

Dán một truyện ngắn tiếng Anh vào Lilikan để dịch sang tiếng Việt: đổi ngôn ngữ của tài liệu thành «Tiếng Anh», rồi tạo được bản dịch tiếng Việt. Nay tài liệu nào cũng là tiếng Việt và không đổi được, nên app báo «Bản dịch phải khác ngôn ngữ với bản gốc».

## Bất biến

1. Đổi ngôn ngữ không đổi chữ, phiên bản, mốc, lịch sử.
2. Hai đầu của một liên kết dịch còn hiệu lực không bao giờ cùng ngôn ngữ.
3. Tiến độ, lần đăng đã ghi giữ ngôn ngữ lúc ghi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | gắn được nguồn sau khi đổi |
| 2 | Đổi làm hai đầu một liên kết dịch trùng ngôn ngữ | từ chối, nêu bản dịch nào |
| 3 | `vi` với `vi-VN`; mã sai dạng BCP 47; mã lạ mà đúng dạng | coi là cùng ngôn ngữ; `input.invalid`; nhận |
| 4 | Chương đã có mốc tiến độ, lần đăng ở `vi` rồi đổi sang `en` | mốc và lần đăng cũ còn đó, ghi rõ ngôn ngữ cũ; kế hoạch nêu Tiến độ hiện gì |
| 5 | Đổi ngôn ngữ mặc định của Truyện | chỉ Chương, bản thảo tạo **sau đó** nhận; cái đã có giữ nguyên |
| 6 | Doc đang mở ở khung khác; đang có chữ chưa lưu | chữ không mất; lượt lưu sau vẫn chạy |
| 7 | Gửi lại cùng `op_id`; đổi về đúng ngôn ngữ đang có; kho chỉ đọc | một kết quả; không ghi; từ chối |
| 8 | Sao lưu, phục hồi, nhập gói, Sao chép | đi theo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/` (một ca dùng) và bộ thử; `crates/lilikan-core/src/modules/m10_tr/` chỉ phép kiểm hai đầu; `src-tauri/src/editor.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (**một** lệnh `ed_doc_language_set`, phiếu cho phép); tệp sinh. Ngôn ngữ mặc định của Truyện dùng lệnh thiết lập sẵn có (`lang.default`), thêm ca thử. Không migration.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** liệt kê mọi chỗ đọc `language_tag` của Doc và điều xảy ra khi nó đổi (tiến độ, lần đăng, bộ đếm, tìm kiếm, gói).
- Mô-đun M10 kiểm hai đầu liên kết qua điểm nối, N3 không import mô-đun.
- Lối vào ở ⋯ của tài liệu thuộc [P-F05](P-F05-menu-tai-lieu-du-lenh.md); ở hộp bản dịch thuộc P-F58; ở thanh trạng thái theo L3 để sau.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** tự đoán ngôn ngữ từ chữ; nhiều ngôn ngữ trong một tài liệu.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
