# P-E38 · Quan hệ, cây gia đình và cấp bậc chạy trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** trang hồ sơ Wiki.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 9. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E36](P-E36-lenh-tauri-quan-he.md), [P-E62](P-E62-lenh-tauri-cap-bac-va-ky-nang.md), [P-E64](P-E64-gia-dinh-bac-ky-nang-noi-chon-tren-mau.md), [P-E65](P-E65-lenh-danh-sach-canh-theo-thu-tu-ke.md) ([P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md) đã gộp #937) ([P-E37](P-E37-man-quan-he-cua-ho-so.md) đã gộp #1211); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E38`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A18-Quan-he-Wiki.md` | dòng 22–59 | 22–59 | 585 |
| 2 | `docs/phieu/P-B47-noi-danh-sach-va-trang-ho-so-wiki.md` | dòng 28–60 | 28–60 | 895 |

## Mục tiêu

Như Mục tiêu của [P-E37](P-E37-man-quan-he-cua-ho-so.md) nhưng trên kho thật: thêm quan hệ, đóng app mở lại còn nguyên; gỡ cặp, đóng thông báo, rồi lấy lại ở mục «Quan hệ đã gỡ» cuối tab (trang Lưu trữ không nhận loại này).

## Phạm vi sửa

`app/src/lib/features/relations/`, `features/wiki-browse/` (gắn tab), `app/src/lib/bridge/`, `app/tests/`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Lệnh `rel_*` của [P-E36](P-E36-lenh-tauri-quan-he.md). Đọc lại đúng phần vừa đổi, giữ chỗ cuộn và mức phóng.
- Loại quan hệ bị xóa ở nơi khác: đọc lại danh sách loại, giữ điều đã nhập.
- `wiki.rel` hoặc `wiki.stat` tắt: ẩn đúng phần, phần còn lại chạy.
- Trả lời ở [#1211](https://github.com/nguyenvanhoang0/Lilikan/pull/1211) (TL 29/12): được đổi `onadd` để **chờ kết quả**, chỉ đóng hộp khi `rel_create` xong; lỗi «đã đủ», «vòng» hiện ngay trong hộp, điều đã nhập còn nguyên. Thêm trùng cặp thì mở quan hệ đã có. Biên «Chưa rõ» vẫn hiện dòng kèm nhãn. Thái độ ở hộp gỡ mặc định không chọn.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 500 quan hệ.
- **Ngoài miền:** như [P-E37](P-E37-man-quan-he-cua-ho-so.md).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu qua lệnh thật.
- [ ] Hồ sơ đầu kia đang Lưu trữ hoặc đã gộp hiện đúng tên và trạng thái.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Mạng quan hệ toàn Truyện.

## Bàn giao

Điền trước khi mở PR.
