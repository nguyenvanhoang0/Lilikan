# Lilikan · Xử lý kết quả duyệt vòng 1, đợt 4

- **Tạo lúc** 2026-12-06 21:00 (UTC+07:00)
- **Ảnh hưởng đến** Duyệt vòng 1 của [PR #61](https://github.com/nguyenvanhoang0/Lilikan/pull/61) (P-A09, mục 3: 09 "Mở tài liệu và Viết tiếp", MHT-05, Hợp đồng giao tiếp §2), [PR #57](https://github.com/nguyenvanhoang0/Lilikan/pull/57) (P-A12), [#58](https://github.com/nguyenvanhoang0/Lilikan/pull/58) (P-B03, nháp), [#59](https://github.com/nguyenvanhoang0/Lilikan/pull/59) (P-B09), [#60](https://github.com/nguyenvanhoang0/Lilikan/pull/60) (P-C04): trả lời 6 câu hỏi. Sửa cùng PR: [duyet-pr.md](../quy-trinh/duyet-pr.md) §7 (không duyệt PR nháp), [17 §6.2](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) (căn cước kho của N5, tắt tìm theo phạm vi), [Tổng hợp quyết định](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md) XII (phím chữ ở bộ chọn có ô lọc, phạm vi bảo đảm của `foldVi`).
- **Bản sửa của** Không có.

**Đã chốt 06/12.** Chủ dự án đồng ý các đề xuất dưới đây; câu trả lời đã đăng trên từng PR.

## 1. Kết quả

| PR | Phiếu | Kết luận | Xử lý |
|---|---|---|---|
| #57 | P-A12 | Đạt | Đã gộp (`d4d2f67`) |
| #59 | P-B09 | Đạt | Đã gộp (`9ea3a79`) |
| #60 | P-C04 | Cần sửa, 4 Chặn | Bốn lỗi có căn cứ và trong miền; sửa theo người duyệt và 17 §6.2 |
| #58 | P-B03 | Nháp, chưa có mã | Không tính là vòng duyệt; thêm luật "không duyệt PR nháp" |
| #61 | P-A09 | Chưa duyệt | — |

## 2. Trả lời câu hỏi

| Câu | Quyết định | K |
|---|---|---|
| A12-Q1 · Chương tạo trước P-A12 chưa có Doc | Giữ `conflict.state`. Chưa có kho thật nào có Chương như vậy (P-A03 gộp cùng ngày); ngoài miền, không mở phiếu | K1 |
| A12-Q2 · phạm vi Thư viện tạo khi tạo Truyện đầu | Giữ cho v0. Đặt mặc định trước Truyện đầu tiên tính khi làm màn cài đặt | K1, K5 |
| B09-Q1 · phím chữ ở dropdown dài | Có ô lọc thì phím chữ chỉ lọc; nhảy chữ đầu chỉ ở danh sách không có ô lọc. Ghi ở Tổng hợp quyết định XII | K3 |
| B09-Q2 · bảng Unicode tham chiếu | Bảo đảm khớp `bo_dau.py` v1 trên `bo_dau_mau.json`; ngoài bộ mẫu theo bảng của runtime, ngoài miền | K1 |
| C04-2 · ID kho tạm | N5 chỉ khởi động sau khi `vault_open` có ID kho (P-A09); bỏ giai đoạn ID tạm | K1, K3 |
| C04-3 · tắt tìm theo phạm vi | v0 không có (`search.all` mức lõi, một con trỏ chung). Để đợt sau | K1, K5 |

## 3. Duyệt vòng 1 P-A09 (PR #61)

Bốn lỗi Chặn. Hai lỗi nằm ở mép miền, chi phí sửa không tương xứng ở v0, nên thu hẹp miền.

| Mục | Quyết định | K |
|---|---|---|
| A09-1 · Viết tiếp trả vị trí của revision A cùng nội dung B | Giữ Chặn, thu hẹp hướng: mở đích Mở thông thường, dò vị trí theo `paragraph_id` trên revision đang mở; ba giá trị trả về cùng một revision (09 "Mở tài liệu và Viết tiếp", quyết định 06/12) | K3 |
| A09-2 · thư mục khác ở chỗ cũ | Hạ Nên sửa: v0 nhận diện thư mục bộ tệp theo đường dẫn; ngoài miền tới bước 5 (MHT-05) | K1 |
| A09-3 · gửi lại `ed_doc_open` đếm hai lần | Hạ Nên sửa: lệnh đọc ghi lịch sử mở cục bộ, không cần chống trùng (Hợp đồng §2) | K1 |
| A09-4 · đồng hồ lùi đảo Mở gần nhất | Giữ Chặn: xếp theo thứ tự ghi bền, UTC chỉ để hiển thị (MHT-04) | — |
| A09-Q2 · Doc dự phòng ở cấp không gian | N3 lấy từ `local_panes` theo `workspace_key` | K3 |
| A09-Q3 · ai dò vị trí gần nhất | N3, trả kèm cờ đã dò lại | K3 |
