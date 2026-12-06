# Lilikan · Xử lý kết quả duyệt vòng 1, đợt 4

- **Tạo lúc** 2026-12-06 21:00 (UTC+07:00)
- **Ảnh hưởng đến** Duyệt vòng 1 của [PR #57](https://github.com/nguyenvanhoang0/Lilikan/pull/57) (P-A12), [#58](https://github.com/nguyenvanhoang0/Lilikan/pull/58) (P-B03, nháp), [#59](https://github.com/nguyenvanhoang0/Lilikan/pull/59) (P-B09), [#60](https://github.com/nguyenvanhoang0/Lilikan/pull/60) (P-C04): trả lời 6 câu hỏi. Sửa cùng PR: [duyet-pr.md](../quy-trinh/duyet-pr.md) §7 (không duyệt PR nháp), [17 §6.2](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) (căn cước kho của N5, tắt tìm theo phạm vi), [Tổng hợp quyết định](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md) XII (phím chữ ở bộ chọn có ô lọc, phạm vi bảo đảm của `foldVi`).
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
