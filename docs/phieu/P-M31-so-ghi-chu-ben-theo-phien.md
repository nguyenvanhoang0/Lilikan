# P-M31 · Hành trình viết: số ghi chú không bị cấp lại sau khi xóa

- **Tạo lúc** 2026-12-17 18:50 (UTC+07:00)
- **Ảnh hưởng đến** [P-M23](P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md), lệnh Tauri Hành trình (P-B44, dự kiến) dùng `(session_id, note_no)` làm khóa sửa và xóa.
- **Bản sửa của** Không có. Tách từ PR #323 theo quyết định TL trên #323 (issuecomment-7798862002).

- **Làn** D · **Bước** Đợt 3 (7D) · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** [P-M23](P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md); **Mở khóa** P-B44 (dự kiến)

## Mục lục đọc

**2 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M31`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/journal/m08_journey/0001_khoi_tao.sql` | toàn tệp | 1–68 | 375 |
| 2 | `docs/phieu/P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md` | Hợp đồng | 32–41 | 258 |

## Mục tiêu

Từ migration trở đi, số ghi chú đã cấp của một phiên được giữ lại. Cấp 1, 2, xóa cả hai, mở lại kho rồi thêm → 3.

## Phạm vi sửa

`modules/m08_journey/` và migration mới số kế tiếp ở `docs/phat-trien/sqlite/journal/m08_journey/`. Kèm theo migration (quyết định TL 18/12, PR #389): mục sinh bằng `kiem_tra.py --tao-so` trong `docs/phat-trien/sqlite/so_chu_so_huu.toml`, và hai số kỳ vọng Journal (16 bảng, 5 migration) ở `foundation/n1_vault/storage/tests.rs`; không đổi gì khác ở N1.

## Hợp đồng

- Bảng mới của M8 (tên người làm chọn, tiền tố `journey_`): số cuối đã cấp theo `session_id`, cập nhật cùng giao dịch thêm ghi chú.
- Migration khởi tạo bộ đếm theo số lớn nhất còn lưu của mỗi phiên.
- Bảo đảm từ migration trở đi. Số đã xóa trước migration có thể được cấp lại một lần. Ví dụ, phiên từng có 1, 2, 3 và đã xóa 3 trước migration thì lần thêm đầu cấp 3.
- Lỗi hoặc hủy giao dịch thêm: bộ đếm và ghi chú giữ nguyên.

- **Điểm nối (18/12, P-M23 đã gộp `819cd45`):** cấp số hiện ở `modules/m08_journey/sessions.rs` `add_session_note` (dòng 198–220, `SELECT COALESCE(MAX(note_no), 0)`); thay bằng bộ đếm bền trong cùng giao dịch.

## Miền hỗ trợ

Chỉ các mã MHT (MHT-02, MHT-05).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Migration và cấp số
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Cấp 1, 2; xóa cả hai; mở lại kho; thêm → 3.
- [x] Kho có sẵn ghi chú 1, 3 trước migration: ghi chú mới là 4.
- [x] Kho cũ có 1, 2, 3 và xóa 3 trước migration. Lần thêm đầu sau migration cấp lại 3. Xóa 3 và mở lại lần nữa thì lần thêm tiếp theo cấp 4.
- [x] Giao dịch thêm bị hủy: lần thêm sau vẫn nhận số kế tiếp đúng, không nhảy.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #389, CI 5/5, gộp 621fec9 19/12).
  - Ca `B40 places the top rail line against the page edge` vẫn đỏ trên Playwright Windows sau khi chạy lại. Để ô CI trống theo [quy tắc tạm ở duyệt PR §1](https://github.com/nguyenvanhoang0/Lilikan/blob/6578679e9810298fe604377cfb81b95390055750/docs/quy-trinh/duyet-pr.md#1-máy-kiểm). [Nhật ký chạy lại](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50424079715/job/155587842723)

## Không làm

Tổng thời gian phiên (P-C17); lệnh Tauri.

## Bàn giao

- **Đã đọc** 12/12 mục bắt đầu + 5/5 mục tiếp tục + 6/6 mục sửa góp ý + 2/2 mục phiếu + 1/1 mục Rust. Đối chiếu quyết định TL ở #323, #331, #377, #389 và phần đổi phạm vi của #392. Đọc báo cáo vòng 1 và quy tắc B40 ở #403 để cập nhật nghiệm thu. Tra sổ chủ, danh mục và README SQLite để đối chiếu bảng Journal. Đọc đoạn cấp số, giao dịch và ca N1 để kiểm đường nâng cấp. Dùng khung Bàn giao, danh sách tự duyệt L1–L2 và mẫu PR.
- **Đã xong** `b9b0911` hoàn tất Journal 0002. Migration giữ số cuối theo phiên và cấp số cùng giao dịch chèn ghi chú. Kho cũ lấy số lớn nhất còn lưu làm mốc. Bảng mới có trong sổ chủ, hai ca N1 dùng 16 bảng và 5 migration theo TL.
- **Kiểm** CI của bản triển khai `b9b0911` đạt 5/5. Format Rust, Clippy và bộ thử `lilikan-core` đạt trên Cloud, gồm 15 ca M8 và hai ca N1. Kiểm SQLite, hợp đồng, các `tools/check_*.py` và ba lệnh app đạt. Cloud thiếu thư viện hệ thống Tauri để chạy Clippy và test toàn workspace. Các ca cấp lại đã đỏ trên mã cũ. Ca hủy tại lệnh chèn là hồi quy xanh trên mã cũ.
- **Còn mở** Xét lại vòng 1. Nếu P-C17 gộp trước, lấy `main` mới nhất rồi cộng đúng 1 bảng và 1 migration vào các số kỳ vọng Journal hiện có trong `foundation/n1_vault/storage/tests.rs`, giữ phần tăng của P-C17. P-B44 dùng khóa ghi chú khi P-M31 xong.
- **Tiêu hao** 3 phiên. Cloud không cung cấp số đo hạn mức 5 giờ và đỉnh ngữ cảnh.
