# Bàn giao điều phối 08–10/12

- **Tạo lúc** 2026-12-10 21:00 (UTC+07:00)
- **Ảnh hưởng đến** [Trạng thái điều phối](Lilikan-Trang-thai-dieu-phoi.md), [Kế hoạch 10–14/12](Lilikan-Ke-hoach-10-14-12.md). Cuộc điều phối mới đọc tệp này, kế hoạch 10–14/12 và trạng thái điều phối; không đọc lại cuộc trò chuyện cũ.
- **Bản sửa của** Không có.

## 1. Đang ở đâu

- `main` mới nhất `ba63bef` (#129). 44/49 phiếu xong. Mở: P-B17 (#127 nháp), P-B20 (#116), P-B23 (#128), P-B21 và P-B22 (`cho`).
- Đợt đầu xong 08/12. Đợt 2 mới xong P-B16 (#119, đạt vòng 3/4). Phiếu lõi đợt 2 chưa viết; theo kế hoạch 10–14/12, GPT G3–G5 viết nháp.
- Kế hoạch 20 ngày: báo cáo 11–30/12 của chủ dự án, mốc 16/12 (đợt 2), 23/12 (đợt 3), 28/12 (đợt 4). Lịch chạy theo chuỗi phụ thuộc: DDL v0 của 10 mô-đun và hợp đồng đọc Wiki, Timeline, Lịch (kèm bản giả) đã có, nên mô-đun chạy song song; phụ thuộc thật là A15 (khung bộ tệp) và C11 (khung chỉ mục).
- Thiếu thiết kế (canvas, xem A1.2 mục 4): sao lưu, nhập, xuất, phục hồi; tìm kiếm (mới bản nháp M06); trang Wiki riêng và Wiki linh hoạt; trang Ý tưởng, Cần xử lý; Tiến độ và đăng kỳ (chưa có bảng nào); ghép M07, M08. Phần làm đổi dữ liệu phải chốt trước lõi tương ứng (Wiki trước 16/12).

## 2. Quy trình đổi trong 09–10/12 (đã gộp)

- Kế hoạch phiếu Cơ chế duyệt **một lượt**: "Xác nhận kế hoạch" hoặc "… kèm điều kiện"; điều kiện làm trong phiên mã, vòng 1 kiểm như Chặn. Bước 0 dừng khi đã có một lượt.
- Báo cáo duyệt (sau P-B16): thân tiếng Anh; Ý chính, từ khóa kết luận, câu hỏi cho chủ dự án giữ tiếng Việt.
- Ô Bảng ca mà mã cũ đã đúng: ca hồi quy, ghi rõ; mỗi bảng vẫn cần một ô đỏ.
- Tệp sinh (`types/gen`, `bridge/gen`) commit cùng phiếu, không tính ngoài phạm vi.
- Phiếu UI/UX chỉ làm phần hình; nối dây là phiếu riêng; duyệt chia hai (mã: tài khoản khác; hình: Claude). Phiếu chỉ đọc khóa chữ TL thêm sẵn ghi "Không phải phiếu UI/UX", ai cũng nhận.

## 3. CI `main` đỏ: kết quả kiểm

- **Nghi phạm:** `app/tests/support/test-sample-ipc.js:121` "P-B19 3 and 5" (từ #110), job **Giao diện (windows-latest)**.
- **Căn cứ:** Bàn giao P-B17 ghi phép thử này đỏ trên bản trước khi thêm mã P-B17 (tức trên gốc `main`); #128 (P-B23, không chạm phần này) đỏ cùng job lúc 13:00 UTC; lượt chạy sau của #127 lại xanh → **chập chờn**, không phải hỏng cố định.
- **Giả thuyết (chưa xem log):** ca dùng đồng hồ giả rồi `ipc.release(...)` + `clock.advance(0)` để chờ lượt trả về; trên Windows chuỗi promise/IO có thể chưa xong khi kiểm `done`, nên `[true, false]` hoặc `saved` lệch. Không phải lỗi P-B17, P-B23.
- **Việc tiếp:** đọc log job Windows đỏ (điều phối không đọc được Actions qua công cụ); phiếu sửa nhỏ làn B, hạng Thẳng: chờ theo điều kiện (lượt đã xong) thay cho `advance(0)`, chạy ca 20 lần trên Windows CI. Trong lúc chờ, PR đỏ riêng ở job này không coi là lỗi của PR.
- Riêng #127: job **Lõi Rust (windows)** đỏ là do ca 4 P-B17 (tự bấm TaskDialog), xử lý theo mặc định trong kế hoạch 10–14/12.

## 4. Còn treo

| Việc | Ai | Ghi chú |
|---|---|---|
| Gộp `lam/TL-ke-hoach-10-14-12` (kế hoạch, bàn giao này) | Chủ dự án | GitHub chặn điều phối tạo, gộp PR và bình luận (403 "Resource not accessible by integration"); sửa quyền ứng dụng Claude trên repo |
| Quyết định mặc định (ổ đầy/OneDrive, TCVN3/VNI, WebView2, P-B17 ca 4, P-B21, P-B22, phạm vi Wiki linh hoạt) | Chủ dự án | Áp dụng từ 11/12 nếu không đổi; ghi vào phiếu khi viết |
| Người kiểm Windows P-B16 (+ P-B17) | Chủ dự án | Tắt WebView2 Manager giữa lúc gõ, Alt+F4 khi treo, hộp sự cố thật |
| P-B20 #116, P-B23 #128 | G2 duyệt mã, C2 duyệt hình | — |
| Đóng PR lạc #117 | Chủ dự án | Đánh số B21/B22 ngược bản đã gộp |
| Trang quản lý phiếu | Điều phối (thứ Hai) | Chưa cập nhật từ 10/12: B16 xong, kế hoạch 10–14/12, phiếu nháp mới |

## 5. Ghi chú cho điều phối kế tiếp

- Mỗi phiếu chốt quyết định qua PR TL nhỏ, nhánh tạo từ `main` mới nhất; kiểm `git merge-tree` với nhánh PR của phiếu trước khi đẩy.
- Tài khoản: GPT G1 (x1), G2–G5 (x2); Claude C1 (điều phối, hồi thứ Hai), C2 (canvas). Mỗi x2 tối đa 2 phiên cùng lúc; tối đa khoảng 12 phiếu chạy cùng lúc; tệp dùng chung chỉ sửa qua PR tệp dùng chung đầu tuần.
- Trang phiếu: https://claude.ai/artifact/EcTpZgBtWYbRiER43wNV59 · Canvas: https://claude.ai/artifact/HUP2DT6F7em9yheN7BmP42
