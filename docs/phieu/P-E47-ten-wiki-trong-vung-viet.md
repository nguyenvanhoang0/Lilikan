# P-E47 · Tên Wiki trong vùng viết: gạch dưới, xem nhanh, đổi hồ sơ

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1530.md), mục 8 (TL 29/12). TL sửa 31/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0430.md).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md) đã gộp #937) ([P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) đã gộp #1323) ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) đã gộp #1475); **Mở khóa** [P-E48](P-E48-man-duyet-wiki-sau-chuong.md)

## Mục lục đọc

**3 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E47`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | dòng 9–56 | 9–56 | 543 |
| 2 | `app/src/lib/editor/DocEditor.svelte` | dòng 1–114 | 1–114 | 314 |
| 3 | `docs/phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md` | dòng 32–64 | 32–64 | 881 |

## Mục tiêu

Trong Chương 12, «Ông Sáu» đã xác nhận có gạch liền; đưa con trỏ vào thấy thẻ tóm tắt. Bôi «Alex», Ctrl+Shift+K, chọn hồ sơ. Gõ, xóa, hoàn tác quanh tên: gạch đi đúng theo chữ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Gõ «Alex» rồi bôi, gắn ngay khi chưa kịp tự lưu | gắn được, không báo `conflict.stale` |
| 3 | Có emoji đứng trước tên trong cùng đoạn | gạch đúng dưới tên |
| 4 | Bản thảo rời ở Thư viện; vùng chọn qua hai đoạn | lệnh mờ kèm lý do |
| 5 | Tạo hồ sơ trong hộp, lượt gắn lỗi, Thử lại | một hồ sơ, một liên kết |

## Phạm vi sửa

`app/src/lib/editor/` (lớp hiển thị, không ghi vào nội dung Doc), `app/src/lib/features/wiki-links/` (mới), `app/src/lib/bridge/`, `app/tests/`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Gạch là lớp hiển thị, không vào nội dung, không vào lịch sử hoàn tác, không ra khi sao chép hay xuất.
- Giữa hai lượt lưu, gạch dời theo chữ ngay trong khung; sau lưu thì theo lõi.
- Phiếu này chỉ vẽ nét **đã xác nhận**, để sẵn lớp cho nét thứ hai; gạch chấm cho ứng viên ở [P-E48](P-E48-man-duyet-wiki-sau-chuong.md).
- **Tạo hồ sơ ngay trong hộp Ctrl+Shift+K:** dòng «Tạo hồ sơ «Alex»» kèm chọn loại, tạo xong thì gắn luôn vào chữ đang bôi, không rời Soạn thảo. Hai lượt ghi, mỗi lượt một `op_id`; lượt gắn lỗi thì Thử lại chỉ gửi lượt đó.
- **Gửi liên kết trên bản vừa lưu:** chọn hồ sơ xong thì chờ lượt lưu của khung, lấy mốc vừa lưu và tính lại vị trí rồi mới gửi. Vị trí theo ký tự Unicode như P-E45 bàn giao, không theo vị trí của trình soạn.
- Hai nét khác nhau rõ; nhãn đọc rõ cho trình đọc màn hình. Ctrl+K giữ nghĩa Liên kết.
- **Tên mất chỗ:** danh sách của Chương có phần riêng cho liên kết đã mất chỗ: chữ cũ, hồ sơ, «Gắn lại vào chữ đang chọn» (`wiki_text_link_relink`) và «Bỏ» (`clear`).
- Wiki tắt: không gạch, không gọi lệnh.
- Đang ghép Telex, VNI ở trong tên: không vẽ lại giữa chừng.
- Thẻ tóm tắt lấy chữ từ tóm tắt của hồ sơ, trống thì dòng đầu của bài ở Tổng quan ([P-K18](P-K18-tom-tat-va-truong-goi-y.md)).
- «+ Tạo hồ sơ» từ chữ đang bôi thì nhớ đoạn đó làm nguồn của hồ sơ, khi [P-K20](P-K20-nguon-cua-ho-so.md) đã gộp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Chương 20.000 tiếng, 500 liên kết.
- **Ngoài miền:** liên kết ở bản dịch; tự xác nhận hàng loạt.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu; hoàn tác, làm lại quanh tên.
- [ ] Sửa ngay trong tên rồi lưu: liên kết sang phần mất chỗ; chọn chữ mới, Gắn lại thì có lại đúng hồ sơ.
- [ ] Sao chép, xuất Markdown không mang dấu vết.
- [ ] 500 liên kết: độ trễ gõ không tăng thấy rõ; ghi số đo.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Tìm ứng viên ([P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md)).

## Bàn giao

Điền trước khi mở PR.
