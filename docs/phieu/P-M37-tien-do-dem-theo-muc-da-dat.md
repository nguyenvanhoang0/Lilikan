# P-M37 · Tiến độ: đếm theo mức đã đạt và lần đăng chưa gắn bản

- **Tạo lúc** 2026-12-18 22:40 (UTC+07:00)
- **Ảnh hưởng đến** tổng hợp Tiến độ của [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md), giao diện Tiến độ (P-B49).
- **Bản sửa của** [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md). Lượt kiểm 19:30 18/12 (hai 🟠 về cách đếm), tách khỏi PR #332 để không mở lại vòng duyệt (quyết định TL 18/12).

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — ([P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md) đã gộp 19/12, #332); **Mở khóa** P-B44 (dự kiến)

## Mục lục đọc

**2 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M37`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md` | Hợp đồng | 36–45 | 355 |
| 2 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | 2. Tiến độ và lần đăng | 1192–1203 | 508 |

## Mục tiêu

Truyện có 60 Chương: Chương 1 chỉ có mốc `published` (xác nhận thẳng, không qua `draft_done`), Chương 2 có một lần đăng chưa gắn bản. Tổng hợp vẫn ra 60/48/32: Chương 1 vào cả 60 và 48; Chương 2 vào «Đã đăng» và báo riêng «1 chưa gắn bản».

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/` (tổng hợp) và bộ thử.

## Hợp đồng

- Đếm theo mức đã đạt: Chương có mốc hiện hành ở trạng thái đó hoặc trạng thái sau (`draft_done` < `edited` < `ready` < `published`).
- «Đã đăng» của một Chương: lần đăng gần nhất ở đích (theo `published_utc_ms`) là `publish` hoặc `republish`, kể cả lần chưa gắn bản; lần gần nhất là `unpublish` thì không đếm. Chương có mốc `published` do tác giả xác nhận mà không có lần đăng nào vẫn đếm (chủ dự án 19/12). Số chưa gắn bản báo riêng (09 M9). Gắn bản sau thì ghi `published` lúc đó bằng revision ở `position` nhỏ nhất của Doc vai main.

## Miền hỗ trợ

MHT-02.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Đếm theo mức và lần chưa gắn bản
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu ra 60/48/32 và 1 chưa gắn bản.
- [x] Gắn bản cho lần đăng của Chương 2: số chưa gắn bản về 0, Chương 2 có mốc `published`.
- [x] Chương 3 đăng rồi gỡ: không vào «Đã đăng»; đăng lại: vào lại.
- [x] Chương 1 (mốc `published`, không lần đăng) vẫn vào «Đã đăng».
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Codec M9 (P-M36); thứ tự revision qua gói (P-A38); giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 2/2 mục phiếu, thêm 1/1 mục Rust. Đọc thêm `phieu-viec.md` §Bàn giao, `duyet-pr.md` §1–6 và độ sâu L2, mẫu PR để bàn giao. Đối chiếu quyết định P-M24/P-M37 trên #332, #398, #402, #403, DDL `pub_records`/`chapter_docs` và thân hàm tổng hợp, gắn bản M9, đọc mốc N2 để giữ ngữ nghĩa cũ và dựng ca đỏ.
- **Đã xong** Giữ #405 theo quyết định TL 19/12. Giữ mã `7d757f8` để chọn Doc vai `main` trong lượt ghi revision và chỉ dùng mốc độc lập khi chưa có lịch sử M9. Từ #404 tại `e62d691`, lấy phần kiểm thứ tự kho của ca 60/48/32, thu hồi mốc độc lập, gỡ rồi đăng lại và gắn bản, cùng kiểm cảnh báo trước khi gắn Doc `main`. Giữ kiểm số đã đăng sau khi gắn bản của #405.
- **Kiểm** Cả #404 và #405 đạt CI 5/5 trước khi hợp nhất bộ thử. Bốn ca nghiệm thu đỏ trên mã cũ ở đúng số đếm, thứ tự ghi và vai Doc. Bộ thử kết hợp đạt 16/16 ca M9 tại workspace. Kết quả CI theo #405.
- **Đã gộp** PR #405 (`15d46c0`), lethihaha Đạt vòng 1 trên `fdaa6a9`, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50440636445). PR trùng #404 đã đóng không gộp.
- **Còn mở** Bốn câu hỏi cho chủ dự án trong báo cáo duyệt vòng 1 của #405. P-M36, P-A38 và phần nối từ P-B44. MHT-02.
- **Tiêu hao** 2 phiên trên #405. Workspace không cung cấp số đo % hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án**

- Khi hai lần có cùng `published_utc_ms`, giữ cách phân hạng sẵn có là `publication_id` giảm dần. Có cần quy định thứ tự khác khi trùng thời điểm?
- Mốc N2 không có đích. Chỉ dùng mốc này để bù số đã đăng khi Chương/ngôn ngữ chưa có bản ghi ở bất kỳ đích nào. Khi gắn danh sách chỉ có Doc dịch hoặc Doc phần, vẫn lưu các revision đã xác nhận và chỉ ghi mốc đại diện nếu có Doc vai `main`. Hai cách xử lý này có đúng với dự kiến?
