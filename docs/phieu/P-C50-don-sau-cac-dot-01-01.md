# P-C50 · Dọn sau các đợt gộp 1/1: xuất gói có câu riêng, tìm gói đúng chỗ, bốn ca thử bắt được lỗi cũ

- **Tạo lúc** 2027-01-01 21:31 (UTC+07:00)
- **Ảnh hưởng đến** Người xuất gói Truyện; người chọn gói ở thư mục sao lưu.
- **Bản sửa của** Không có. Các mục Nên sửa trong báo cáo duyệt của [#1698](https://github.com/nguyenvanhoang0/Lilikan/pull/1698), [#1822](https://github.com/nguyenvanhoang0/Lilikan/pull/1822), [#1836](https://github.com/nguyenvanhoang0/Lilikan/pull/1836), [#1835](https://github.com/nguyenvanhoang0/Lilikan/pull/1835).

- **Làn** C · **Bước** Đợt 5 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md), [P-G82](P-G82-ban-rieng-nhan-cho-noi-cua-truyen.md), [P-F98](P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md), [P-G84](P-G84-su-kien-chi-biet-nam.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C50`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/backup/discovery.rs` | dòng 100–200 | 100–200 | 351 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/export/package_archive.rs` | dòng 120–200 | 120–200 | 266 |

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Xuất gói: chọn tên còn trống, tệp cùng tên xuất hiện trước lúc ghi. Mã đúng nhưng không ca nào giữ | thêm ca: lượt xuất báo đã có tệp, tệp đó còn nguyên |
| 2 | Bỏ lần kiểm đích thứ hai ở `package_archive.rs` mà mọi ca vẫn xanh | thêm ca: tệp đích xuất hiện trong lúc chờ đồng bộ |
| 3 | Chọn thư mục gói mà gói mới nhất hỏng bảng kê: mở thẳng gói cũ hơn, không nói gì | nói có gói mới hơn nhưng không đọc được, như `newer_unreadable` ở màn phục hồi |
| 4 | Chọn đúng thư mục `backup` hay `backup/<kho>` bên trong nơi lưu: «Chưa thấy gói nào ở đây» | nhận ra cả hai bậc đó |
| 5 | Gói quá lớn lúc **xuất** ghi «Nội dung quá lớn để lưu một lần»; thiếu phần đọc ghi «Chưa sao lưu được…» | màn xuất có câu riêng |
| 6 | Đã đồng ý thay tệp, lượt xuất lỗi, bấm «Thử lại» thì hỏi lại lần nữa | nhớ lời đồng ý cho đúng tệp đó trong hộp đang mở |
| 7 | Sau khi chuyển chỗ nối sang bản riêng (P-G82), danh sách lượt gộp cũ vẫn ghi hoàn tác được | `can_undo` tắt kèm lý do khi hoàn tác sẽ bị từ chối; thêm ca 7b đi cùng ca 9a của phiếu đó |
| 8 | Nhập gói thay hẳn hồ sơ mà không giữ gì của máy (P-F98): chưa có ca | thêm ca «không còn gì để giữ» |
| 9 | Ca 6 của P-G84 có lúc xanh cả trên mã cũ vì ID ngẫu nhiên | đặt ID để mã cũ luôn đỏ; thêm một phép so ở `events_in_range` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/discovery.rs`, `n1_vault/export/`, `m02_wiki/` (hàng 7), bộ thử của `m02_wiki/`, `m01_idea/`, `m05_cal/`; `src-tauri/src/` (chỉ bộ thử); `app/src/lib/features/transfer/`, `app/src/lib/i18n/vi.json`, `app/tests/`. Không migration, không lệnh mới.

## Hợp đồng

- Hàng nào không dựng lại được ca đỏ thì ghi rõ ở PR, không sửa đoán.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-07.
- **Ngoài miền:** đổi cách đặt tên và xếp thư mục của gói.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng đạt; hàng 3, 4, 5, 7 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Chức năng mới.

## Bàn giao

Điền trước khi mở PR.

## Bàn giao

Điền trước khi mở PR.
